use chrono::{DateTime, Utc};
use eg_client_parser::ClientAnalysisReport;
use eg_core::{ConfidenceLevel, DiffDecision, EvidenceItem, Severity, sha256_bytes};
use eg_database::DiffDecisionRecord;
use eg_emulator_analyzer::{CodeIssueKind, EmulatorAnalysisReport};
use eg_protocol_engine::{PacketComparisonStatus, ProtocolAuditReport};
use eg_static_data_engine::StaticDataAuditReport;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// All 10 required semantic comparison levels (Section 6).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum DiffLevel {
    Directory,
    File,
    Structure,
    Field,
    Identifier,
    Opcode,
    Class,
    Method,
    Dependency,
    Behavior,
}

impl DiffLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Directory => "DIRECTORY",
            Self::File => "FILE",
            Self::Structure => "STRUCTURE",
            Self::Field => "FIELD",
            Self::Identifier => "IDENTIFIER",
            Self::Opcode => "OPCODE",
            Self::Class => "CLASS",
            Self::Method => "METHOD",
            Self::Dependency => "DEPENDENCY",
            Self::Behavior => "BEHAVIOR",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffFixHint {
    pub target_relative_path: String,
    pub fix_kind: String, // "OPCODE_UPDATE" | "CREATE_PACKET" | "ADD_STATIC_DATA" | "REGISTER_PACKET" | "MANUAL_REVIEW"
    pub search_anchor: Option<String>,
    pub replacement_snippet: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffItem {
    pub id: String,
    pub level: DiffLevel,
    pub incompatibility_type: String,
    pub severity: Severity,
    pub confidence: ConfidenceLevel,
    pub source_file: String,
    pub target_file: String,
    pub exact_location: String,
    pub client_value: String,
    pub emulator_value: String,
    pub evidences: Vec<EvidenceItem>,
    pub technical_explanation: String,
    pub recommended_fix: String,
    pub possible_intentional_custom: bool,
    pub decision: DiffDecision,
    pub operator_note: String,
    pub fix_hint: Option<DiffFixHint>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffReport {
    pub generated_at: DateTime<Utc>,
    pub total_items: usize,
    pub by_severity: BTreeMap<String, usize>,
    pub by_level: BTreeMap<String, usize>,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub informational_count: usize,
    pub intentional_custom_candidates: usize,
    pub fixable_count: usize,
    pub items: Vec<DiffItem>,
}

pub struct DiffEngine;

impl DiffEngine {
    /// Builds a comprehensive multi-level comparison report across all 10 semantic layers,
    /// preserving intentional emulator customizations and re-attaching persisted user decisions.
    pub fn compare(
        client: Option<&ClientAnalysisReport>,
        emulator: Option<&EmulatorAnalysisReport>,
        protocol: Option<&ProtocolAuditReport>,
        static_data: Option<&StaticDataAuditReport>,
        persisted_decisions: &[DiffDecisionRecord],
    ) -> DiffReport {
        let mut decision_map: HashMap<&str, &DiffDecisionRecord> = HashMap::new();
        for d in persisted_decisions {
            decision_map.insert(d.diff_id.as_str(), d);
        }

        let mut items: Vec<DiffItem> = Vec::new();

        // 1. Directory & File level checks (client DATA/ vs emulator static_data/ & regional variants)
        if let (Some(c), Some(e)) = (client, emulator) {
            if c.region_tag == "europe"
                && !e
                    .static_data
                    .imports
                    .iter()
                    .any(|imp| imp.has_europe_variant)
            {
                push_item(
                    &mut items,
                    &decision_map,
                    DiffLevel::Directory,
                    "REGIONAL_OVERRIDE_MISMATCH",
                    Severity::Medium,
                    ConfidenceLevel::High,
                    "cc.ini / data/europe/",
                    "data/static_data/static_data.xml",
                    "country_code=2",
                    "Cliente configurado para região europe (cc=2)",
                    "Nenhuma variante *_europe.xml ativa detectada em static_data",
                    vec![EvidenceItem {
                        source: "Client cc.ini".into(),
                        location: "cc.ini".into(),
                        summary: format!("country_code={:?}, region={}", c.country_code, c.region_tag),
                        confidence: ConfidenceLevel::Observed,
                    }],
                    "O cliente Europe carrega overrides de data/europe/ sobre data/; o servidor precisa corresponder via *_europe.xml ou catálogo unificado.",
                    "Validar goodslists_europe.xml e catálogo EU em static_data/items/item_templates.xml.",
                    true,
                    None,
                );
            }

            // Missing static_data.xml imports (File level)
            for missing in &e.static_data.missing_imports {
                push_item(
                    &mut items,
                    &decision_map,
                    DiffLevel::File,
                    "MISSING_STATIC_DATA_FILE",
                    Severity::High,
                    ConfidenceLevel::Observed,
                    "data/static_data/static_data.xml",
                    &format!("data/static_data/{missing}"),
                    "static_data.xml <import>",
                    "Referenciado na árvore static_data",
                    "Arquivo ausente no disco",
                    vec![EvidenceItem {
                        source: "Emulator static_data.xml".into(),
                        location: missing.clone(),
                        summary: "Declaração <import> sem arquivo alvo em disco".into(),
                        confidence: ConfidenceLevel::Observed,
                    }],
                    format!("O arquivo '{missing}' é importado em static_data.xml mas não foi encontrado."),
                    format!("Criar '{missing}' a partir do catálogo correspondente do cliente ou remover import obsoleto."),
                    false,
                    Some(DiffFixHint {
                        target_relative_path: format!("data/static_data/{missing}"),
                        fix_kind: "ADD_STATIC_DATA".into(),
                        search_anchor: None,
                        replacement_snippet: Some(
                            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- Gerado pelo Aion Emulator Generator -->\n<root/>\n"
                                .into(),
                        ),
                    }),
                );
            }
        }

        // 2. Protocol level checks (Opcode, Structure, Field, Behavior)
        if let Some(proto) = protocol {
            if !proto.crypt_matches_profile {
                push_item(
                    &mut items,
                    &decision_map,
                    DiffLevel::Behavior,
                    "CRYPT_PROTOCOL_MISMATCH",
                    Severity::Critical,
                    ConfidenceLevel::Observed,
                    "GameVersionProfile",
                    "src/com/aionemu/gameserver/network/Crypt.java",
                    "Crypt.java",
                    "Constantes do perfil de versão ativo",
                    &proto.crypt_notes.join(" | "),
                    vec![EvidenceItem {
                        source: "ProtocolEngine".into(),
                        location: "Crypt.java".into(),
                        summary: proto.crypt_notes.join("; "),
                        confidence: ConfidenceLevel::Observed,
                    }],
                    "Divergência nas constantes de ofuscação de opcodes ou staticServerPacketCode impede comunicação cliente ↔ servidor.",
                    "Alinhar Crypt.java às constantes comprovadas da versão do cliente.",
                    false,
                    None,
                );
            }

            for pkt in &proto.entries {
                match pkt.status {
                    PacketComparisonStatus::OpcodeMismatch => {
                        let client_op = pkt.client_opcode.unwrap_or(0);
                        let emu_op = pkt.emulator_opcode.unwrap_or(0);
                        let target_reg = if pkt.direction == "C->S" {
                            "src/com/aionemu/gameserver/network/aion/AionClientPacketFactory.java"
                        } else {
                            "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java"
                        };
                        let (anchor, repl) = if pkt.direction == "C->S" {
                            let states = if pkt.emulator_states.is_empty() {
                                "State.IN_GAME".to_string()
                            } else {
                                pkt.emulator_states
                                    .iter()
                                    .map(|s| format!("State.{s}"))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            };
                            (
                                Some(format!("packets[{emu_op}] = new PacketInfo<>({}.class", pkt.class_name)),
                                Some(format!("packets[{client_op}] = new PacketInfo<>({}.class, {states});", pkt.class_name)),
                            )
                        } else {
                            (
                                Some(format!("addPacketOpcode({emu_op}, {}.class);", pkt.class_name)),
                                Some(format!("addPacketOpcode({client_op}, {}.class);", pkt.class_name)),
                            )
                        };

                        push_item(
                            &mut items,
                            &decision_map,
                            DiffLevel::Opcode,
                            if pkt.direction == "C->S" {
                                "CM_OPCODE_MISMATCH"
                            } else {
                                "SM_OPCODE_MISMATCH"
                            },
                            Severity::Critical,
                            pkt.confidence.clone(),
                            pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                            target_reg,
                            &format!("{} (0x{:04X} vs 0x{:04X})", pkt.class_name, client_op, emu_op),
                            &format!(
                                "{} (0x{:04X}, wire 0x{:04X})",
                                client_op,
                                client_op,
                                pkt.client_wire_opcode.unwrap_or(0)
                            ),
                            &format!("{} (0x{:04X})", emu_op, emu_op),
                            pkt.evidences.clone(),
                            &pkt.explanation,
                            &format!(
                                "Atualizar registro de '{}' para opcode {} (0x{:04X}) e revisar serialização ({} chamadas IO).",
                                pkt.class_name,
                                client_op,
                                client_op,
                                pkt.emulator_io_sequence.len()
                            ),
                            false,
                            Some(DiffFixHint {
                                target_relative_path: target_reg.to_string(),
                                fix_kind: "OPCODE_UPDATE".into(),
                                search_anchor: anchor,
                                replacement_snippet: repl,
                            }),
                        );
                    }
                    PacketComparisonStatus::MissingInEmulator => {
                        let client_op = pkt.client_opcode.unwrap_or(0);
                        let target_file = if pkt.direction == "C->S" {
                            format!(
                                "src/com/aionemu/gameserver/network/aion/clientpackets/{}.java",
                                pkt.class_name
                            )
                        } else {
                            format!(
                                "src/com/aionemu/gameserver/network/aion/serverpackets/{}.java",
                                pkt.class_name
                            )
                        };
                        push_item(
                            &mut items,
                            &decision_map,
                            DiffLevel::Opcode,
                            if pkt.direction == "C->S" {
                                "CM_PACKET_MISSING"
                            } else {
                                "SM_PACKET_MISSING"
                            },
                            Severity::High,
                            pkt.confidence.clone(),
                            pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                            &target_file,
                            &format!("opcode 0x{:04X}", client_op),
                            &format!(
                                "0x{:04X} (payload {:?})",
                                client_op, pkt.payload_range
                            ),
                            "Ausente no emulador",
                            pkt.evidences.clone(),
                            &pkt.explanation,
                            &format!(
                                "Gerar pacote '{}' pelo Protocol Engine validando campos/payload antes de registrar.",
                                pkt.class_name
                            ),
                            false,
                            Some(DiffFixHint {
                                target_relative_path: target_file.clone(),
                                fix_kind: "CREATE_PACKET".into(),
                                search_anchor: None,
                                replacement_snippet: None,
                            }),
                        );
                    }
                    PacketComparisonStatus::UnimplementedCommented => {
                        let op = pkt.client_opcode.or(pkt.emulator_opcode).unwrap_or(0);
                        push_item(
                            &mut items,
                            &decision_map,
                            DiffLevel::Behavior,
                            "PACKET_COMMENTED_UNIMPLEMENTED",
                            Severity::Low,
                            ConfidenceLevel::Medium,
                            pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                            if pkt.direction == "C->S" {
                                "src/com/aionemu/gameserver/network/aion/AionClientPacketFactory.java"
                            } else {
                                "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java"
                            },
                            &format!("opcode 0x{:04X}", op),
                            pkt.native_name.as_deref().unwrap_or("presente"),
                            "Comentado / desativado",
                            pkt.evidences.clone(),
                            &pkt.explanation,
                            "Verificar se o pacote foi removido intencionalmente no Classic 5.0 (ex.: Housing) ou precisa de implementação.",
                            true,
                            None,
                        );
                    }
                    _ => {}
                }
            }
        }

        // 3. Static Data level checks (Structure, Identifier, Field)
        if let Some(sd) = static_data {
            for dom in &sd.domains {
                if !dom.server_target_found && dom.client_source_found.is_some() {
                    push_item(
                        &mut items,
                        &decision_map,
                        DiffLevel::Structure,
                        "STATIC_DATA_DOMAIN_MISSING",
                        Severity::High,
                        ConfidenceLevel::Observed,
                        dom.client_source_found.as_deref().unwrap_or(&dom.domain),
                        &dom.server_target_path,
                        &dom.domain,
                        &format!("{} registros no cliente", dom.client_record_count),
                        "Destino ausente em static_data",
                        vec![EvidenceItem {
                            source: "StaticDataEngine".into(),
                            location: dom.domain.clone(),
                            summary: format!(
                                "Catálogo cliente possui {} IDs sem arquivo correspondente no servidor",
                                dom.client_record_count
                            ),
                            confidence: ConfidenceLevel::Observed,
                        }],
                        format!(
                            "Domínio '{}' existe no cliente ({} IDs) mas não possui destino em static_data ({}).",
                            dom.domain, dom.client_record_count, dom.server_target_path
                        ),
                        format!("Gerar static_data para '{}' usando o Static Data Engine.", dom.domain),
                        false,
                        None,
                    );
                } else if dom.missing_in_server_count > 0 {
                    let sev = if dom.coverage_percent < 80.0 {
                        Severity::High
                    } else if dom.coverage_percent < 98.0 {
                        Severity::Medium
                    } else {
                        Severity::Low
                    };
                    let sample_str = dom
                        .sample_missing_ids
                        .iter()
                        .take(8)
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    push_item(
                        &mut items,
                        &decision_map,
                        DiffLevel::Identifier,
                        "STATIC_DATA_MISSING_IDS",
                        sev,
                        ConfidenceLevel::Observed,
                        dom.client_source_found.as_deref().unwrap_or(&dom.domain),
                        &dom.server_target_path,
                        &format!("domínio={} (cobertura {:.1}%)", dom.domain, dom.coverage_percent),
                        &format!("{} IDs no cliente", dom.client_record_count),
                        &format!(
                            "{} IDs no servidor ({} ausentes; ex.: {})",
                            dom.server_record_count, dom.missing_in_server_count, sample_str
                        ),
                        vec![EvidenceItem {
                            source: "StaticDataEngine".into(),
                            location: dom.server_java_holder.clone(),
                            summary: format!(
                                "Matched={} / Client={} ({:.2}%)",
                                dom.matched_ids, dom.client_record_count, dom.coverage_percent
                            ),
                            confidence: ConfidenceLevel::Observed,
                        }],
                        format!(
                            "Existem {} identificadores em '{}' do cliente ausentes no servidor (holder Java: {}).",
                            dom.missing_in_server_count, dom.domain, dom.server_java_holder
                        ),
                        format!(
                            "Sincronizar IDs ausentes em '{}' preservando campos exclusivos do servidor.",
                            dom.domain
                        ),
                        false,
                        None,
                    );
                }

                // Server-only IDs -> NEVER auto-flag as error! Mark as possible intentional customization!
                if dom.server_only_custom_count > 0 {
                    let sample_str = dom
                        .sample_server_only_ids
                        .iter()
                        .take(6)
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(", ");
                    push_item(
                        &mut items,
                        &decision_map,
                        DiffLevel::Field,
                        "SERVER_ONLY_CUSTOM_IDS",
                        Severity::Informational,
                        ConfidenceLevel::Observed,
                        dom.client_source_found.as_deref().unwrap_or(&dom.domain),
                        &dom.server_target_path,
                        &format!("domínio={}", dom.domain),
                        "Ausente no catálogo base do cliente",
                        &format!(
                            "{} IDs exclusivos no servidor (ex.: {})",
                            dom.server_only_custom_count, sample_str
                        ),
                        vec![EvidenceItem {
                            source: "StaticDataEngine".into(),
                            location: dom.domain.clone(),
                            summary: "IDs presentes apenas no emulador — possível customização intencional".into(),
                            confidence: ConfidenceLevel::Observed,
                        }],
                        "IDs existentes somente no servidor podem representar conteúdo customizado (Lost Academy) ou legado de versões anteriores; não são classificados automaticamente como erro.",
                        "Revisar e marcar como 'Customização Intencional' ou 'Ignorar' conforme política do servidor.",
                        true,
                        None,
                    );
                }
            }
        }

        // 4. Emulator AST semantic issues (Class, Method, Dependency)
        if let Some(emu) = emulator {
            for issue in &emu.issues {
                let (level, incomp) = match issue.kind {
                    CodeIssueKind::MissingPacketClass => (DiffLevel::Class, "MISSING_PACKET_CLASS"),
                    CodeIssueKind::UnregisteredPacket => (DiffLevel::Class, "UNREGISTERED_PACKET_CLASS"),
                    CodeIssueKind::UnannotatedHandler => (DiffLevel::Class, "UNANNOTATED_HANDLER"),
                    CodeIssueKind::EmptyMethod => (DiffLevel::Method, "EMPTY_CRITICAL_METHOD"),
                    CodeIssueKind::StubOrTodo => (DiffLevel::Method, "STUB_OR_TODO_METHOD"),
                    CodeIssueKind::BrokenInternalImport => (DiffLevel::Dependency, "BROKEN_INTERNAL_IMPORT"),
                    CodeIssueKind::SyntaxError => (DiffLevel::Structure, "JAVA_SYNTAX_ERROR"),
                    CodeIssueKind::MissingStaticDataImport => continue,
                };
                push_item(
                    &mut items,
                    &decision_map,
                    level,
                    incomp,
                    issue.severity.clone(),
                    ConfidenceLevel::Observed,
                    "Emulator AST (Java 25)",
                    &issue.file,
                    &format!("{} (linha {})", issue.symbol, issue.line),
                    "Implementação completa e registrada",
                    &issue.message,
                    vec![EvidenceItem {
                        source: "tree-sitter-java AST".into(),
                        location: format!("{}:{}", issue.file, issue.line),
                        summary: issue.message.clone(),
                        confidence: ConfidenceLevel::Observed,
                    }],
                    &issue.message,
                    "Revisar a classe/método no emulador ou gerar correção assistida no Correction Center.",
                    matches!(issue.kind, CodeIssueKind::StubOrTodo | CodeIssueKind::UnregisteredPacket),
                    None,
                );
            }
        }

        // Sort: Critical -> High -> Medium -> Low -> Informational
        items.sort_by_key(|it| match it.severity {
            Severity::Critical => 0,
            Severity::High => 1,
            Severity::Medium => 2,
            Severity::Low => 3,
            Severity::Informational => 4,
        });

        let mut by_severity = BTreeMap::new();
        let mut by_level = BTreeMap::new();
        let mut critical_count = 0;
        let mut high_count = 0;
        let mut medium_count = 0;
        let mut low_count = 0;
        let mut informational_count = 0;
        let mut intentional_custom_candidates = 0;
        let mut fixable_count = 0;

        for it in &items {
            *by_severity.entry(it.severity.as_str().to_string()).or_insert(0) += 1;
            *by_level.entry(it.level.as_str().to_string()).or_insert(0) += 1;
            match it.severity {
                Severity::Critical => critical_count += 1,
                Severity::High => high_count += 1,
                Severity::Medium => medium_count += 1,
                Severity::Low => low_count += 1,
                Severity::Informational => informational_count += 1,
            }
            if it.possible_intentional_custom {
                intentional_custom_candidates += 1;
            }
            if it.fix_hint.is_some() {
                fixable_count += 1;
            }
        }

        DiffReport {
            generated_at: Utc::now(),
            total_items: items.len(),
            by_severity,
            by_level,
            critical_count,
            high_count,
            medium_count,
            low_count,
            informational_count,
            intentional_custom_candidates,
            fixable_count,
            items,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn push_item(
    out: &mut Vec<DiffItem>,
    decision_map: &HashMap<&str, &DiffDecisionRecord>,
    level: DiffLevel,
    incomp: &str,
    severity: Severity,
    confidence: ConfidenceLevel,
    source_file: &str,
    target_file: &str,
    exact_location: &str,
    client_value: &str,
    emulator_value: &str,
    evidences: Vec<EvidenceItem>,
    explanation: impl Into<String>,
    recommended_fix: impl Into<String>,
    possible_intentional_custom: bool,
    fix_hint: Option<DiffFixHint>,
) {
    let key = format!("{:?}|{incomp}|{source_file}|{target_file}|{exact_location}", level);
    let id = format!("diff-{}", &sha256_bytes(key.as_bytes())[..16]);
    let (decision, operator_note) = decision_map
        .get(id.as_str())
        .map(|d| (d.decision.clone(), d.note.clone()))
        .unwrap_or((DiffDecision::Pending, String::new()));

    out.push(DiffItem {
        id,
        level,
        incompatibility_type: incomp.to_string(),
        severity,
        confidence,
        source_file: source_file.to_string(),
        target_file: target_file.to_string(),
        exact_location: exact_location.to_string(),
        client_value: client_value.to_string(),
        emulator_value: emulator_value.to_string(),
        evidences,
        technical_explanation: explanation.into(),
        recommended_fix: recommended_fix.into(),
        possible_intentional_custom,
        decision,
        operator_note,
        fix_hint,
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_intentional_customs_and_attaches_persisted_decisions() {
        let sd = StaticDataAuditReport {
            client_root: "C".into(),
            emulator_root: "E".into(),
            region_tag: "europe".into(),
            analyzed_at: Utc::now(),
            total_domains: 1,
            domains_mapped: 1,
            total_missing_in_server: 2,
            total_server_only_custom: 5,
            domains: vec![eg_static_data_engine::StaticDataDomainAudit {
                domain: "items".into(),
                client_source_found: Some("items.pak::client_items.xml".into()),
                server_target_found: true,
                server_target_path: "items/item_templates.xml".into(),
                server_java_holder: "ItemData".into(),
                client_record_count: 100,
                server_record_count: 103,
                matched_ids: 98,
                missing_in_server_count: 2,
                server_only_custom_count: 5,
                coverage_percent: 98.0,
                sample_missing_ids: vec![1, 2],
                sample_server_only_ids: vec![999001],
                notes: vec![],
            }],
        };

        let r1 = DiffEngine::compare(None, None, None, Some(&sd), &[]);
        assert_eq!(r1.total_items, 2);
        let custom_item = r1
            .items
            .iter()
            .find(|i| i.incompatibility_type == "SERVER_ONLY_CUSTOM_IDS")
            .unwrap();
        assert!(custom_item.possible_intentional_custom);
        assert_eq!(custom_item.severity, Severity::Informational);

        let dec = DiffDecisionRecord {
            diff_id: custom_item.id.clone(),
            decision: DiffDecision::IntentionalCustom,
            note: "Itens custom Lost Academy".into(),
            updated_at: Utc::now(),
        };
        let r2 = DiffEngine::compare(None, None, None, Some(&sd), &[dec]);
        let reloaded = r2.items.iter().find(|i| i.id == custom_item.id).unwrap();
        assert_eq!(reloaded.decision, DiffDecision::IntentionalCustom);
    }
}
