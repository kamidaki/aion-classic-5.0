use eg_core::{
    ConfidenceLevel, DiagnosticCertainty, EgError, EgResult, EvidenceItem, GameVersionProfile,
};
use eg_emulator_analyzer::{EmulatorAnalysisReport, PacketCodeProfile, RegisteredPacket, RegistrationKind};
use eg_reverse_engineering::{NativePacketFlow, ReverseEngineeringReport};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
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
    ReassignedOrRenamed,
    UnverifiedHypothesis,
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
    #[serde(default)]
    pub emulator_wire_opcode: Option<u16>,
    #[serde(default)]
    pub emulator_active_class_on_opcode: Option<String>,
    pub emulator_states: Vec<String>,
    pub emulator_io_sequence: Vec<String>,
    pub payload_range: Option<(usize, usize)>,
    pub status: PacketComparisonStatus,
    #[serde(default)]
    pub certainty: DiagnosticCertainty,
    pub confidence: ConfidenceLevel,
    pub evidences: Vec<EvidenceItem>,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PacketFieldObservation {
    pub method: String,
    pub field_hint: String,
    pub fixed_bytes: Option<usize>,
    pub in_loop: bool,
    pub in_branch: bool,
    pub line: usize,
}

/// End-to-end reconstructed bidirectional packet flow linking Client native binary (Ghidra/PCAP/Game.dll)
/// <-> Wire & Logical Opcodes <-> Emulator CM/SM Java AST (`readImpl`/`writeImpl`/`runImpl`) <-> Services/Controllers <-> Response SM packets & Callers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReconstructedPacketFlow {
    pub flow_id: String,
    pub direction: String, // "C->S" or "S->C"
    pub client_native_name: Option<String>,
    pub server_class: String,
    pub server_path: Option<String>,
    pub logical_opcode: Option<u16>,
    pub wire_opcode: Option<u16>,
    pub states: Vec<String>,
    pub client_ghidra_function: Option<String>,
    pub client_ghidra_pseudocode: Option<String>,
    pub client_callers: Vec<String>,
    pub client_callees: Vec<String>,
    pub client_packed_note: Option<String>,
    pub pcap_payload_range: Option<(usize, usize)>,
    pub pcap_occurrences: usize,
    pub fields: Vec<PacketFieldObservation>,
    pub min_fixed_bytes: usize,
    pub max_fixed_bytes: Option<usize>,
    pub delegates_io_helper: bool,
    /// `Some(true)` = consistent with PCAP range; `Some(false)` = confirmed fixed-size mismatch; `None` = insufficient evidence / helper delegated.
    pub payload_compatible: Option<bool>,
    pub payload_note: String,
    pub validations: Vec<String>,
    pub services_called: Vec<String>,
    pub response_sm_packets: Vec<String>,
    pub sm_callers: Vec<String>,
    pub comparison_status: PacketComparisonStatus,
    pub certainty: DiagnosticCertainty,
    pub confidence: ConfidenceLevel,
    pub evidences: Vec<EvidenceItem>,
    pub layman_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProtocolAuditReport {
    pub version_profile_id: String,
    pub crypt_matches_profile: bool,
    pub crypt_notes: Vec<String>,
    #[serde(default)]
    pub active_dispatcher: String,
    pub total_compared: usize,
    pub matched_count: usize,
    pub mismatch_count: usize,
    pub missing_in_emulator_count: usize,
    #[serde(default)]
    pub reassigned_or_renamed_count: usize,
    #[serde(default)]
    pub unverified_hypothesis_count: usize,
    pub unimplemented_commented_count: usize,
    pub emulator_only_count: usize,
    #[serde(default)]
    pub payload_mismatch_count: usize,
    pub entries: Vec<PacketEvidenceComparison>,
    #[serde(default)]
    pub reconstructed_flows: Vec<ReconstructedPacketFlow>,
}

pub struct ProtocolEngine;

impl ProtocolEngine {
    /// Correlates active Emulator packet registries (`AionPacketHandlerFactory` / `ServerPacketsOpcodes`),
    /// `Crypt.java`, Official Opcode CSVs + Game.dll native names, Java AST `PacketCodeProfile`s,
    /// and Ghidra / PE Reverse Engineering reports into a zero-false-positive audit + bidirectional flow graph.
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

        // Load official CSV evidence + Game.dll server opcode names when directory exists
        let mut official_rows: Vec<OfficialOpcodeRow> = Vec::new();
        let mut gamedll_names_by_op: HashMap<u16, String> = HashMap::new();
        let mut gamedll_op_by_norm: HashMap<String, (u16, String)> = HashMap::new();

