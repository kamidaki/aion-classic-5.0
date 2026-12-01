use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

// Active Classic 5.0 dispatcher: AionPacketHandlerFactory.java
// addPacket(CM_FOO.class, 0x1A4, State.IN_GAME, State.AUTHED);
// addPacket(CM_USER_CLASSIC_HAIRSTYLE.class, CM_USER_CLASSIC_HAIRSTYLE.REGISTER, State.IN_GAME);
static HANDLER_FACTORY_ADD_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"addPacket\s*\(\s*([A-Za-z0-9_]+)\.class\s*,\s*([0-9A-Za-z_xX\.]+)\s*,\s*([^)]+)\)",
    )
    .expect("valid regex")
});

static HANDLER_FACTORY_COMMENTED_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(
        r"//\s*addPacket\s*\(\s*([A-Za-z0-9_]+)\.class\s*,\s*([0-9A-Za-z_xX\.]+)",
    )
    .expect("valid regex")
});

// Legacy AionClientPacketFactory.java
static CM_LEGACY_REG_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"packets\s*\[\s*(\d+|0x[0-9a-fA-F]+)\s*\]\s*=\s*new\s+PacketInfo<>\s*\(\s*([A-Za-z0-9_]+)\.class\s*,\s*([^)]+)\)")
        .expect("valid regex")
});
static CM_LEGACY_COMMENTED_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"//\s*packets\s*\[\s*(\d+|0x[0-9a-fA-F]+)\s*\]\s*=\s*.*\[([CS]_[A-Za-z0-9_]+)")
        .expect("valid regex")
});

// ServerPacketsOpcodes.java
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

