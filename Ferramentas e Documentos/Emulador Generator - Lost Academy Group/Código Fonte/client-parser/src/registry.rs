use crate::binary_formats::{inspect_fx_header, inspect_path_dat, inspect_pe_bytes, shannon_entropy};
use crate::bxml::{decode_bxml, is_bxml};
use crate::pak::PakArchive;
use crate::xml_text::decode_xml_bytes_to_utf8;
use eg_core::EgResult;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ArtifactKind {
    AionPak,
    AionBxml,
    XmlText,
    EncryptedQuestHtml,
    AionCabAnimation,
    AionFx,
    AionPathDat,
    PeBinary,
    Pcapng,
    IniOrConfig,
    CsvOrTable,
    UnknownBinary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedArtifact {
    pub format_id: String,
    pub kind: ArtifactKind,
    pub valid: bool,
    pub summary: String,
    pub item_count: usize,
    pub metadata: serde_json::Value,
}

/// Extensible plugin trait for registering new file-format parsers without changing the engine core.
pub trait ClientFormatParser: Send + Sync {
    fn format_id(&self) -> &'static str;
    fn priority(&self) -> u32;
    fn can_parse(&self, path: &Path, magic: &[u8]) -> bool;
    fn parse(&self, path: &Path, sample_or_full: &[u8]) -> EgResult<ParsedArtifact>;
}

pub struct ParserRegistry {
    parsers: Vec<Box<dyn ClientFormatParser>>,
}

impl Default for ParserRegistry {
    fn default() -> Self {
        Self::with_builtin_parsers()
    }
}

impl ParserRegistry {
    pub fn new() -> Self {
        Self {
            parsers: Vec::new(),
        }
    }

    pub fn with_builtin_parsers() -> Self {
        let mut reg = Self::new();
        reg.register(Box::new(PakParser));
        reg.register(Box::new(PeParser));
        reg.register(Box::new(BxmlParser));
        reg.register(Box::new(QuestHtml81Parser));
        reg.register(Box::new(FxParser));
        reg.register(Box::new(CabParser));
        reg.register(Box::new(PathDatParser));
        reg.register(Box::new(PcapngParser));
        reg.register(Box::new(XmlTextParser));
        reg.register(Box::new(ConfigIniParser));
        reg.register(Box::new(CsvParser));
        reg
    }

    pub fn register(&mut self, parser: Box<dyn ClientFormatParser>) {
        self.parsers.push(parser);
        self.parsers.sort_by(|a, b| b.priority().cmp(&a.priority()));
    }

    pub fn registered_formats(&self) -> Vec<&'static str> {
        self.parsers.iter().map(|p| p.format_id()).collect()
    }

    /// Identifies and parses an artifact using registered parsers; NEVER treats unknown binaries as XML/text.
    pub fn identify_and_parse(&self, path: &Path, data: &[u8]) -> ParsedArtifact {
        let magic = &data[..data.len().min(64)];
        for parser in &self.parsers {
            if parser.can_parse(path, magic) {
                match parser.parse(path, data) {
                    Ok(art) => return art,
                    Err(e) => {
                        return ParsedArtifact {
                            format_id: parser.format_id().to_string(),
                            kind: ArtifactKind::UnknownBinary,
                            valid: false,
                            summary: format!("Falha de validação ({}): {e}", parser.format_id()),
                            item_count: 0,
                            metadata: serde_json::json!({ "error": e.to_string() }),
                        };
                    }
                }
            }
        }
        let hex_head = hex::encode(&magic[..magic.len().min(16)]);
        let entropy = shannon_entropy(data);
        ParsedArtifact {
            format_id: "unknown_binary".to_string(),
            kind: ArtifactKind::UnknownBinary,
            valid: true,
            summary: format!("Binário não classificado (magic={hex_head}, entropia={entropy:.2})"),
            item_count: 0,
            metadata: serde_json::json!({ "magic_hex": hex_head, "entropy": entropy }),
        }
    }
}

struct PakParser;
impl ClientFormatParser for PakParser {
    fn format_id(&self) -> &'static str {
        "aion_pak"
    }
    fn priority(&self) -> u32 {
        100
    }
    fn can_parse(&self, path: &Path, magic: &[u8]) -> bool {
        let ext_ok = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("pak"))
            .unwrap_or(false);
        ext_ok
            || magic.starts_with(&[0xAF, 0xB4, 0xFC, 0xFB])
            || magic.starts_with(&[0x50, 0x4B, 0x03, 0x04])
    }
    fn parse(&self, path: &Path, _data: &[u8]) -> EgResult<ParsedArtifact> {
        let pak = PakArchive::open(path)?;
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::AionPak,
            valid: true,
            summary: format!("{:?} ({} arquivos internos)", pak.kind, pak.entries.len()),
            item_count: pak.entries.len(),
            metadata: serde_json::json!({
                "kind": pak.kind,
                "entry_count": pak.entries.len()
            }),
        })
    }
}