        if let Some(dir) = official_opcodes_dir {
            for fname in ["opcodes_game_client_5.0.csv", "opcodes_game_server_5.0.csv"] {
                let p = dir.join(fname);
                if p.is_file() {
                    if let Ok(rows) = load_official_opcode_csv(&p) {
                        official_rows.extend(rows);
                    }
                }
            }
            let gamedll_txt = dir.join("opcodes_game_server_5.0_nomes_gamedll.txt");
            if gamedll_txt.is_file() {
                if let Ok(map) = load_gamedll_names_file(&gamedll_txt) {
                    for (op, name) in map {
                        let norm = normalize_native_name(&name);
                        gamedll_op_by_norm.insert(norm, (op, name.clone()));
                        gamedll_names_by_op.insert(op, name);
                    }
                }
            }
        }

        // Index RE opcode candidates, Ghidra packet flows, and packed notes
        let mut re_by_norm: HashMap<String, (Option<u16>, String, String)> = HashMap::new();
        let mut ghidra_flow_by_norm: HashMap<String, &NativePacketFlow> = HashMap::new();
        let mut ghidra_decompiled_by_fn: HashMap<String, (String, Vec<String>, Vec<String>)> =
            HashMap::new();
        let mut packed_client_note: Option<String> = None;

        for rep in re_reports {
            if let Some(ref lim) = rep.packed_limitation {
                if rep.binary_name.eq_ignore_ascii_case("Game.dll") || packed_client_note.is_none() {
                    packed_client_note = Some(lim.clone());
                }
            }
            for df in &rep.decompiled_functions {
                ghidra_decompiled_by_fn.insert(
                    df.name.clone(),
                    (
                        df.c_pseudocode.clone(),
                        df.callers.clone(),
                        df.callees.clone(),
                    ),
                );
            }
            for cand in &rep.opcode_candidates {
                let norm = normalize_native_name(&cand.name);
                re_by_norm.insert(
                    norm,
                    (cand.opcode, cand.evidence.clone(), rep.binary_name.clone()),
                );
            }
            for pf in &rep.packet_flows {
                let norm = normalize_native_name(&pf.packet_symbol);
                ghidra_flow_by_norm.insert(norm, pf);
            }
        }

        // Multi-entry indexing of emulator packets so RawDecodedAlias never overwrites PrimaryWire!
        let mut emu_by_class: HashMap<(String, String), Vec<&RegisteredPacket>> = HashMap::new();
        let mut emu_by_dec_op: HashMap<(String, u16), Vec<&RegisteredPacket>> = HashMap::new();
        let mut emu_by_wire_op: HashMap<(String, u16), Vec<&RegisteredPacket>> = HashMap::new();
        let mut emu_active_seen: HashSet<(String, String)> = HashSet::new();

        for p in emu.cm_packets.iter().chain(emu.sm_packets.iter()) {
            emu_by_class
                .entry((p.direction.clone(), p.class_name.clone()))
                .or_default()
                .push(p);
            if !p.commented_out && !p.overwritten_by_later {
                emu_by_dec_op
                    .entry((p.direction.clone(), p.opcode))
                    .or_default()
                    .push(p);
                if let Some(w) = p.wire_opcode {
                    emu_by_wire_op
                        .entry((p.direction.clone(), w))
                        .or_default()
                        .push(p);
                }
            }
        }

        let mut entries = Vec::new();
        let mut reconstructed_flows = Vec::new();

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

            let norm_name = normalize_native_name(&row.name);
            let canonical_native = if dir == "S->C" {
                gamedll_names_by_op
                    .get(&row.decimal)
                    .cloned()
                    .or_else(|| gamedll_op_by_norm.get(&norm_name).map(|(_, n)| n.clone()))
                    .unwrap_or_else(|| {
                        if row.name.starts_with("S_") {
                            row.name.clone()
                        } else {
                            format!("S_{}", row.name)
                        }
                    })
            } else if row.name.starts_with("C_") {
                row.name.clone()
            } else {
                format!("C_{}", row.name)
            };

            let gamedll_corroborated = dir == "S->C"
                && (gamedll_names_by_op.contains_key(&row.decimal)
                    || gamedll_op_by_norm.contains_key(&norm_name));

            let status_upper = row.status.to_ascii_uppercase();
            let is_hypothesis_row = status_upper.contains("HIPÓTESE")
                || status_upper.contains("HIPOTESE")
                || status_upper.contains("DESCONHECIDO")
                || (status_upper.contains("PENDENTE") && row.occurrences == 0)
                || (row.occurrences == 0
                    && !gamedll_corroborated
                    && !re_by_norm.contains_key(&norm_name)
                    && !status_upper.contains("VERIFICADO")
                    && !status_upper.contains("CONFIRMADO"));

            let mut evidences = vec![EvidenceItem {
                source: "Tabela Oficial / PCAP".to_string(),
                location: format!(
                    "opcode={} (0x{:04X}, wire=0x{:04X})",
                    row.decimal, row.decimal, wire_parsed
                ),
                summary: format!(
                    "{} ({}) — {} ocorrências; fórmula wire verificada={}",
                    canonical_native, row.status, row.occurrences, formula_verified
                ),
                confidence: if row.occurrences > 0 {
                    ConfidenceLevel::Observed
                } else if gamedll_corroborated {
                    ConfidenceLevel::High
                } else {
                    ConfidenceLevel::Medium
                },
            }];

