use eg_core::{ConfidenceLevel, EgError, EgResult, EvidenceItem, GameVersionProfile};
use eg_emulator_analyzer::{EmulatorAnalysisReport, RegisteredPacket};
use eg_reverse_engineering::ReverseEngineeringReport;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfficialOpcodeRow {
    pub decimal: u16,
    pub hex: String,
    pub wire: String,
    pub direction: String, // "C->S" or "S->C"
    pub name: String,
    pub class_name: String,
    pub payload_min: Option<usize>,
    pub payload_max: Option<usize>,
    pub occurrences: usize,
    pub status: String,
    pub evidence: String,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PacketComparisonStatus {
    Matched,
    OpcodeMismatch,
    MissingInEmulator,
    UnimplementedCommented,
    EmulatorOnlyOrLegacy,
    EmptyImplementation,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketEvidenceComparison {
    pub direction: String,
    pub class_name: String,
    pub native_name: Option<String>,
    pub client_opcode: Option<u16>,
    pub client_wire_opcode: Option<u16>,
    pub emulator_opcode: Option<u16>,
    pub emulator_states: Vec<String>,
    pub emulator_io_sequence: Vec<String>,
    pub payload_range: Option<(usize, usize)>,
    pub status: PacketComparisonStatus,
    pub confidence: ConfidenceLevel,
    pub evidences: Vec<EvidenceItem>,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolAuditReport {
    pub version_profile_id: String,
    pub crypt_matches_profile: bool,
    pub crypt_notes: Vec<String>,
    pub total_compared: usize,
    pub matched_count: usize,
    pub mismatch_count: usize,
    pub missing_in_emulator_count: usize,
    pub unimplemented_commented_count: usize,
    pub emulator_only_count: usize,
    pub entries: Vec<PacketEvidenceComparison>,
}

pub struct ProtocolEngine;

impl ProtocolEngine {
    /// Correlates Emulator packet registries, `Crypt.java`, Official Opcode CSVs (if available),
    /// and Ghidra / PE Reverse Engineering reports into a single evidence-backed protocol audit.
    pub fn audit(
        version: &GameVersionProfile,
        emu: &EmulatorAnalysisReport,
        official_opcodes_dir: Option<&Path>,
        re_reports: &[ReverseEngineeringReport],
    ) -> ProtocolAuditReport {
        let mut crypt_notes = Vec::new();
        let mut crypt_ok = true;

        if let Some(code) = emu.crypt.static_server_packet_code {
            if code != version.static_server_packet_code {
                crypt_ok = false;
                crypt_notes.push(format!(
                    "staticServerPacketCode divergente: emulador=0x{code:02X}, perfil=0x{:02X}",
                    version.static_server_packet_code
                ));
            }
        }
        if let Some(cxor) = emu.crypt.client_opcode_xor {
            if cxor != version.client_opcode_xor {
                crypt_ok = false;
                crypt_notes.push(format!(
                    "client_opcode_xor divergente: emulador=0x{cxor:02X}, perfil=0x{:02X}",
                    version.client_opcode_xor
                ));
            }
        }
        if let Some(sxor) = emu.crypt.server_opcode_xor {
            if sxor != version.server_opcode_xor {
                crypt_ok = false;
                crypt_notes.push(format!(
                    "server_opcode_xor divergente: emulador=0x{sxor:02X}, perfil=0x{:02X}",
                    version.server_opcode_xor
                ));
            }
        }
        if crypt_notes.is_empty() {
            crypt_notes.push(format!(
                "Constantes de Crypt.java alinhadas ao perfil '{}' (static=0x{:02X}, C_XOR=0x{:02X}, S_XOR=0x{:02X}, OFF=0x{:02X}).",
                version.display_name,
                version.static_server_packet_code,
                version.client_opcode_xor,
                version.server_opcode_xor,
                version.opcode_offset
            ));
        }

        // Load official CSV evidence when directory exists
        let mut official_rows: Vec<OfficialOpcodeRow> = Vec::new();
        if let Some(dir) = official_opcodes_dir {
            for fname in ["opcodes_game_client_5.0.csv", "opcodes_game_server_5.0.csv"] {
                let p = dir.join(fname);
                if p.is_file() {
                    if let Ok(rows) = load_official_opcode_csv(&p) {
                        official_rows.extend(rows);
                    }
                }
            }
        }

        // Index RE opcode candidates by native name
        let mut re_by_name: HashMap<String, (Option<u16>, String)> = HashMap::new();
        for rep in re_reports {
            for cand in &rep.opcode_candidates {
                re_by_name.insert(
                    cand.name.to_ascii_uppercase(),
                    (cand.opcode, cand.evidence.clone()),
                );
            }
        }

        // Index emulator packets by (direction, class_name) and by (direction, opcode)
        let mut emu_by_class: HashMap<(String, String), &RegisteredPacket> = HashMap::new();
        let mut emu_active_seen: BTreeMap<(String, String), bool> = BTreeMap::new();

        for p in emu.cm_packets.iter().chain(emu.sm_packets.iter()) {
            emu_by_class.insert((p.direction.clone(), p.class_name.clone()), p);
        }

        let mut entries = Vec::new();

        // 1. Compare every official client/server packet evidence row against emulator
        for row in &official_rows {
            let dir = if row.direction.contains("C->S") {
                "C->S".to_string()
            } else {
                "S->C".to_string()
            };
            let wire_parsed = parse_hex_u16(&row.wire).unwrap_or_else(|| {
                if dir == "C->S" {
                    version.encode_client_opcode(row.decimal)
                } else {
                    version.encode_server_opcode(row.decimal)
                }
            });
            let formula_verified = if dir == "C->S" {
                version.decode_client_opcode(wire_parsed) == row.decimal
            } else {
                version.decode_server_opcode(wire_parsed) == row.decimal
            };

            let mut evidences = vec![EvidenceItem {
                source: "Tabela Oficial / PCAP".to_string(),
                location: format!("opcode={} (0x{:04X}, wire=0x{:04X})", row.decimal, row.decimal, wire_parsed),
                summary: format!(
                    "{} ({}) — {} ocorrências; fórmula wire verificada={}",
                    row.name, row.status, row.occurrences, formula_verified
                ),
                confidence: if row.occurrences > 0 {
                    ConfidenceLevel::Observed
                } else {
                    ConfidenceLevel::Medium
                },
            }];

            if let Some((re_op, re_ev)) = re_by_name.get(&row.name.to_ascii_uppercase()) {
                evidences.push(EvidenceItem {
                    source: "Reverse Engineering (Game.dll)".to_string(),
                    location: row.name.clone(),
                    summary: format!("{re_ev} (op={re_op:?})"),
                    confidence: ConfidenceLevel::Observed,
                });
            }

            let cls = row.class_name.trim().to_string();
            let emu_hit = if !cls.is_empty() && !cls.eq_ignore_ascii_case("PENDENTE") {
                emu_by_class.get(&(dir.clone(), cls.clone())).copied()
            } else {
                None
            };

            let io_seq = if dir == "C->S" {
                emu.cm_packet_io.get(&cls).cloned().unwrap_or_default()
            } else {
                emu.sm_packet_io.get(&cls).cloned().unwrap_or_default()
            };

            let payload_range = match (row.payload_min, row.payload_max) {
                (Some(a), Some(b)) => Some((a, b)),
                _ => None,
            };

            let (status, emu_op, states, explanation) = match emu_hit {
                Some(ep) => {
                    emu_active_seen.insert((dir.clone(), ep.class_name.clone()), true);
                    if ep.commented_out {
                        (
                            PacketComparisonStatus::UnimplementedCommented,
                            Some(ep.opcode),
                            ep.states.clone(),
                            format!(
                                "Pacote '{}' está comentado no emulador na linha {} (cliente espera opcode 0x{:04X}).",
                                cls, ep.source_line, row.decimal
                            ),
                        )
                    } else if ep.opcode != row.decimal {
                        (
                            PacketComparisonStatus::OpcodeMismatch,
                            Some(ep.opcode),
                            ep.states.clone(),
                            format!(
                                "Divergência de opcode para '{}': evidência cliente/PCAP = {} (0x{:04X}, wire 0x{:04X}) vs emulador = {} (0x{:04X}).",
                                cls, row.decimal, row.decimal, wire_parsed, ep.opcode, ep.opcode
                            ),
                        )
                    } else {
                        (
                            PacketComparisonStatus::Matched,
                            Some(ep.opcode),
                            ep.states.clone(),
                            format!(
                                "Opcode 0x{:04X} ({}) sincronizado entre cliente e emulador ({} operações de serialização).",
                                row.decimal,
                                cls,
                                io_seq.len()
                            ),
                        )
                    }
                }
                None => {
                    let target_name = if cls.is_empty() || cls.eq_ignore_ascii_case("PENDENTE") {
                        format!(
                            "{}_{}",
                            if dir == "C->S" { "CM" } else { "SM" },
                            row.name.trim_start_matches("C_").trim_start_matches("S_")
                        )
                    } else {
                        cls.clone()
                    };
                    (
                        PacketComparisonStatus::MissingInEmulator,
                        None,
                        Vec::new(),
                        format!(
                            "Pacote '{}' (opcode 0x{:04X}, {} ocorrências) ausente no registro do emulador.",
                            target_name, row.decimal, row.occurrences
                        ),
                    )
                }
            };

            let confidence = if row.occurrences > 0 && formula_verified {
                ConfidenceLevel::Observed
            } else if formula_verified {
                ConfidenceLevel::High
            } else {
                ConfidenceLevel::Medium
            };

            entries.push(PacketEvidenceComparison {
                direction: dir,
                class_name: if cls.is_empty() || cls.eq_ignore_ascii_case("PENDENTE") {
                    format!(
                        "{}_{}",
                        if row.direction.contains("C->S") { "CM" } else { "SM" },
                        row.name
                    )
                } else {
                    cls
                },
                native_name: Some(row.name.clone()),
                client_opcode: Some(row.decimal),
                client_wire_opcode: Some(wire_parsed),
                emulator_opcode: emu_op,
                emulator_states: states,
                emulator_io_sequence: io_seq,
                payload_range,
                status,
                confidence,
                evidences,
                explanation,
            });
        }

        // 2. Include emulator packets not covered by official CSVs (or when running without CSVs)
        for p in emu.cm_packets.iter().chain(emu.sm_packets.iter()) {
            if emu_active_seen.contains_key(&(p.direction.clone(), p.class_name.clone())) {
                continue;
            }
            let io_seq = if p.direction == "C->S" {
                emu.cm_packet_io.get(&p.class_name).cloned().unwrap_or_default()
            } else {
                emu.sm_packet_io.get(&p.class_name).cloned().unwrap_or_default()
            };
            let status = if p.commented_out {
                PacketComparisonStatus::UnimplementedCommented
            } else {
                PacketComparisonStatus::EmulatorOnlyOrLegacy
            };
            entries.push(PacketEvidenceComparison {
                direction: p.direction.clone(),
                class_name: p.class_name.clone(),
                native_name: p.client_native_name.clone(),
                client_opcode: None,
                client_wire_opcode: None,
                emulator_opcode: Some(p.opcode),
                emulator_states: p.states.clone(),
                emulator_io_sequence: io_seq,
                payload_range: None,
                status,
                confidence: ConfidenceLevel::Medium,
                evidences: vec![EvidenceItem {
                    source: "Emulador (Registry)".to_string(),
                    location: format!("linha {}", p.source_line),
                    summary: format!("Registrado com opcode 0x{:04X} (commented={})", p.opcode, p.commented_out),
                    confidence: ConfidenceLevel::Observed,
                }],
                explanation: if p.commented_out {
                    format!("Pacote comentado no emulador em opcode 0x{:04X}.", p.opcode)
                } else {
                    format!(
                        "Registrado no emulador (0x{:04X}), sem divergência confirmada contra evidências carregadas.",
                        p.opcode
                    )
                },
            });
        }

        let matched_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::Matched)
            .count();
        let mismatch_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::OpcodeMismatch)
            .count();
        let missing_in_emulator_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::MissingInEmulator)
            .count();
        let unimplemented_commented_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::UnimplementedCommented)
            .count();
        let emulator_only_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::EmulatorOnlyOrLegacy)
            .count();

        ProtocolAuditReport {
            version_profile_id: version.id.clone(),
            crypt_matches_profile: crypt_ok,
            crypt_notes,
            total_compared: entries.len(),
            matched_count,
            mismatch_count,
            missing_in_emulator_count,
            unimplemented_commented_count,
            emulator_only_count,
            entries,
        }
    }
}