struct PeParser;
impl ClientFormatParser for PeParser {
    fn format_id(&self) -> &'static str {
        "pe_binary"
    }
    fn priority(&self) -> u32 {
        95
    }
    fn can_parse(&self, path: &Path, magic: &[u8]) -> bool {
        magic.starts_with(b"MZ")
            || path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| {
                    e.eq_ignore_ascii_case("dll")
                        || e.eq_ignore_ascii_case("exe")
                        || e.eq_ignore_ascii_case("bin")
                })
                .unwrap_or(false)
                && magic.starts_with(b"MZ")
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        let pe = inspect_pe_bytes(data)?;
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::PeBinary,
            valid: true,
            summary: format!(
                "PE {} ({} seções, entropia {:.2}, protegido={})",
                pe.architecture,
                pe.sections.len(),
                pe.file_entropy,
                pe.packed_or_protected
            ),
            item_count: pe.sections.len(),
            metadata: serde_json::to_value(&pe).unwrap_or_default(),
        })
    }
}

struct BxmlParser;
impl ClientFormatParser for BxmlParser {
    fn format_id(&self) -> &'static str {
        "aion_bxml"
    }
    fn priority(&self) -> u32 {
        90
    }
    fn can_parse(&self, _path: &Path, magic: &[u8]) -> bool {
        is_bxml(magic)
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        let root = decode_bxml(data)?;
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::AionBxml,
            valid: true,
            summary: format!("BXML <{}> ({} filhos diretos)", root.tag, root.children.len()),
            item_count: root.children.len(),
            metadata: serde_json::json!({ "root_tag": root.tag, "children": root.children.len() }),
        })
    }
}

struct QuestHtml81Parser;
impl ClientFormatParser for QuestHtml81Parser {
    fn format_id(&self) -> &'static str {
        "aion_quest_html_0x81"
    }
    fn priority(&self) -> u32 {
        85
    }
    fn can_parse(&self, path: &Path, magic: &[u8]) -> bool {
        magic.first() == Some(&0x81)
            && path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("html") || e.eq_ignore_ascii_case("htm"))
                .unwrap_or(false)
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::EncryptedQuestHtml,
            valid: data.len() > 2,
            summary: format!("Quest Dialog HTML cifrado 0x81 ({} bytes)", data.len()),
            item_count: 1,
            metadata: serde_json::json!({ "magic": "0x81", "bytes": data.len() }),
        })
    }
}

struct FxParser;
impl ClientFormatParser for FxParser {
    fn format_id(&self) -> &'static str {
        "aion_fx"
    }
    fn priority(&self) -> u32 {
        80
    }
    fn can_parse(&self, _path: &Path, magic: &[u8]) -> bool {
        magic.starts_with(b"CRY") || magic.starts_with(b"FXC")
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        let fx = inspect_fx_header(data)?;
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::AionFx,
            valid: true,
            summary: format!("{} v{} ({} registros)", fx.magic, fx.version, fx.record_count),
            item_count: fx.record_count as usize,
            metadata: serde_json::to_value(&fx).unwrap_or_default(),
        })
    }
}

struct CabParser;
impl ClientFormatParser for CabParser {
    fn format_id(&self) -> &'static str {
        "aion_cab"
    }
    fn priority(&self) -> u32 {
        75
    }
    fn can_parse(&self, path: &Path, _magic: &[u8]) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("cab"))
            .unwrap_or(false)
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::AionCabAnimation,
            valid: data.len() >= 16 && data.len() % 16 == 0,
            summary: format!("Lista de animações .cab Twofish-128 ({} bytes)", data.len()),
            item_count: data.len() / 16,
            metadata: serde_json::json!({ "blocks_16b": data.len() / 16 }),
        })
    }
}

struct PathDatParser;
impl ClientFormatParser for PathDatParser {
    fn format_id(&self) -> &'static str {
        "aion_path_dat"
    }
    fn priority(&self) -> u32 {
        72
    }
    fn can_parse(&self, path: &Path, _magic: &[u8]) -> bool {
        path.file_name()
            .and_then(|n| n.to_str())
            .map(|n| n.to_ascii_lowercase().ends_with("-path.dat"))
            .unwrap_or(false)
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        let info = inspect_path_dat(data)?;
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::AionPathDat,
            valid: true,
            summary: format!(
                "Navigation Grid (block1={}B, block2={})",
                info.block1_len, info.block2_len
            ),
            item_count: info.block2_len.max(0) as usize,
            metadata: serde_json::to_value(&info).unwrap_or_default(),
        })
    }
}

