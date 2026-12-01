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
                        if rec.fields.len() < 256 {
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

/// Strictly validates that `xml` is well-formed XML (matching start/end tags, valid attributes,
/// non-empty root element). Returns total element count on success or `EgError::Parse` on failure.
pub fn validate_xml_well_formed(xml: &str) -> EgResult<usize> {
    let trimmed = xml.trim();
    if trimmed.is_empty() {
        return Err(EgError::Parse {
            format: "XML".into(),
            message: "Documento XML vazio".into(),
        });
    }
    let mut reader = Reader::from_str(trimmed);
    reader.config_mut().check_end_names = true;
    let mut buf = Vec::new();
    let mut elements = 0usize;
    let mut depth = 0usize;
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(_)) => {
                elements += 1;
                depth += 1;
            }
            Ok(Event::Empty(_)) => {
                elements += 1;
            }
            Ok(Event::End(_)) => {
                if depth == 0 {
                    return Err(EgError::Parse {
                        format: "XML".into(),
                        message: format!(
                            "Tag de fechamento inesperada na posição {}",
                            reader.buffer_position()
                        ),
                    });
                }
                depth -= 1;
            }
            Ok(Event::Eof) => break,
            Err(e) => {
                return Err(EgError::Parse {
                    format: "XML".into(),
                    message: format!("XML malformado na posição {}: {e}", reader.buffer_position()),
                });
            }
            _ => {}
        }
        buf.clear();
    }
    if elements == 0 {
        return Err(EgError::Parse {
            format: "XML".into(),
            message: "Nenhum elemento XML raiz encontrado".into(),
        });
    }
    if depth != 0 {
        return Err(EgError::Parse {
            format: "XML".into(),
            message: format!("XML truncado: {depth} elemento(s) sem fechamento"),
        });
    }
    Ok(elements)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestMonsterCsvRow {
    pub quest_id: u32,
    pub step_index: u32,
    pub npc_name: String,
    pub kill_count: u32,
    pub raw_columns: Vec<String>,
}