            if gamedll_corroborated {
                if let Some(gd_name) = gamedll_names_by_op.get(&row.decimal) {
                    evidences.push(EvidenceItem {
                        source: "Game.dll (Tabela Oficial de Nomes)".to_string(),
                        location: format!("0x{:04X}", row.decimal),
                        summary: format!("Símbolo nativo confirmado: {gd_name}"),
                        confidence: ConfidenceLevel::Observed,
                    });
                }
            }

            if let Some((re_op, re_ev, bin)) = re_by_norm.get(&norm_name) {
                evidences.push(EvidenceItem {
                    source: format!("Reverse Engineering ({bin})"),
                    location: canonical_native.clone(),
                    summary: format!("{re_ev} (op={re_op:?})"),
                    confidence: ConfidenceLevel::Observed,
                });
            }

            let cls = row.class_name.trim().to_string();
            let target_cls = if cls.is_empty() || cls.eq_ignore_ascii_case("PENDENTE") {
                format!(
                    "{}_{}",
                    if dir == "C->S" { "CM" } else { "SM" },
                    norm_name
                )
            } else {
                cls.clone()
            };

            // Try matching by exact class name, then alternate S_/SM_ or C_/CM_ naming convention
            let mut candidate_regs: Vec<&RegisteredPacket> = Vec::new();
            if !cls.is_empty() && !cls.eq_ignore_ascii_case("PENDENTE") {
                if let Some(v) = emu_by_class.get(&(dir.clone(), cls.clone())) {
                    candidate_regs.extend(v.iter().copied());
                }
                for alt in alternate_class_names(&cls, &dir) {
                    if let Some(v) = emu_by_class.get(&(dir.clone(), alt)) {
                        candidate_regs.extend(v.iter().copied());
                    }
                }
            }

            // Pick best registration: prefer active (non-commented, non-overwritten) matching the expected opcode first,
            // then PrimaryWire/PrimaryLogical over RawDecodedAlias/LegacyFallback.
            let best_reg = pick_best_registration(&candidate_regs, row.decimal, wire_parsed);

            // Also check if ANOTHER active class handles this exact opcode in the emulator!
            let active_on_opcode = emu_by_wire_op
                .get(&(dir.clone(), wire_parsed))
                .and_then(|v| pick_primary(v))
                .or_else(|| {
                    emu_by_dec_op
                        .get(&(dir.clone(), row.decimal))
                        .and_then(|v| pick_primary(v))
                });

            let effective_class = best_reg
                .map(|r| r.class_name.clone())
                .or_else(|| active_on_opcode.map(|r| r.class_name.clone()))
                .unwrap_or_else(|| target_cls.clone());

            let io_seq = if dir == "C->S" {
                emu.cm_packet_io
                    .get(&effective_class)
                    .cloned()
                    .unwrap_or_default()
            } else {
                emu.sm_packet_io
                    .get(&effective_class)
                    .cloned()
                    .unwrap_or_default()
            };

            let payload_range = match (row.payload_min, row.payload_max) {
                (Some(a), Some(b)) => Some((a, b)),
                _ => None,
            };