struct PcapngParser;
impl ClientFormatParser for PcapngParser {
    fn format_id(&self) -> &'static str {
        "pcapng"
    }
    fn priority(&self) -> u32 {
        70
    }
    fn can_parse(&self, _path: &Path, magic: &[u8]) -> bool {
        magic.starts_with(&[0x0A, 0x0D, 0x0D, 0x0A])
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::Pcapng,
            valid: true,
            summary: format!("Captura de pacotes PCAPNG ({} bytes)", data.len()),
            item_count: 1,
            metadata: serde_json::json!({ "bytes": data.len() }),
        })
    }
}

struct XmlTextParser;
impl ClientFormatParser for XmlTextParser {
    fn format_id(&self) -> &'static str {
        "xml_text"
    }
    fn priority(&self) -> u32 {
        60
    }
    fn can_parse(&self, path: &Path, magic: &[u8]) -> bool {
        if is_bxml(magic) {
            return false;
        }
        let ext_ok = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("xml") || e.eq_ignore_ascii_case("xsd"))
            .unwrap_or(false);
        if !ext_ok {
            return false;
        }
        // Refuse obviously binary files masquerading with .xml extension
        let utf16_bom = magic.starts_with(&[0xFF, 0xFE]) || magic.starts_with(&[0xFE, 0xFF]);
        let utf8_start = magic
            .iter()
            .skip_while(|&&b| matches!(b, 0xEF | 0xBB | 0xBF | b' ' | b'\t' | b'\r' | b'\n'))
            .next()
            == Some(&b'<');
        utf16_bom || utf8_start || (magic.len() >= 2 && magic[0] == b'<' && magic[1] == 0)
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        let text = decode_xml_bytes_to_utf8(data)?;
        let line_count = text.lines().count();
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::XmlText,
            valid: text.contains('<'),
            summary: format!("XML texto ({line_count} linhas)"),
            item_count: line_count,
            metadata: serde_json::json!({ "lines": line_count }),
        })
    }
}

struct ConfigIniParser;
impl ClientFormatParser for ConfigIniParser {
    fn format_id(&self) -> &'static str {
        "config_ini"
    }
    fn priority(&self) -> u32 {
        50
    }
    fn can_parse(&self, path: &Path, magic: &[u8]) -> bool {
        let ext_ok = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| {
                e.eq_ignore_ascii_case("ini")
                    || e.eq_ignore_ascii_case("cfg")
                    || e.eq_ignore_ascii_case("properties")
            })
            .unwrap_or(false);
        ext_ok && !magic.contains(&0)
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        let txt = String::from_utf8_lossy(data);
        let keys = txt
            .lines()
            .filter(|l| !l.trim().is_empty() && !l.trim_start().starts_with(['#', ';']) && l.contains('='))
            .count();
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::IniOrConfig,
            valid: true,
            summary: format!("Configuração ({keys} chaves)"),
            item_count: keys,
            metadata: serde_json::json!({ "keys": keys }),
        })
    }
}

struct CsvParser;
impl ClientFormatParser for CsvParser {
    fn format_id(&self) -> &'static str {
        "csv_table"
    }
    fn priority(&self) -> u32 {
        45
    }
    fn can_parse(&self, path: &Path, magic: &[u8]) -> bool {
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.eq_ignore_ascii_case("csv"))
            .unwrap_or(false)
            && !magic.contains(&0)
    }
    fn parse(&self, _path: &Path, data: &[u8]) -> EgResult<ParsedArtifact> {
        let txt = String::from_utf8_lossy(data);
        let rows = txt.lines().count().saturating_sub(1);
        Ok(ParsedArtifact {
            format_id: self.format_id().into(),
            kind: ArtifactKind::CsvOrTable,
            valid: true,
            summary: format!("Tabela CSV ({rows} registros)"),
            item_count: rows,
            metadata: serde_json::json!({ "rows": rows }),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_binary_is_never_treated_as_xml() {
        let reg = ParserRegistry::with_builtin_parsers();
        let junk = [0xDE, 0xAD, 0xBE, 0xEF, 0x00, 0x11, 0x22, 0x33];
        let res = reg.identify_and_parse(Path::new("mystery.xml"), &junk);
        assert_eq!(res.kind, ArtifactKind::UnknownBinary);
        assert_eq!(res.format_id, "unknown_binary");
    }
}
