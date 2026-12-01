use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};

static CM_REG_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"packets\s*\[\s*(\d+|0x[0-9a-fA-F]+)\s*\]\s*=\s*new\s+PacketInfo<>\s*\(\s*([A-Za-z0-9_]+)\.class\s*,\s*([^)]+)\)")
        .expect("valid regex")
});
static CM_COMMENTED_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"//\s*packets\s*\[\s*(\d+|0x[0-9a-fA-F]+)\s*\]\s*=\s*.*\[([CS]_[A-Za-z0-9_]+)")
        .expect("valid regex")
});
static SM_REG_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"addPacketOpcode\s*\(\s*(\d+|0x[0-9a-fA-F]+)\s*,\s*([A-Za-z0-9_]+)\.class\s*\)")
        .expect("valid regex")
});
static SM_COMMENTED_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"//\s*addPacketOpcode\s*\(\s*(\d+|0x[0-9a-fA-F]+).*\[([CS]_[A-Za-z0-9_]+)")
        .expect("valid regex")
});
static BRACKET_TAG_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\[([CS]_[A-Za-z0-9_]+)(?:\s*\(([^)]+)\))?\]").expect("valid regex"));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredPacket {
    pub direction: String, // "C->S" or "S->C"
    pub opcode: u16,
    pub class_name: String,
    pub states: Vec<String>,
    pub client_native_name: Option<String>,
    pub ghidra_hint: Option<String>,
    pub commented_out: bool,
    pub source_line: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CryptConstants {
    pub static_server_packet_code: Option<u8>,
    pub server_opcode_offset: Option<u16>,
    pub server_opcode_xor: Option<u16>,
    pub client_opcode_xor: Option<u16>,
    pub client_opcode_offset: Option<u16>,
    pub key_xor_mask: Option<u32>,
    pub key_add_offset: Option<u32>,
}

fn parse_u16_lit(s: &str) -> Option<u16> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u16::from_str_radix(hex, 16).ok()
    } else {
        t.parse::<u16>().ok()
    }
}