            let (status, certainty, emu_op, emu_wire, active_other, states, explanation) =
                match best_reg {
                    Some(ep) => {
                        emu_active_seen.insert((dir.clone(), ep.class_name.clone()));
                        let matches_op = ep.opcode == row.decimal
                            || ep.wire_opcode == Some(wire_parsed);
                        if ep.commented_out {
                            if let Some(other) = active_on_opcode {
                                emu_active_seen.insert((dir.clone(), other.class_name.clone()));
                                (
                                    PacketComparisonStatus::ReassignedOrRenamed,
                                    DiagnosticCertainty::Probable,
                                    Some(other.opcode),
                                    other.wire_opcode,
                                    Some(other.class_name.clone()),
                                    other.states.clone(),
                                    format!(
                                        "Classe '{}' está comentada, mas o opcode 0x{:04X} está ativo em '{}' (linha {}). Verifique se houve renomeação intencional.",
                                        cls, row.decimal, other.class_name, other.source_line
                                    ),
                                )
                            } else {
                                let cert = if row.occurrences > 0 && !is_hypothesis_row {
                                    DiagnosticCertainty::ConfirmedIncompatible
                                } else {
                                    DiagnosticCertainty::UnknownInsufficientEvidence
                                };
                                (
                                    PacketComparisonStatus::UnimplementedCommented,
                                    cert,
                                    Some(ep.opcode),
                                    ep.wire_opcode,
                                    None,
                                    ep.states.clone(),
                                    format!(
                                        "Pacote '{}' está comentado no emulador na linha {} (cliente espera opcode 0x{:04X}, {} capturas PCAP).",
                                        ep.class_name, ep.source_line, row.decimal, row.occurrences
                                    ),
                                )
                            }
                        } else if matches_op {
                            (
                                PacketComparisonStatus::Matched,
                                DiagnosticCertainty::ConfirmedIncompatible, // unused for Matched; see below
                                Some(ep.opcode),
                                ep.wire_opcode,
                                None,
                                ep.states.clone(),
                                format!(
                                    "Opcode 0x{:04X} (wire 0x{:04X}, '{}') sincronizado entre cliente e emulador via {} ({} operações de serialização).",
                                    row.decimal,
                                    wire_parsed,
                                    ep.class_name,
                                    ep.source_file,
                                    io_seq.len()
                                ),
                            )
                        } else if let Some(other) = active_on_opcode {
                            emu_active_seen.insert((dir.clone(), other.class_name.clone()));
                            (
                                PacketComparisonStatus::ReassignedOrRenamed,
                                DiagnosticCertainty::Probable,
                                Some(ep.opcode),
                                ep.wire_opcode,
                                Some(other.class_name.clone()),
                                other.states.clone(),
                                format!(
                                    "Classe '{}' está registrada em 0x{:04X}, mas o opcode 0x{:04X} ({}) já está ativo em '{}'. Pode ser renomeação ou reaproveitamento de classe.",
                                    ep.class_name, ep.opcode, row.decimal, canonical_native, other.class_name
                                ),
                            )
                        } else {
                            let cert = if is_hypothesis_row {
                                DiagnosticCertainty::UnknownInsufficientEvidence
                            } else if row.occurrences > 0 && formula_verified {
                                DiagnosticCertainty::ConfirmedIncompatible
                            } else {
                                DiagnosticCertainty::Probable
                            };
                            (
                                PacketComparisonStatus::OpcodeMismatch,
                                cert,
                                Some(ep.opcode),
                                ep.wire_opcode,
                                None,
                                ep.states.clone(),
                                format!(
                                    "Divergência de opcode para '{}': evidência cliente/PCAP = {} (0x{:04X}, wire 0x{:04X}) vs emulador = {} (0x{:04X}, {:?}).",
                                    ep.class_name,
                                    row.decimal,
                                    row.decimal,
                                    wire_parsed,
                                    ep.opcode,
                                    ep.opcode,
                                    ep.wire_opcode
                                ),
                            )
                        }
                    }
                    None => {
                        if let Some(other) = active_on_opcode {
                            emu_active_seen.insert((dir.clone(), other.class_name.clone()));
                            // Active class exists on this exact opcode! NOT missing — likely renamed (e.g. S_SERVER_ENV vs SM_SERVER_ENV).
                            let exact_alt = other.class_name.eq_ignore_ascii_case(&target_cls)
                                || normalize_class_stem(&other.class_name)
                                    == normalize_class_stem(&target_cls);
                            if exact_alt {
                                (
                                    PacketComparisonStatus::Matched,
                                    DiagnosticCertainty::ConfirmedIncompatible,
                                    Some(other.opcode),
                                    other.wire_opcode,
                                    Some(other.class_name.clone()),
                                    other.states.clone(),
                                    format!(
                                        "Opcode 0x{:04X} sincronizado com classe equivalente '{}' (linha {}).",
                                        row.decimal, other.class_name, other.source_line
                                    ),
                                )
                            } else {
                                (
                                    PacketComparisonStatus::ReassignedOrRenamed,
                                    DiagnosticCertainty::Probable,
                                    Some(other.opcode),
                                    other.wire_opcode,
                                    Some(other.class_name.clone()),
                                    other.states.clone(),
                                    format!(
                                        "Opcode 0x{:04X} ({}) está ativo no emulador sob a classe '{}' (linha {}), enquanto a tabela referencia '{}'.",
                                        row.decimal,
                                        canonical_native,
                                        other.class_name,
                                        other.source_line,
                                        target_cls
                                    ),
                                )
                            }
                        } else if is_hypothesis_row {
                            (
                                PacketComparisonStatus::UnverifiedHypothesis,
                                DiagnosticCertainty::UnknownInsufficientEvidence,
                                None,
                                None,
                                None,
                                Vec::new(),
                                format!(
                                    "Entrada '{}' (opcode 0x{:04X}) marcada como '{}' com {} capturas PCAP. Sem evidência observada de que o cliente 5.0 exija esta classe.",
                                    target_cls, row.decimal, row.status, row.occurrences
                                ),
                            )
                        } else {
                            let cert = if row.occurrences > 0 && formula_verified {
                                DiagnosticCertainty::ConfirmedIncompatible
                            } else {
                                DiagnosticCertainty::Probable
                            };
                            (
                                PacketComparisonStatus::MissingInEmulator,
                                cert,
                                None,
                                None,
                                None,
                                Vec::new(),
                                format!(
                                    "Pacote '{}' ({}, opcode 0x{:04X}, wire 0x{:04X}, {} ocorrências) ausente no dispatcher ativo '{}'.",
                                    target_cls,
                                    canonical_native,
                                    row.decimal,
                                    wire_parsed,
                                    row.occurrences,
                                    emu.active_client_dispatcher
                                ),
                            )
                        }
                    }
                };