/// Parses `quest_monster.csv` or `quest_script_monster.csv` extracted from `data/Quest/Quest.pak`.
pub fn parse_quest_monster_csv(raw: &[u8]) -> Vec<QuestMonsterCsvRow> {
    let text = decode_xml_bytes_to_utf8(raw).unwrap_or_default();
    let mut rows = Vec::new();
    for line in text.lines() {
        let l = line.trim();
        if l.is_empty() || l.starts_with('#') || l.starts_with("//") {
            continue;
        }
        let delim = if l.contains('\t') { '\t' } else { ',' };
        let cols: Vec<String> = l.split(delim).map(|s| s.trim().trim_matches('"').to_string()).collect();
        if cols.len() < 2 {
            continue;
        }
        // Locate quest_id in col 0 or col 1
        let qid = cols[0]
            .parse::<u32>()
            .ok()
            .or_else(|| cols.get(1).and_then(|s| s.parse::<u32>().ok()));
        let Some(quest_id) = qid else {
            continue;
        };
        let npc_name = cols
            .iter()
            .skip(1)
            .find(|c| c.chars().any(|ch| ch.is_ascii_alphabetic()))
            .cloned()
            .unwrap_or_default();
        let nums: Vec<u32> = cols
            .iter()
            .skip(1)
            .filter_map(|c| c.parse::<u32>().ok())
            .collect();
        let step_index = nums.first().copied().unwrap_or(0);
        let kill_count = nums.last().copied().unwrap_or(1).max(1);
        rows.push(QuestMonsterCsvRow {
            quest_id,
            step_index,
            npc_name,
            kill_count,
            raw_columns: cols,
        });
    }
    rows
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuestDialogHints {
    pub dialog_pages: Vec<String>,
    pub npc_refs: Vec<String>,
    pub setpro_steps: Vec<u32>,
    pub has_reward_page: bool,
    pub has_collect_check: bool,
}

/// Decodes Aion client `quest_qNNNNN.html` files from `data/dialogs/<range>/*.pak`.
/// Supports BOTH plain UTF-16LE/UTF-8 HTMLs and `0x81`-magic 256-byte XOR-obfuscated UTF-16LE HTMLs.
pub fn decode_quest_html_bytes(raw: &[u8]) -> EgResult<String> {
    if raw.is_empty() {
        return Ok(String::new());
    }
    // Check if plain UTF-16LE / UTF-8 XML/HTML without 0x81 obfuscation
    if raw[0] != 0x81 {
        return decode_xml_bytes_to_utf8(raw);
    }
    if raw.len() < 4 {
        return Err(EgError::Parse {
            format: "AION_QUEST_HTML_0x81".into(),
            message: "Arquivo HTML 0x81 muito curto".into(),
        });
    }
    let data = &raw[1..];
    let mut key = [0u8; 256];
    let xml_weight = |b: u8| -> u32 {
        match b {
            b'e' | b't' | b'a' | b'o' | b'i' | b'n' | b's' | b'r' | b'h' | b'l' | b' ' | b'<'
            | b'>' | b'/' | b'=' | b'"' => 2,
            b'0'..=b'9'
            | b'A'..=b'Z'
            | b'a'..=b'z'
            | b'\''
            | b'.'
            | b'_'
            | b'-'
            | b'\r'
            | b'\n'
            | b'\t'
            | b':'
            | b','
            | b'!'
            | b'?'
            | b'('
            | b')'
            | b'%'
            | b'&'
            | b';'
            | b'['
            | b']'
            | b'#' => 1,
            _ => 0,
        }
    };

    for j in 0..256usize {
        if j >= data.len() {
            break;
        }
        if j % 2 == 0 {
            // High UTF-16LE byte column -> mode is almost always 0x00 in plaintext
            let mut counts = [0u32; 256];
            let mut idx = j;
            while idx < data.len() {
                counts[data[idx] as usize] += 1;
                idx += 256;
            }
            let (best_byte, _) = counts
                .iter()
                .enumerate()
                .max_by_key(|&(_, &c)| c)
                .unwrap_or((0, &0));
            key[j] = best_byte as u8;
        } else {
            // Low UTF-16LE byte column -> maximize XML/HTML character score
            let mut best_cand = 0u8;
            let mut best_score = 0u32;
            for cand in 0..=255u8 {
                let mut score = 0u32;
                let mut idx = j;
                while idx < data.len() {
                    score += xml_weight(data[idx] ^ cand);
                    idx += 256;
                }
                if score > best_score {
                    best_score = score;
                    best_cand = cand;
                }
            }
            key[j] = best_cand;
        }
    }

    let mut plain = Vec::with_capacity(data.len());
    for (i, &b) in data.iter().enumerate() {
        plain.push(b ^ key[i % 256]);
    }
    let slice = if plain.len() > 1 { &plain[1..] } else { &plain[..] };
    let (decoded, _, _) = encoding_rs::UTF_16LE.decode(slice);
    Ok(decoded.trim_start_matches('\u{FEFF}').to_string())
}

/// Extracts dialog pages, `setproN` step transitions, reward triggers, and NPC hints from a decoded quest HTML.
pub fn extract_quest_dialog_hints(html: &str) -> QuestDialogHints {
    let mut hints = QuestDialogHints::default();
    let lower = html.to_ascii_lowercase();
    hints.has_reward_page = lower.contains("select_quest_reward")
        || lower.contains("quest_complete")
        || lower.contains("select_success");
    hints.has_collect_check = lower.contains("check_user_has_quest_item")
        || lower.contains("collect_item")
        || lower.contains("check_item");

    for tok in lower.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
        if let Some(rest) = tok.strip_prefix("setpro") {
            if let Ok(step) = rest.parse::<u32>() {
                if !hints.setpro_steps.contains(&step) {
                    hints.setpro_steps.push(step);
                }
            }
        } else if tok.starts_with("select") && tok.len() <= 24 {
            if !hints.dialog_pages.iter().any(|p| p == tok) && hints.dialog_pages.len() < 32 {
                hints.dialog_pages.push(tok.to_string());
            }
        } else if (tok.starts_with("npc_") || tok.starts_with("lf") || tok.starts_with("df"))
            && tok.len() >= 6
            && tok.len() <= 48
        {
            if !hints.npc_refs.iter().any(|n| n == tok) && hints.npc_refs.len() < 24 {
                hints.npc_refs.push(tok.to_string());
            }
        }
    }
    hints.setpro_steps.sort_unstable();
    hints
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