pub fn parse_client_packet_factory(source: &str) -> Vec<RegisteredPacket> {
    let mut out = Vec::new();
    for (idx, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        let line_no = idx + 1;
        let (native_name, ghidra_hint) = extract_bracket_hint(trimmed);

        if trimmed.starts_with("//") {
            if let Some(cap) = CM_COMMENTED_RE.captures(trimmed) {
                if let Some(op) = parse_u16_lit(&cap[1]) {
                    out.push(RegisteredPacket {
                        direction: "C->S".to_string(),
                        opcode: op,
                        class_name: format!("UNIMPLEMENTED_{}", &cap[2]),
                        states: Vec::new(),
                        client_native_name: Some(cap[2].to_string()),
                        ghidra_hint,
                        commented_out: true,
                        source_line: line_no,
                    });
                }
            }
            continue;
        }

        if let Some(cap) = CM_REG_RE.captures(trimmed) {
            if let Some(op) = parse_u16_lit(&cap[1]) {
                let states = cap[3]
                    .split(',')
                    .map(|s| s.trim().trim_start_matches("State.").to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                out.push(RegisteredPacket {
                    direction: "C->S".to_string(),
                    opcode: op,
                    class_name: cap[2].to_string(),
                    states,
                    client_native_name: native_name,
                    ghidra_hint,
                    commented_out: false,
                    source_line: line_no,
                });
            }
        }
    }
    out
}

pub fn parse_server_packet_opcodes(source: &str) -> Vec<RegisteredPacket> {
    let mut out = Vec::new();
    for (idx, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        let line_no = idx + 1;
        let (native_name, ghidra_hint) = extract_bracket_hint(trimmed);

        if trimmed.starts_with("//") {
            if let Some(cap) = SM_COMMENTED_RE.captures(trimmed) {
                if let Some(op) = parse_u16_lit(&cap[1]) {
                    out.push(RegisteredPacket {
                        direction: "S->C".to_string(),
                        opcode: op,
                        class_name: format!("UNIMPLEMENTED_{}", &cap[2]),
                        states: Vec::new(),
                        client_native_name: Some(cap[2].to_string()),
                        ghidra_hint,
                        commented_out: true,
                        source_line: line_no,
                    });
                }
            }
            continue;
        }

        if let Some(cap) = SM_REG_RE.captures(trimmed) {
            if let Some(op) = parse_u16_lit(&cap[1]) {
                out.push(RegisteredPacket {
                    direction: "S->C".to_string(),
                    opcode: op,
                    class_name: cap[2].to_string(),
                    states: Vec::new(),
                    client_native_name: native_name,
                    ghidra_hint,
                    commented_out: false,
                    source_line: line_no,
                });
            }
        }
    }
    out
}

pub fn parse_crypt_java(source: &str) -> CryptConstants {
    let mut c = CryptConstants::default();
    if let Ok(re) = Regex::new(r"staticServerPacketCode\s*=\s*0x([0-9A-Fa-f]+)") {
        if let Some(cap) = re.captures(source) {
            c.static_server_packet_code = u8::from_str_radix(&cap[1], 16).ok();
        }
    }
    if let Ok(re) = Regex::new(r"\(opcode\s*\+\s*0x([0-9A-Fa-f]+)\)\s*\^\s*0x([0-9A-Fa-f]+)") {
        if let Some(cap) = re.captures(source) {
            c.server_opcode_offset = u16::from_str_radix(&cap[1], 16).ok();
            c.server_opcode_xor = u16::from_str_radix(&cap[2], 16).ok();
        }
    }
    if let Ok(re) = Regex::new(r"\(opcode\s*\^\s*0x([0-9A-Fa-f]+)\)\s*-\s*0x([0-9A-Fa-f]+)") {
        if let Some(cap) = re.captures(source) {
            c.client_opcode_xor = u16::from_str_radix(&cap[1], 16).ok();
            c.client_opcode_offset = u16::from_str_radix(&cap[2], 16).ok();
        }
    }
    if let Ok(re) = Regex::new(r"\(key\s*\^\s*0x([0-9A-Fa-f]+)\)\s*\+\s*0x([0-9A-Fa-f]+)") {
        if let Some(cap) = re.captures(source) {
            c.key_xor_mask = u32::from_str_radix(&cap[1], 16).ok();
            c.key_add_offset = u32::from_str_radix(&cap[2], 16).ok();
        }
    }
    c
}

fn extract_bracket_hint(line: &str) -> (Option<String>, Option<String>) {
    if let Some(cap) = BRACKET_TAG_RE.captures(line) {
        let native = Some(cap[1].to_string());
        let hint = cap.get(2).map(|m| m.as_str().to_string());
        (native, hint)
    } else {
        (None, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_packet_registries_and_crypt() {
        let cm_src = r#"
packets[0] = new PacketInfo<>(CM_VERSION_CHECK.class, State.CONNECTED); // [C_VERSION (VersionPacket)]
// packets[24] = [C_TOGGLE_CHEST (ToggleChestPacket)]
packets[33] = new PacketInfo<>(CM_CASTSPELL.class, State.IN_GAME); // [C_USE_SKILL (UseSkillPacket)]
"#;
        let cms = parse_client_packet_factory(cm_src);
        assert_eq!(cms.len(), 3);
        assert_eq!(cms[0].opcode, 0);
        assert_eq!(cms[0].class_name, "CM_VERSION_CHECK");
        assert!(cms[1].commented_out);
        assert_eq!(cms[2].client_native_name.as_deref(), Some("C_USE_SKILL"));

        let sm_src = r#"
addPacketOpcode(0, SM_VERSION_CHECK.class); // [S_VERSION_CHECK]
addPacketOpcode(14, SM_NPC_INFO.class); // [S_PUT_NPC]
"#;
        let sms = parse_server_packet_opcodes(sm_src);
        assert_eq!(sms.len(), 2);
        assert_eq!(sms[1].opcode, 14);
        assert_eq!(sms[1].client_native_name.as_deref(), Some("S_PUT_NPC"));
    }
}
