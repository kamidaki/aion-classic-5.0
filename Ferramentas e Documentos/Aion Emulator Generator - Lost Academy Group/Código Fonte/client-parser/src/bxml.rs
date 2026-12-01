use eg_core::{EgError, EgResult};
use serde::{Deserialize, Serialize};

pub const BXML_MAGIC: u8 = 0x80;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct BxmlNode {
    pub tag: String,
    pub text: Option<String>,
    pub attributes: Vec<(String, String)>,
    pub children: Vec<BxmlNode>,
}

pub fn is_bxml(bytes: &[u8]) -> bool {
    bytes.len() >= 4 && bytes[0] == BXML_MAGIC
}

struct Cursor<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn read_u8(&mut self) -> EgResult<u8> {
        if self.pos >= self.data.len() {
            return Err(EgError::Parse {
                format: "AION_BXML".into(),
                message: format!("EOF inesperado em offset {}", self.pos),
            });
        }
        let b = self.data[self.pos];
        self.pos += 1;
        Ok(b)
    }

    /// Reads an unsigned LEB128 varint (7 bits per byte, bit 0x80 = continuation).
    fn read_varint(&mut self) -> EgResult<usize> {
        let mut result: u64 = 0;
        let mut shift: u32 = 0;
        loop {
            if shift >= 63 {
                return Err(EgError::Parse {
                    format: "AION_BXML".into(),
                    message: format!("Overflow de varint em offset {}", self.pos),
                });
            }
            let b = self.read_u8()?;
            result |= ((b & 0x7F) as u64) << shift;
            if (b & 0x80) == 0 {
                return Ok(result as usize);
            }
            shift += 7;
        }
    }

    fn read_slice(&mut self, len: usize) -> EgResult<&'a [u8]> {
        if self.pos.saturating_add(len) > self.data.len() {
            return Err(EgError::Parse {
                format: "AION_BXML".into(),
                message: format!(
                    "Slice fora dos limites (pos={}, len={}, total={})",
                    self.pos,
                    len,
                    self.data.len()
                ),
            });
        }
        let s = &self.data[self.pos..self.pos + len];
        self.pos += len;
        Ok(s)
    }
}

struct StringTable<'a> {
    raw: &'a [u8],
}

impl<'a> StringTable<'a> {
    /// Looks up a NUL-terminated UTF-16LE string indexed by **16-bit code units** (`idx * 2` bytes).
    fn get(&self, code_unit_idx: usize) -> EgResult<String> {
        let byte_start = code_unit_idx.checked_mul(2).ok_or_else(|| EgError::Parse {
            format: "AION_BXML".into(),
            message: "Overflow no índice da string table".into(),
        })?;
        if byte_start >= self.raw.len() {
            return Err(EgError::Parse {
                format: "AION_BXML".into(),
                message: format!(
                    "Índice de string fora da tabela (idx={code_unit_idx}, byte_start={byte_start}, table_len={})",
                    self.raw.len()
                ),
            });
        }
        let mut units = Vec::new();
        let mut pos = byte_start;
        while pos + 1 < self.raw.len() {
            let u = u16::from_le_bytes([self.raw[pos], self.raw[pos + 1]]);
            if u == 0 {
                break;
            }
            units.push(u);
            pos += 2;
        }
        Ok(String::from_utf16_lossy(&units))
    }
}

/// Decodes Aion Binary XML (`magic == 0x80`) into a structured `BxmlNode` tree.
/// Strictly follows the verified Classic 5.0 ordering:
/// `tag_idx`, `flags`, `text` (`flags & 1`), `attributes` (`flags & 2`), `children` (`flags & 4`).
pub fn decode_bxml(bytes: &[u8]) -> EgResult<BxmlNode> {
    let mut cur = Cursor::new(bytes);
    let magic = cur.read_u8()?;
    if magic != BXML_MAGIC {
        return Err(EgError::Parse {
            format: "AION_BXML".into(),
            message: format!("Magic inválido: esperado 0x80, obtido 0x{magic:02X}"),
        });
    }

    let table_byte_len = cur.read_varint()?;
    if table_byte_len % 2 != 0 {
        return Err(EgError::Parse {
            format: "AION_BXML".into(),
            message: format!("Comprimento ímpar da string table UTF-16LE ({table_byte_len})"),
        });
    }
    let table_raw = cur.read_slice(table_byte_len)?;
    let table = StringTable { raw: table_raw };
    parse_node(&mut cur, &table, 0)
}