            let final_certainty = if status == PacketComparisonStatus::Matched {
                DiagnosticCertainty::UnknownInsufficientEvidence // Neutral for Matched (never a discrepancy)
            } else {
                certainty
            };

            let confidence = if row.occurrences > 0 && formula_verified {
                ConfidenceLevel::Observed
            } else if gamedll_corroborated && formula_verified {
                ConfidenceLevel::High
            } else if is_hypothesis_row {
                ConfidenceLevel::Low
            } else {
                ConfidenceLevel::Medium
            };

            // Reconstruct end-to-end flow for this packet
            let profile = emu.packet_profiles.get(&effective_class);
            let ghidra_flow = ghidra_flow_by_norm.get(&norm_name).copied();
            let flow = build_reconstructed_flow(
                &dir,
                Some(canonical_native.clone()),
                &effective_class,
                Some(row.decimal),
                Some(wire_parsed),
                &states,
                payload_range,
                row.occurrences,
                profile,
                ghidra_flow,
                &ghidra_decompiled_by_fn,
                packed_client_note.as_deref(),
                &status,
                final_certainty,
                &confidence,
                &evidences,
            );
            reconstructed_flows.push(flow);

            entries.push(PacketEvidenceComparison {
                direction: dir,
                class_name: effective_class,
                native_name: Some(canonical_native),
                client_opcode: Some(row.decimal),
                client_wire_opcode: Some(wire_parsed),
                emulator_opcode: emu_op,
                emulator_wire_opcode: emu_wire,
                emulator_active_class_on_opcode: active_other,
                emulator_states: states,
                emulator_io_sequence: io_seq,
                payload_range,
                status,
                certainty: final_certainty,
                confidence,
                evidences,
                explanation,
            });
        }

        // 2. Include emulator packets not covered by official CSVs (de-duplicated per (dir, class))
        let mut seen_extra: HashSet<(String, String)> = HashSet::new();
        for p in emu.cm_packets.iter().chain(emu.sm_packets.iter()) {
            if p.kind == RegistrationKind::RawDecodedAlias || p.overwritten_by_later {
                continue;
            }
            let key = (p.direction.clone(), p.class_name.clone());
            if emu_active_seen.contains(&key) || !seen_extra.insert(key) {
                continue;
            }
            let io_seq = if p.direction == "C->S" {
                emu.cm_packet_io
                    .get(&p.class_name)
                    .cloned()
                    .unwrap_or_default()
            } else {
                emu.sm_packet_io
                    .get(&p.class_name)
                    .cloned()
                    .unwrap_or_default()
            };
            let status = if p.commented_out {
                PacketComparisonStatus::UnimplementedCommented
            } else {
                PacketComparisonStatus::EmulatorOnlyOrLegacy
            };
            let certainty = if p.commented_out {
                DiagnosticCertainty::UnknownInsufficientEvidence
            } else {
                DiagnosticCertainty::NotFoundInSource
            };
            let evidences = vec![EvidenceItem {
                source: format!("Emulador ({})", p.source_file),
                location: format!("linha {}", p.source_line),
                summary: format!(
                    "Registrado com opcode 0x{:04X} (wire={:?}, commented={})",
                    p.opcode, p.wire_opcode, p.commented_out
                ),
                confidence: ConfidenceLevel::Observed,
            }];

            let profile = emu.packet_profiles.get(&p.class_name);
            let norm_native = p
                .client_native_name
                .as_deref()
                .map(normalize_native_name);
            let ghidra_flow = norm_native
                .as_deref()
                .and_then(|n| ghidra_flow_by_norm.get(n).copied());

            let flow = build_reconstructed_flow(
                &p.direction,
                p.client_native_name.clone(),
                &p.class_name,
                Some(p.opcode),
                p.wire_opcode,
                &p.states,
                None,
                0,
                profile,
                ghidra_flow,
                &ghidra_decompiled_by_fn,
                packed_client_note.as_deref(),
                &status,
                certainty,
                &ConfidenceLevel::Medium,
                &evidences,
            );
            reconstructed_flows.push(flow);

            entries.push(PacketEvidenceComparison {
                direction: p.direction.clone(),
                class_name: p.class_name.clone(),
                native_name: p.client_native_name.clone(),
                client_opcode: None,
                client_wire_opcode: None,
                emulator_opcode: Some(p.opcode),
                emulator_wire_opcode: p.wire_opcode,
                emulator_active_class_on_opcode: None,
                emulator_states: p.states.clone(),
                emulator_io_sequence: io_seq,
                payload_range: None,
                status,
                certainty,
                confidence: ConfidenceLevel::Medium,
                evidences,
                explanation: if p.commented_out {
                    format!(
                        "Pacote comentado no emulador em opcode 0x{:04X} (sem captura PCAP confirmando necessidade).",
                        p.opcode
                    )
                } else {
                    format!(
                        "Registrado no emulador (0x{:04X}), sem evidência contrária nas tabelas carregadas.",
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
        let reassigned_or_renamed_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::ReassignedOrRenamed)
            .count();
        let unverified_hypothesis_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::UnverifiedHypothesis)
            .count();
        let unimplemented_commented_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::UnimplementedCommented)
            .count();
        let emulator_only_count = entries
            .iter()
            .filter(|e| e.status == PacketComparisonStatus::EmulatorOnlyOrLegacy)
            .count();
        let payload_mismatch_count = reconstructed_flows
            .iter()
            .filter(|f| f.payload_compatible == Some(false))
            .count();

        ProtocolAuditReport {
            version_profile_id: version.id.clone(),
            crypt_matches_profile: crypt_ok,
            crypt_notes,
            active_dispatcher: emu.active_client_dispatcher.clone(),
            total_compared: entries.len(),
            matched_count,
            mismatch_count,
            missing_in_emulator_count,
            reassigned_or_renamed_count,
            unverified_hypothesis_count,
            unimplemented_commented_count,
            emulator_only_count,
            payload_mismatch_count,
            entries,
            reconstructed_flows,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn build_reconstructed_flow(
    dir: &str,
    native_name: Option<String>,
    server_class: &str,
    logical_opcode: Option<u16>,
    wire_opcode: Option<u16>,
    states: &[String],
    pcap_payload_range: Option<(usize, usize)>,
    pcap_occurrences: usize,
    profile: Option<&PacketCodeProfile>,
    ghidra_flow: Option<&NativePacketFlow>,
    ghidra_decompiled_by_fn: &HashMap<String, (String, Vec<String>, Vec<String>)>,
    packed_client_note: Option<&str>,
    status: &PacketComparisonStatus,
    certainty: DiagnosticCertainty,
    confidence: &ConfidenceLevel,
    evidences: &[EvidenceItem],
) -> ReconstructedPacketFlow {
    let fields: Vec<PacketFieldObservation> = profile
        .map(|p| {
            p.io_calls
                .iter()
                .map(|io| PacketFieldObservation {
                    method: io.method.clone(),
                    field_hint: io.field_hint.clone(),
                    fixed_bytes: io_method_fixed_bytes(&io.method, io.fixed_arg),
                    in_loop: io.inside_loop,
                    in_branch: io.conditional,
                    line: io.line,
                })
                .collect()
        })
        .unwrap_or_default();

    let min_fixed_bytes = profile.map(|p| p.min_fixed_bytes).unwrap_or(0);
    let max_fixed_bytes = profile.and_then(|p| p.max_fixed_bytes);
    let delegates_io_helper = profile.map(|p| p.delegates_io_helper).unwrap_or(false);

    // Payload compatibility check (strict: never flag false positives when helper delegates or no PCAP bounds!)
    let (payload_compatible, payload_note) = match (profile, pcap_payload_range) {
        (Some(prof), Some((pmin, pmax))) => {
            if prof.delegates_io_helper {
                (
                    None,
                    format!(
                        "Pacote delega leitura/escrita a método auxiliar (PCAP={}..{} bytes); verificação automática inconclusiva sem inlining.",
                        pmin, pmax
                    ),
                )
            } else if prof.min_fixed_bytes > pmax {
                (
                    Some(false),
                    format!(
                        "INCOMPATÍVEL: Emulador lê/escreve no mínimo {} bytes fixos obrigatórios, mas PCAP observou no máximo {} bytes ({}..{}B).",
                        prof.min_fixed_bytes, pmax, pmin, pmax
                    ),
                )
            } else if let Some(max_f) = prof.max_fixed_bytes {
                if max_f < pmin && !prof.io_calls.is_empty() {
                    (
                        Some(false),
                        format!(
                            "INCOMPATÍVEL: Emulador processa no máximo {} bytes fixos (sem loops/strings), mas PCAP observou no mínimo {} bytes ({}..{}B).",
                            max_f, pmin, pmin, pmax
                        ),
                    )
                } else {
                    (
                        Some(true),
                        format!(
                            "Compatível: emulador ({}..{}B fixos) dentro da faixa observada no PCAP ({}..{}B).",
                            prof.min_fixed_bytes, max_f, pmin, pmax
                        ),
                    )
                }
            } else {
                (
                    Some(true),
                    format!(
                        "Compatível (payload variável): mínimo fixo do emulador ({}B) <= máximo PCAP ({}B).",
                        prof.min_fixed_bytes, pmax
                    ),
                )
            }
        }
        (Some(prof), None) => (
            None,
            format!(
                "Sem faixa de payload PCAP carregada (emulador possui {} chamadas IO, mínimo fixo {}B).",
                prof.io_calls.len(),
                prof.min_fixed_bytes
            ),
        ),
        (None, Some((pmin, pmax))) => (
            None,
            format!(
                "Classe Java não encontrada no AST para comparar com faixa PCAP ({}..{}B).",
                pmin, pmax
            ),
        ),
        (None, None) => (None, "Sem evidência de payload disponível.".to_string()),
    };

    let (client_fn, client_pseudo, client_callers, client_callees) = if let Some(gf) = ghidra_flow {
        let mut pseudo = if gf.c_pseudocode.is_empty() {
            None
        } else {
            Some(gf.c_pseudocode.clone())
        };
        let mut callers = gf.callers.clone();
        let mut callees = gf.callees.clone();
        if let Some((p, cr, ce)) = ghidra_decompiled_by_fn.get(&gf.handler_function) {
            if pseudo.is_none() && !p.is_empty() {
                pseudo = Some(p.clone());
            }
            if callers.is_empty() {
                callers = cr.clone();
            }
            if callees.is_empty() {
                callees = ce.clone();
            }
        }
        (
            Some(format!("{} @ {}", gf.handler_function, gf.handler_address)),
            pseudo,
            callers,
            callees,
        )
    } else {
        (None, None, Vec::new(), Vec::new())
    };

    let client_packed_note = if client_fn.is_none() {
        packed_client_note.map(|s| s.to_string())
    } else {
        None
    };

    let services_called = profile
        .map(|p| p.services_called.clone())
        .unwrap_or_default();
    let response_sm_packets = profile.map(|p| p.sent_packets.clone()).unwrap_or_default();
    let sm_callers = profile.map(|p| p.callers.clone()).unwrap_or_default();
    let validations = profile.map(|p| p.validations.clone()).unwrap_or_default();

    let op_str = logical_opcode
        .map(|o| format!("0x{o:04X}"))
        .unwrap_or_else(|| "?".to_string());
    let native_label = native_name.as_deref().unwrap_or(server_class);

    let layman_summary = if dir == "C->S" {
        let svc = if services_called.is_empty() {
            "processamento local no pacote".to_string()
        } else {
            services_called
                .iter()
                .take(2)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        };
        let resp = if response_sm_packets.is_empty() {
            "sem resposta SM direta em runImpl".to_string()
        } else {
            format!(
                "responde ao cliente com {}",
                response_sm_packets
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        format!(
            "Quando o cliente envia {native_label} ({op_str}), o emulador decodifica em {server_class} ({} campos), aciona {svc} e {resp}.",
            fields.len()
        )
    } else {
        let callers_txt = if sm_callers.is_empty() {
            "chamadores ainda não mapeados".to_string()
        } else {
            format!(
                "enviado por {}",
                sm_callers
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        };
        format!(
            "O servidor monta {server_class} ({native_label}, {op_str}, {} campos de saída) — {callers_txt}.",
            fields.len()
        )
    };

    ReconstructedPacketFlow {
        flow_id: format!(
            "{}:{}:{}",
            dir,
            server_class,
            logical_opcode.map(|v| v.to_string()).unwrap_or_default()
        ),
        direction: dir.to_string(),
        client_native_name: native_name,
        server_class: server_class.to_string(),
        server_path: profile.map(|p| p.relative_path.clone()),
        logical_opcode,
        wire_opcode,
        states: states.to_vec(),
        client_ghidra_function: client_fn,
        client_ghidra_pseudocode: client_pseudo,
        client_callers,
        client_callees,
        client_packed_note,
        pcap_payload_range,
        pcap_occurrences,
        fields,
        min_fixed_bytes,
        max_fixed_bytes,
        delegates_io_helper,
        payload_compatible,
        payload_note,
        validations,
        services_called,
        response_sm_packets,
        sm_callers,
        comparison_status: status.clone(),
        certainty,
        confidence: confidence.clone(),
        evidences: evidences.to_vec(),
        layman_summary,
    }
}

fn pick_best_registration<'a>(
    regs: &[&'a RegisteredPacket],
    expected_dec: u16,
    expected_wire: u16,
) -> Option<&'a RegisteredPacket> {
    if regs.is_empty() {
        return None;
    }
    // 1. Active, non-overwritten, matching opcode (prefer PrimaryWire/PrimaryLogical)
    if let Some(hit) = regs
        .iter()
        .filter(|r| {
            !r.commented_out
                && !r.overwritten_by_later
                && (r.opcode == expected_dec || r.wire_opcode == Some(expected_wire))
        })
        .min_by_key(|r| kind_priority(r.kind))
    {
        return Some(*hit);
    }
    // 2. Active, non-overwritten primary registration
    if let Some(hit) = regs
        .iter()
        .filter(|r| !r.commented_out && !r.overwritten_by_later)
        .min_by_key(|r| kind_priority(r.kind))
    {
        return Some(*hit);
    }
    // 3. Fallback to any registration (e.g. commented out)
    regs.iter().min_by_key(|r| kind_priority(r.kind)).copied()
}

fn pick_primary<'a>(regs: &[&'a RegisteredPacket]) -> Option<&'a RegisteredPacket> {
    regs.iter()
        .filter(|r| !r.commented_out && !r.overwritten_by_later)
        .min_by_key(|r| kind_priority(r.kind))
        .copied()
}

fn io_method_fixed_bytes(method: &str, fixed_arg: Option<usize>) -> Option<usize> {
    match method {
        "readC" | "readUC" | "writeC" => Some(1),
        "readH" | "readUH" | "writeH" => Some(2),
        "readD" | "readF" | "writeD" | "writeF" => Some(4),
        "readQ" | "readDF" | "writeQ" | "writeDF" => Some(8),
        "readB" | "writeB" => fixed_arg,
        "readS" | "writeS" => fixed_arg.map(|n| n.saturating_mul(2)),
        _ => None,
    }
}

fn kind_priority(k: RegistrationKind) -> u8 {
    match k {
        RegistrationKind::PrimaryWire | RegistrationKind::PrimaryLogical => 0,
        RegistrationKind::LegacyFallback => 1,
        RegistrationKind::RawDecodedAlias => 2,
    }
}

fn alternate_class_names(cls: &str, dir: &str) -> Vec<String> {
    let mut alts = Vec::new();
    if dir == "S->C" {
        if let Some(stem) = cls.strip_prefix("SM_") {
            alts.push(format!("S_{stem}"));
        } else if let Some(stem) = cls.strip_prefix("S_") {
            alts.push(format!("SM_{stem}"));
        }
    } else if let Some(stem) = cls.strip_prefix("CM_") {
        alts.push(format!("C_{stem}"));
    } else if let Some(stem) = cls.strip_prefix("C_") {
        alts.push(format!("CM_{stem}"));
    }
    alts
}

fn normalize_native_name(name: &str) -> String {
    let up = name.trim().to_ascii_uppercase();
    up.strip_prefix("C_")
        .or_else(|| up.strip_prefix("S_"))
        .unwrap_or(&up)
        .to_string()
}

fn normalize_class_stem(cls: &str) -> String {
    let up = cls.trim().to_ascii_uppercase();
    up.strip_prefix("CM_")
        .or_else(|| up.strip_prefix("SM_"))
        .or_else(|| up.strip_prefix("C_"))
        .or_else(|| up.strip_prefix("S_"))
        .unwrap_or(&up)
        .to_string()
}

/// Parses `opcodes_game_server_5.0_nomes_gamedll.txt` lines like `0x0000 S_VERSION_CHECK`.
pub fn load_gamedll_names_file(path: &Path) -> EgResult<BTreeMap<u16, String>> {
    let raw = std::fs::read_to_string(path).map_err(|e| EgError::io(path, e))?;
    let mut map = BTreeMap::new();
    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') || t.starts_with("//") {
            continue;
        }
        let mut parts = t.split_whitespace();
        let Some(op_str) = parts.next() else { continue };
        let Some(name) = parts.next() else { continue };
        if let Some(op) = parse_hex_u16(op_str) {
            if name.starts_with("S_") || name.starts_with("C_") {
                map.insert(op, name.to_string());
            }
        }
    }
    Ok(map)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_prefixes_and_alternates() {
        assert_eq!(normalize_native_name("S_VERSION_CHECK"), "VERSION_CHECK");
        assert_eq!(normalize_native_name("C_MOVE"), "MOVE");
        assert_eq!(normalize_native_name("VERSION_CHECK"), "VERSION_CHECK");
        assert_eq!(alternate_class_names("SM_SERVER_ENV", "S->C"), vec!["S_SERVER_ENV"]);
        assert_eq!(alternate_class_names("S_SERVER_ENV", "S->C"), vec!["SM_SERVER_ENV"]);
    }

    #[test]
    fn parses_gamedll_names_file() {
        let tmp = tempfile::tempdir().unwrap();
        let p = tmp.path().join("names.txt");
        std::fs::write(&p, "0x0000 S_VERSION_CHECK\n0x0001 S_STATUS\n# comment\n").unwrap();
        let map = load_gamedll_names_file(&p).unwrap();
        assert_eq!(map.get(&0x0000).map(|s| s.as_str()), Some("S_VERSION_CHECK"));
        assert_eq!(map.get(&0x0001).map(|s| s.as_str()), Some("S_STATUS"));
    }
}