pub fn load_official_opcode_csv(path: &Path) -> EgResult<Vec<OfficialOpcodeRow>> {
    let raw = std::fs::read_to_string(path).map_err(|e| EgError::io(path, e))?;
    let mut rows = Vec::new();
    for (idx, line) in raw.lines().enumerate() {
        if idx == 0 || line.trim().is_empty() {
            continue;
        }
        let cols = split_csv_line(line);
        if cols.len() < 11 {
            continue;
        }
        let Ok(decimal) = cols[0].trim().parse::<u16>() else {
            continue;
        };
        rows.push(OfficialOpcodeRow {
            decimal,
            hex: cols[1].trim().to_string(),
            wire: cols[2].trim().to_string(),
            direction: cols[3].trim().to_string(),
            name: cols[4].trim().to_string(),
            class_name: cols[5].trim().to_string(),
            payload_min: cols[6].trim().parse::<usize>().ok(),
            payload_max: cols[7].trim().parse::<usize>().ok(),
            occurrences: cols[8].trim().parse::<usize>().unwrap_or(0),
            status: cols[9].trim().to_string(),
            evidence: cols[10].trim().to_string(),
            notes: cols.get(11).cloned().unwrap_or_default(),
        });
    }
    Ok(rows)
}

fn split_csv_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    for ch in line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            ',' if !in_quotes => {
                out.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    out.push(cur);
    out
}

fn parse_hex_u16(s: &str) -> Option<u16> {
    let t = s.trim();
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u16::from_str_radix(h, 16).ok()
    } else {
        t.parse::<u16>().ok()
    }
}
