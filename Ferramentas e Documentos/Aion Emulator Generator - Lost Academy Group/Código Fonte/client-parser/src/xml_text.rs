use eg_core::{EgError, EgResult};
use quick_xml::Reader;
use quick_xml::events::Event;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientStringEntry {
    pub id: u32,
    pub name: String,
    pub body: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClientStringTable {
    pub by_name_upper: HashMap<String, ClientStringEntry>,
    pub by_id: HashMap<u32, String>,
}

impl ClientStringTable {
    pub fn insert(&mut self, entry: ClientStringEntry) {
        self.by_id.insert(entry.id, entry.body.clone());
        self.by_name_upper
            .insert(entry.name.to_ascii_uppercase(), entry);
    }

    pub fn resolve_desc(&self, desc_key: &str) -> Option<&ClientStringEntry> {
        self.by_name_upper.get(&desc_key.trim().to_ascii_uppercase())
    }

    pub fn len(&self) -> usize {
        self.by_name_upper.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_name_upper.is_empty()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientXmlRecord {
    pub tag: String,
    pub id: Option<u64>,
    pub name: Option<String>,
    pub desc: Option<String>,
    pub fields: HashMap<String, String>,
}

/// Decodes Aion client text XML bytes handling:
/// - Double UTF-16LE BOM (`FF FE FF FE`)
/// - Single UTF-16LE BOM (`FF FE`)
/// - UTF-16BE BOM (`FE FF`)
/// - UTF-8 BOM (`EF BB BF`)
/// - `encoding="utf-16"` XML declaration rewrite to `utf-8`
pub fn decode_xml_bytes_to_utf8(raw: &[u8]) -> EgResult<String> {
    if raw.is_empty() {
        return Ok(String::new());
    }

    let mut slice = raw;
    let mut is_utf16_le = false;
    let mut is_utf16_be = false;

    // Strip repeated UTF-16LE BOMs (observed in Aion L10N files: FF FE FF FE)
    while slice.starts_with(&[0xFF, 0xFE]) {
        is_utf16_le = true;
        slice = &slice[2..];
    }
    if !is_utf16_le && slice.starts_with(&[0xFE, 0xFF]) {
        is_utf16_be = true;
        slice = &slice[2..];
    } else if !is_utf16_le && slice.starts_with(&[0xEF, 0xBB, 0xBF]) {
        slice = &slice[3..];
    }

    // Heuristic UTF-16LE detection without BOM (e.g. `<\0?\0x\0m\0l\0`)
    if !is_utf16_le && !is_utf16_be && slice.len() >= 8 && slice[0] == b'<' && slice[1] == 0 {
        is_utf16_le = true;
    }

    let mut text = if is_utf16_le {
        let (cow, _, _) = encoding_rs::UTF_16LE.decode(slice);
        cow.into_owned()
    } else if is_utf16_be {
        let (cow, _, _) = encoding_rs::UTF_16BE.decode(slice);
        cow.into_owned()
    } else {
        match std::str::from_utf8(slice) {
            Ok(s) => s.to_string(),
            Err(_) => {
                let (cow, _, _) = encoding_rs::WINDOWS_1252.decode(slice);
                cow.into_owned()
            }
        }
    };

    // Normalize encoding declaration so downstream UTF-8 XML parsers succeed cleanly.
    if text.len() >= 20 {
        let head_end = text
            .find("?>")
            .map(|i| (i + 2).min(text.len()))
            .unwrap_or(0);
        if head_end > 0 {
            let head = &text[..head_end];
            if head.to_ascii_lowercase().contains("utf-16") {
                let fixed = head
                    .replace("utf-16", "UTF-8")
                    .replace("UTF-16", "UTF-8")
                    .replace("utf-16le", "UTF-8")
                    .replace("UTF-16LE", "UTF-8");
                text.replace_range(..head_end, &fixed);
            }
        }
    }

    Ok(text)
}

/// Streaming parser for Aion `<strings><string><id>..</id><name>..</name><body>..</body></string></strings>`.
pub fn parse_string_table_xml(xml_utf8: &str, out: &mut ClientStringTable) -> EgResult<usize> {
    let mut reader = Reader::from_str(xml_utf8);
    reader.config_mut().trim_text(false);
    let mut buf = Vec::new();
    let mut in_string = false;
    let mut cur_tag = String::new();
    let mut cur_id = String::new();
    let mut cur_name = String::new();
    let mut cur_body = String::new();
    let mut added = 0usize;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "string" {
                    in_string = true;
                    cur_id.clear();
                    cur_name.clear();
                    cur_body.clear();
                } else if in_string {
                    cur_tag = tag;
                }
            }
            Ok(Event::Text(e)) => {
                if in_string {
                    let t = e.unescape().unwrap_or_default();
                    match cur_tag.as_str() {
                        "id" => cur_id.push_str(&t),
                        "name" => cur_name.push_str(&t),
                        "body" => cur_body.push_str(&t),
                        _ => {}
                    }
                }
            }
            Ok(Event::CData(e)) => {
                if in_string && cur_tag == "body" {
                    cur_body.push_str(&String::from_utf8_lossy(e.as_ref()));
                }
            }
            Ok(Event::End(e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if tag == "string" && in_string {
                    if let Ok(id) = cur_id.trim().parse::<u32>() {
                        if !cur_name.trim().is_empty() {
                            out.insert(ClientStringEntry {
                                id,
                                name: cur_name.trim().to_string(),
                                body: cur_body.trim().to_string(),
                            });
                            added += 1;
                        }
                    }
                    in_string = false;
                    cur_tag.clear();
                } else if in_string && tag == cur_tag {
                    cur_tag.clear();
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(EgError::Parse {
                    format: "AION_STRING_XML".into(),
                    message: format!("Erro XML na posição {}: {e}", reader.buffer_position()),
                });
            }
            _ => {}
        }
        buf.clear();
    }
    Ok(added)
}

/// Streaming extractor for Aion client entity XMLs (`<client_item>`, `<npc_client>`, `<skill_base_client>`, `<quest>`, `<data>`, etc.).
/// Keeps memory bounded by capturing only scalar child fields and attributes up to `max_records`.
pub fn extract_xml_records(
    xml_utf8: &str,
    record_tags: &[&str],
    max_records: usize,
) -> EgResult<Vec<ClientXmlRecord>> {
    let mut reader = Reader::from_str(xml_utf8);
    reader.config_mut().trim_text(true);

    let mut records = Vec::new();
    let mut depth = 0usize;
    let mut active: Option<(usize, ClientXmlRecord)> = None;
    let mut active_field: Option<String> = None;

    let mut buf = Vec::new();
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                depth += 1;
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                let tag_lower = tag.to_ascii_lowercase();

                if active.is_none()
                    && (record_tags.is_empty() && depth == 2
                        || record_tags.iter().any(|rt| rt.eq_ignore_ascii_case(&tag_lower)))
                {
                    let mut fields = HashMap::new();
                    let mut id = None;
                    let mut name = None;
                    let mut desc = None;
                    for attr in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(attr.key.as_ref()).to_ascii_lowercase();
                        let v = attr.unescape_value().unwrap_or_default().into_owned();
                        if k == "id" || k == "npcid" || k == "skill_id" {
                            id = v.trim().parse::<u64>().ok();
                        } else if k == "name" || k == "cname" {
                            name = Some(v.clone());
                        } else if k == "desc" || k == "description" {
                            desc = Some(v.clone());
                        }
                        fields.insert(k, v);
                    }
                    active = Some((
                        depth,
                        ClientXmlRecord {
                            tag: tag_lower,
                            id,
                            name,
                            desc,
                            fields,
                        },
                    ));
                } else if let Some((rec_depth, _)) = &active {
                    if depth == rec_depth + 1 {
                        active_field = Some(tag_lower);
                    }
                }
            }
            Ok(Event::Empty(e)) => {
                let tag_lower = String::from_utf8_lossy(e.name().as_ref()).to_ascii_lowercase();
                if active.is_none()
                    && (record_tags.is_empty() && depth == 1
                        || record_tags.iter().any(|rt| rt.eq_ignore_ascii_case(&tag_lower)))
                {
                    let mut fields = HashMap::new();
                    let mut id = None;
                    let mut name = None;
                    let mut desc = None;
                    for attr in e.attributes().flatten() {
                        let k = String::from_utf8_lossy(attr.key.as_ref()).to_ascii_lowercase();
                        let v = attr.unescape_value().unwrap_or_default().into_owned();
                        if k == "id" || k == "npcid" || k == "skill_id" {
                            id = v.trim().parse::<u64>().ok();
                        } else if k == "name" || k == "cname" {
                            name = Some(v.clone());
                        } else if k == "desc" {
                            desc = Some(v.clone());
                        }
                        fields.insert(k, v);
                    }
                    records.push(ClientXmlRecord {
                        tag: tag_lower,
                        id,
                        name,
                        desc,
                        fields,
                    });
                    if records.len() >= max_records {
                        break;
                    }
                }
            }
            Ok(Event::Text(e)) => {
                if let (Some((_, rec)), Some(field_name)) = (&mut active, &active_field) {
                    let v = e.unescape().unwrap_or_default().trim().to_string();
                    if !v.is_empty() {
                        if field_name == "id" && rec.id.is_none() {
                            rec.id = v.parse::<u64>().ok();
                        } else if field_name == "name" && rec.name.is_none() {
                            rec.name = Some(v.clone());
                        } else if field_name == "desc" && rec.desc.is_none() {
                            rec.desc = Some(v.clone());
                        }
                        if rec.fields.len() < 64 {
                            rec.fields.entry(field_name.clone()).or_insert(v);
                        }
                    }
                }
            }
            Ok(Event::End(_)) => {
                if let Some((rec_depth, _)) = &active {
                    if depth == *rec_depth + 1 {
                        active_field = None;
                    } else if depth == *rec_depth {
                        let (_, rec) = active.take().unwrap();
                        records.push(rec);
                        if records.len() >= max_records {
                            break;
                        }
                    }
                }
                depth = depth.saturating_sub(1);
            }
            Ok(Event::Eof) => break,
            Err(_) => {
                // Tolerate occasional malformed official NCsoft XML trailing tags cleanly
                break;
            }
            _ => {}
        }
        buf.clear();
    }

    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_double_utf16le_bom_and_parses_strings() {
        let xml = "<?xml version=\"1.0\" encoding=\"utf-16\"?>\n<strings><string><id>101</id><name>STR_SWORD_01</name><body>Espada da Academia</body></string></strings>";
        let mut raw = vec![0xFF, 0xFE, 0xFF, 0xFE]; // Double BOM!
        for u in xml.encode_utf16() {
            raw.extend_from_slice(&u.to_le_bytes());
        }
        let decoded = decode_xml_bytes_to_utf8(&raw).unwrap();
        assert!(decoded.contains("encoding=\"UTF-8\""));

        let mut table = ClientStringTable::default();
        let n = parse_string_table_xml(&decoded, &mut table).unwrap();
        assert_eq!(n, 1);
        assert_eq!(table.resolve_desc("str_sword_01").unwrap().id, 101);
        assert_eq!(
            table.resolve_desc("STR_SWORD_01").unwrap().body,
            "Espada da Academia"
        );
    }

    #[test]
    fn extracts_client_item_records_streaming() {
        let xml = r#"<client_items>
            <client_item><id>100000001</id><name>sword_a</name><desc>STR_SWORD_A</desc><weapon_type>1h_sword</weapon_type></client_item>
            <client_item><id>100000002</id><name>bow_b</name><desc>STR_BOW_B</desc><weapon_type>bow</weapon_type></client_item>
        </client_items>"#;
        let recs = extract_xml_records(xml, &["client_item"], 100).unwrap();
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].id, Some(100000001));
        assert_eq!(recs[0].name.as_deref(), Some("sword_a"));
        assert_eq!(recs[1].fields.get("weapon_type").map(String::as_str), Some("bow"));
    }
}