static COMMENT_NATIVE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"\b([CS]_[A-Z0-9_]{3,})\b").expect("valid regex"));

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum RegistrationKind {
    #[default]
    PrimaryWire,
    PrimaryLogical,
    RawDecodedAlias,
    LegacyFallback,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisteredPacket {
    pub direction: String, // "C->S" or "S->C"
    /// Logical (decoded) opcode in 16-bit space (`((wire ^ xor) - off) & 0xFFFF` for C->S)
    pub opcode: u16,
    /// Raw wire opcode (for C->S registered in `AionPacketHandlerFactory`)
    #[serde(default)]
    pub wire_opcode: Option<u16>,
    pub class_name: String,
    pub states: Vec<String>,
    pub client_native_name: Option<String>,
    pub ghidra_hint: Option<String>,
    pub commented_out: bool,
    pub source_line: usize,
    #[serde(default)]
    pub source_file: String,
    #[serde(default)]
    pub kind: RegistrationKind,
    #[serde(default)]
    pub overwritten_by_later: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpcodeStateCollision {
    pub state: String,
    pub wire_opcode: u16,
    pub earlier_class: String,
    pub earlier_line: usize,
    pub later_class: String,
    pub later_line: usize,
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

impl CryptConstants {
    /// Strict 16-bit client opcode decoding matching `Crypt.java` & `AionPacketHandler.java:32`.
    pub fn decode_client_wire_u16(&self, wire: u16) -> u16 {
        let xor = self.client_opcode_xor.unwrap_or(0x36);
        let off = self.client_opcode_offset.unwrap_or(0xC4);
        (wire ^ xor).wrapping_sub(off)
    }

    /// Strict 16-bit client opcode encoding matching `Crypt.java`.
    pub fn encode_client_logical_u16(&self, logical: u16) -> u16 {
        let xor = self.client_opcode_xor.unwrap_or(0x36);
        let off = self.client_opcode_offset.unwrap_or(0xC4);
        logical.wrapping_add(off) ^ xor
    }
}

fn parse_u16_lit(s: &str) -> Option<u16> {
    let t = s.trim();
    if let Some(hex) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u16::from_str_radix(hex, 16).ok()
    } else {
        t.parse::<u16>().ok()
    }
}

fn resolve_opcode_expr(expr: &str, constants: &HashMap<String, BTreeMap<String, i64>>) -> Option<u16> {
    if let Some(v) = parse_u16_lit(expr) {
        return Some(v);
    }
    if let Some((cls, field)) = expr.trim().split_once('.') {
        if let Some(cmap) = constants.get(cls) {
            if let Some(&val) = cmap.get(field) {
                return Some((val & 0xFFFF) as u16);
            }
        }
    }
    None
}

/// Inspects `AionConnection.java` to determine which client packet dispatcher is actually active.
pub fn detect_active_client_dispatcher(aion_connection_src: Option<&str>) -> &'static str {
    if let Some(src) = aion_connection_src {
        if src.contains("AionPacketHandlerFactory") {
            return "src/com/aionemu/gameserver/network/factories/AionPacketHandlerFactory.java";
        }
        if src.contains("AionClientPacketFactory") {
            return "src/com/aionemu/gameserver/network/aion/AionClientPacketFactory.java";
        }
    }
    "src/com/aionemu/gameserver/network/factories/AionPacketHandlerFactory.java"
}

/// Parses active `AionPacketHandlerFactory.java` (state-partitioned `(State, wire_opcode: u16)` dispatch
/// with constant resolution, alias classification, and genuine same-state overwrite detection).
pub fn parse_packet_handler_factory(
    source: &str,
    crypt: &CryptConstants,
    class_constants: &HashMap<String, BTreeMap<String, i64>>,
    source_file: &str,
) -> (Vec<RegisteredPacket>, Vec<OpcodeStateCollision>, Vec<(usize, String)>) {
    let mut out: Vec<RegisteredPacket> = Vec::new();
    let mut unresolved_constants: Vec<(usize, String)> = Vec::new();

    for (idx, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        let line_no = idx + 1;
        let (native_name, ghidra_hint) = extract_native_hint(trimmed);

        if trimmed.starts_with("//") {
            if let Some(cap) = HANDLER_FACTORY_COMMENTED_RE.captures(trimmed) {
                let cls = cap[1].to_string();
                if let Some(wire) = resolve_opcode_expr(&cap[2], class_constants) {
                    let dec = crypt.decode_client_wire_u16(wire);
                    out.push(RegisteredPacket {
                        direction: "C->S".to_string(),
                        opcode: dec,
                        wire_opcode: Some(wire),
                        class_name: cls,
                        states: Vec::new(),
                        client_native_name: native_name,
                        ghidra_hint,
                        commented_out: true,
                        source_line: line_no,
                        source_file: source_file.to_string(),
                        kind: RegistrationKind::PrimaryWire,
                        overwritten_by_later: false,
                    });
                }
            }
            continue;
        }

        if let Some(cap) = HANDLER_FACTORY_ADD_RE.captures(trimmed) {
            let cls = cap[1].to_string();
            let raw_expr = cap[2].trim();
            let Some(wire) = resolve_opcode_expr(raw_expr, class_constants) else {
                unresolved_constants.push((line_no, format!("{cls} <- {raw_expr}")));
                continue;
            };
            let states: Vec<String> = cap[3]
                .split(',')
                .map(|s| s.trim().trim_start_matches("State.").to_string())
                .filter(|s| !s.is_empty())
                .collect();
            let comment_lower = trimmed
                .split_once("//")
                .map(|(_, c)| c.to_ascii_lowercase())
                .unwrap_or_default();

            let is_legacy_comment = comment_lower.contains("legacy fallback");
            let is_alias_comment = comment_lower.contains("raw alias") || comment_lower.contains("alias dec") || comment_lower.contains("alias 4.8");
            let dec = if is_alias_comment {
                wire // Raw decoded alias already stores decoded logical opcode
            } else {
                crypt.decode_client_wire_u16(wire)
            };

            let kind = if is_legacy_comment {
                RegistrationKind::LegacyFallback
            } else if is_alias_comment {
                RegistrationKind::RawDecodedAlias
            } else {
                RegistrationKind::PrimaryWire
            };

            out.push(RegisteredPacket {
                direction: "C->S".to_string(),
                opcode: dec,
                wire_opcode: Some(wire),
                class_name: cls,
                states,
                client_native_name: native_name,
                ghidra_hint,
                commented_out: false,
                source_line: line_no,
                source_file: source_file.to_string(),
                kind,
                overwritten_by_later: false,
            });
        }
    }

    // Second pass: structurally classify raw-decoded aliases even without comments (EGM P0-1/P0-2):
    // If class C registers (C, op, S) AND also registers (C, w, S') where decode_u16(w) == op,
    // mark the `op` entry as `RawDecodedAlias` with logical opcode = `op`.
    let primary_decoded_by_class: HashMap<String, Vec<u16>> = {
        let mut m: HashMap<String, Vec<u16>> = HashMap::new();
        for p in &out {
            if !p.commented_out && p.kind == RegistrationKind::PrimaryWire {
                m.entry(p.class_name.clone()).or_default().push(p.opcode);
            }
        }
        m
    };
    for p in &mut out {
        if !p.commented_out && p.kind == RegistrationKind::PrimaryWire {
            if let Some(wire) = p.wire_opcode {
                if let Some(decs) = primary_decoded_by_class.get(&p.class_name) {
                    // Only reclassify if `wire` matches another registration's decoded opcode AND wire != decoded of itself
                    if decs.contains(&wire) && p.opcode != wire {
                        p.kind = RegistrationKind::RawDecodedAlias;
                        p.opcode = wire;
                    }
                }
            }
        }
    }

    // Third pass: evaluate runtime `(State, wire_opcode: u16)` table with last-write-wins semantics
    let mut active_slot: HashMap<(String, u16), usize> = HashMap::new();
    let mut collisions: Vec<OpcodeStateCollision> = Vec::new();
    for i in 0..out.len() {
        if out[i].commented_out {
            continue;
        }
        let Some(wire) = out[i].wire_opcode else {
            continue;
        };
        let states = out[i].states.clone();
        for st in states {
            if let Some(&prev_idx) = active_slot.get(&(st.clone(), wire)) {
                if out[prev_idx].class_name != out[i].class_name {
                    out[prev_idx].overwritten_by_later = true;
                    collisions.push(OpcodeStateCollision {
                        state: st.clone(),
                        wire_opcode: wire,
                        earlier_class: out[prev_idx].class_name.clone(),
                        earlier_line: out[prev_idx].source_line,
                        later_class: out[i].class_name.clone(),
                        later_line: out[i].source_line,
                    });
                }
            }
            active_slot.insert((st, wire), i);
        }
    }

    (out, collisions, unresolved_constants)
}

/// Parses legacy `AionClientPacketFactory.java` (`packets[N] = new PacketInfo<>(...)`).
pub fn parse_client_packet_factory(source: &str) -> Vec<RegisteredPacket> {
    let mut out = Vec::new();
    for (idx, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        let line_no = idx + 1;
        let (native_name, ghidra_hint) = extract_native_hint(trimmed);

        if trimmed.starts_with("//") {
            if let Some(cap) = CM_LEGACY_COMMENTED_RE.captures(trimmed) {
                if let Some(op) = parse_u16_lit(&cap[1]) {
                    out.push(RegisteredPacket {
                        direction: "C->S".to_string(),
                        opcode: op,
                        wire_opcode: None,
                        class_name: format!("UNIMPLEMENTED_{}", &cap[2]),
                        states: Vec::new(),
                        client_native_name: Some(cap[2].to_string()),
                        ghidra_hint,
                        commented_out: true,
                        source_line: line_no,
                        source_file: "src/com/aionemu/gameserver/network/aion/AionClientPacketFactory.java".into(),
                        kind: RegistrationKind::PrimaryLogical,
                        overwritten_by_later: false,
                    });
                }
            }
            continue;
        }

        if let Some(cap) = CM_LEGACY_REG_RE.captures(trimmed) {
            if let Some(op) = parse_u16_lit(&cap[1]) {
                let states = cap[3]
                    .split(',')
                    .map(|s| s.trim().trim_start_matches("State.").to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                out.push(RegisteredPacket {
                    direction: "C->S".to_string(),
                    opcode: op,
                    wire_opcode: None,
                    class_name: cap[2].to_string(),
                    states,
                    client_native_name: native_name,
                    ghidra_hint,
                    commented_out: false,
                    source_line: line_no,
                    source_file: "src/com/aionemu/gameserver/network/aion/AionClientPacketFactory.java".into(),
                    kind: RegistrationKind::PrimaryLogical,
                    overwritten_by_later: false,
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
        let (native_name, ghidra_hint) = extract_native_hint(trimmed);

        if trimmed.starts_with("//") {
            if let Some(cap) = SM_COMMENTED_RE.captures(trimmed) {
                if let Some(op) = parse_u16_lit(&cap[1]) {
                    out.push(RegisteredPacket {
                        direction: "S->C".to_string(),
                        opcode: op,
                        wire_opcode: None,
                        class_name: format!("UNIMPLEMENTED_{}", &cap[2]),
                        states: Vec::new(),
                        client_native_name: Some(cap[2].to_string()),
                        ghidra_hint,
                        commented_out: true,
                        source_line: line_no,
                        source_file: "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java".into(),
                        kind: RegistrationKind::PrimaryLogical,
                        overwritten_by_later: false,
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
                    wire_opcode: None,
                    class_name: cap[2].to_string(),
                    states: Vec::new(),
                    client_native_name: native_name,
                    ghidra_hint,
                    commented_out: false,
                    source_line: line_no,
                    source_file: "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java".into(),
                    kind: RegistrationKind::PrimaryLogical,
                    overwritten_by_later: false,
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
    if let Ok(re) = Regex::new(r"\((?:opcode|id)\s*\^\s*0x([0-9A-Fa-f]+)\)\s*-\s*0x([0-9A-Fa-f]+)") {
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

fn extract_native_hint(line: &str) -> (Option<String>, Option<String>) {
    if let Some(cap) = BRACKET_TAG_RE.captures(line) {
        let native = Some(cap[1].to_string());
        let hint = cap.get(2).map(|m| m.as_str().to_string());
        return (native, hint);
    }
    if let Some((_, comment)) = line.split_once("//") {
        if let Some(cap) = COMMENT_NATIVE_RE.captures(comment) {
            let hint = if comment.contains("Game.dll") {
                Some(comment.trim().chars().take(120).collect())
            } else {
                None
            };
            return (Some(cap[1].to_string()), hint);
        }
    }
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_active_packet_handler_factory_states_wraparound_and_constants() {
        let mut consts = HashMap::new();
        let mut hs = BTreeMap::new();
        hs.insert("REGISTER".into(), 0x194);
        hs.insert("DELETE".into(), 0x195);
        consts.insert("CM_USER_CLASSIC_HAIRSTYLE".into(), hs);

        let crypt = CryptConstants {
            client_opcode_xor: Some(0x36),
            client_opcode_offset: Some(0xC4),
            ..Default::default()
        };

        let src = r#"
addPacket(CM_VERSION_CHECK.class, 0xF2, State.CONNECTED); // 0x0000 VERSION
addPacket(CM_AUTH_SUCCESS.class, 0x00E2, State.AUTHED);
addPacket(CM_LEGION_SEND_EMBLEM_INFO.class, 0x00E2, State.IN_GAME); // C_REQUEST_GUILD_NAME
addPacket(CM_ENTER_WORLD.class, 0xEA, State.AUTHED);
addPacket(CM_ENTER_WORLD.class, 0x18, State.AUTHED); // Raw alias
addPacket(CM_DIALOG_SELECT.class, 0xF4, State.IN_GAME); // 0xFFFE
addPacket(CM_USER_CLASSIC_HAIRSTYLE.class, CM_USER_CLASSIC_HAIRSTYLE.REGISTER, State.IN_GAME);
"#;
        let (pkts, collisions, unresolved) =
            parse_packet_handler_factory(src, &crypt, &consts, "AionPacketHandlerFactory.java");
        assert!(collisions.is_empty(), "Cross-state 0x00E2 sharing must NOT be a collision");
        assert!(unresolved.is_empty());
        assert_eq!(pkts[0].opcode, 0x0000);
        assert_eq!(pkts[0].wire_opcode, Some(0x00F2));
        // Wraparound u16: (0xF4 ^ 0x36) - 0xC4 = 0xC2 - 0xC4 = 0xFFFE
        let dlg = pkts.iter().find(|p| p.class_name == "CM_DIALOG_SELECT").unwrap();
        assert_eq!(dlg.opcode, 0xFFFE);
        // Raw alias classified properly
        let ew_alias = pkts
            .iter()
            .find(|p| p.class_name == "CM_ENTER_WORLD" && p.wire_opcode == Some(0x18))
            .unwrap();
        assert_eq!(ew_alias.kind, RegistrationKind::RawDecodedAlias);
        assert_eq!(ew_alias.opcode, 0x18);
        // Constant resolved
        let hair = pkts
            .iter()
            .find(|p| p.class_name == "CM_USER_CLASSIC_HAIRSTYLE")
            .unwrap();
        assert_eq!(hair.wire_opcode, Some(0x194));
    }
}