fn parse_node(cur: &mut Cursor<'_>, table: &StringTable<'_>, depth: usize) -> EgResult<BxmlNode> {
    if depth > 256 {
        return Err(EgError::Parse {
            format: "AION_BXML".into(),
            message: "Profundidade máxima de elementos BXML excedida (256)".into(),
        });
    }
    let tag_idx = cur.read_varint()?;
    let tag = table.get(tag_idx)?;
    let flags = cur.read_varint()?;
    if flags > 7 {
        return Err(EgError::Parse {
            format: "AION_BXML".into(),
            message: format!("Flags BXML inválidas ({flags}) na tag '{tag}'"),
        });
    }

    // CRITICAL: Text (bit 0) MUST be read BEFORE attributes (bit 1)!
    let text = if (flags & 1) != 0 {
        let text_idx = cur.read_varint()?;
        Some(table.get(text_idx)?)
    } else {
        None
    };

    let mut attributes = Vec::new();
    if (flags & 2) != 0 {
        let attr_count = cur.read_varint()?;
        attributes.reserve(attr_count.min(1024));
        for _ in 0..attr_count {
            let k_idx = cur.read_varint()?;
            let v_idx = cur.read_varint()?;
            attributes.push((table.get(k_idx)?, table.get(v_idx)?));
        }
    }

    let mut children = Vec::new();
    if (flags & 4) != 0 {
        let child_count = cur.read_varint()?;
        children.reserve(child_count.min(4096));
        for _ in 0..child_count {
            children.push(parse_node(cur, table, depth + 1)?);
        }
    }

    Ok(BxmlNode {
        tag,
        text,
        attributes,
        children,
    })
}

pub fn decode_bxml_to_xml_string(bytes: &[u8]) -> EgResult<String> {
    let root = decode_bxml(bytes)?;
    let mut out = String::with_capacity(bytes.len().saturating_mul(2).min(4 * 1024 * 1024));
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    write_node_xml(&root, 0, &mut out);
    Ok(out)
}

fn write_node_xml(node: &BxmlNode, indent: usize, out: &mut String) {
    for _ in 0..indent {
        out.push_str("  ");
    }
    out.push('<');
    out.push_str(&node.tag);
    for (k, v) in &node.attributes {
        out.push(' ');
        out.push_str(k);
        out.push_str("=\"");
        escape_attr(v, out);
        out.push('"');
    }

    if node.children.is_empty() && node.text.as_deref().unwrap_or("").is_empty() {
        out.push_str("/>\n");
        return;
    }

    out.push('>');
    if let Some(ref txt) = node.text {
        escape_text(txt, out);
    }
    if !node.children.is_empty() {
        out.push('\n');
        for ch in &node.children {
            write_node_xml(ch, indent + 1, out);
        }
        for _ in 0..indent {
            out.push_str("  ");
        }
    }
    out.push_str("</");
    out.push_str(&node.tag);
    out.push_str(">\n");
}

fn escape_text(s: &str, out: &mut String) {
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
}

fn escape_attr(s: &str, out: &mut String) {
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn push_varint(out: &mut Vec<u8>, mut val: usize) {
        loop {
            let mut b = (val & 0x7F) as u8;
            val >>= 7;
            if val != 0 {
                b |= 0x80;
            }
            out.push(b);
            if val == 0 {
                break;
            }
        }
    }

    fn build_table(strings: &[&str]) -> (Vec<u8>, Vec<usize>) {
        let mut raw = Vec::new();
        let mut indices = Vec::new();
        for s in strings {
            indices.push(raw.len() / 2); // UTF-16 code-unit index!
            for u in s.encode_utf16() {
                raw.extend_from_slice(&u.to_le_bytes());
            }
            raw.extend_from_slice(&0u16.to_le_bytes());
        }
        (raw, indices)
    }

    #[test]
    fn decodes_bxml_with_both_text_and_attributes_in_correct_order() {
        // Tests the exact Classic 5.0 bug case (flags = 1 | 2 = 3: text BEFORE attributes!)
        let (table, idx) = build_table(&["root", "item", "id", "100000001", "Espada Épica"]);
        let mut blob = vec![BXML_MAGIC];
        push_varint(&mut blob, table.len());
        blob.extend_from_slice(&table);

        // <root> (flags = 4: children only)
        push_varint(&mut blob, idx[0]);
        push_varint(&mut blob, 4);
        push_varint(&mut blob, 1);

        // <item id="100000001">Espada Épica</item> (flags = 1 | 2 = 3)
        push_varint(&mut blob, idx[1]);
        push_varint(&mut blob, 3);
        push_varint(&mut blob, idx[4]); // text FIRST!
        push_varint(&mut blob, 1); // attr_count
        push_varint(&mut blob, idx[2]); // key = id
        push_varint(&mut blob, idx[3]); // val = 100000001

        let node = decode_bxml(&blob).unwrap();
        assert_eq!(node.tag, "root");
        assert_eq!(node.children.len(), 1);
        assert_eq!(node.children[0].tag, "item");
        assert_eq!(node.children[0].text.as_deref(), Some("Espada Épica"));
        assert_eq!(
            node.children[0].attributes,
            vec![("id".to_string(), "100000001".to_string())]
        );

        let xml = decode_bxml_to_xml_string(&blob).unwrap();
        assert!(xml.contains("<item id=\"100000001\">Espada Épica</item>"));
    }
}
