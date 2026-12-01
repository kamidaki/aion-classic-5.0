use chrono::{DateTime, Utc};
use eg_client_parser::ClientAnalysisReport;
use eg_core::{
    ConfidenceLevel, DiagnosticCertainty, DiffDecision, EvidenceItem, Severity, StagedAiProposal,
    StagedProposalStatus, sha256_bytes,
};
use eg_database::DiffDecisionRecord;
use eg_emulator_analyzer::{CodeIssueKind, EmulatorAnalysisReport};
use eg_protocol_engine::{PacketComparisonStatus, ProtocolAuditReport};
use eg_static_data_engine::StaticDataAuditReport;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};

/// All 10 required semantic comparison levels.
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

    pub fn label_pt(&self) -> &'static str {
        match self {
            Self::Directory => "Diretório",
            Self::File => "Arquivo",
            Self::Structure => "Estrutura",
            Self::Field => "Campo / Dados",
            Self::Identifier => "Identificador",
            Self::Opcode => "Opcode",
            Self::Class => "Classe Java",
            Self::Method => "Método",
            Self::Dependency => "Dependência",
            Self::Behavior => "Comportamento",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffFixHint {
    pub target_relative_path: String,
    pub fix_kind: String, // "OPCODE_UPDATE" | "CREATE_PACKET" | "ADD_STATIC_DATA" | "SPAWN_Z_FIX" | "AI_STAGED_PATCH" | "MANUAL_REVIEW"
    pub search_anchor: Option<String>,
    pub replacement_snippet: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffItem {
    pub id: String,
    pub level: DiffLevel,
    pub incompatibility_type: String,
    pub severity: Severity,
    #[serde(default)]
    pub certainty: DiagnosticCertainty,
    pub confidence: ConfidenceLevel,
    pub source_file: String,
    pub target_file: String,
    pub exact_location: String,
    pub client_value: String,
    pub emulator_value: String,
    pub evidences: Vec<EvidenceItem>,
    pub technical_explanation: String,
    pub recommended_fix: String,
    #[serde(default)]
    pub layman_title: String,
    #[serde(default)]
    pub layman_summary: String,
    #[serde(default)]
    pub layman_action: String,
    #[serde(default)]
    pub packet_flow_class: Option<String>,
    #[serde(default)]
    pub ai_proposal_id: Option<String>,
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
    #[serde(default)]
    pub confirmed_count: usize,
    #[serde(default)]
    pub probable_count: usize,
    #[serde(default)]
    pub inconclusive_count: usize,
    #[serde(default)]
    pub not_found_count: usize,
    pub intentional_custom_candidates: usize,
    pub fixable_count: usize,
    pub items: Vec<DiffItem>,
}

pub struct DiffEngine;

impl DiffEngine {
    /// Backwards-compatible comparison entry point without staged AI proposals.
    pub fn compare(
        client: Option<&ClientAnalysisReport>,
        emulator: Option<&EmulatorAnalysisReport>,
        protocol: Option<&ProtocolAuditReport>,
        static_data: Option<&StaticDataAuditReport>,
        persisted_decisions: &[DiffDecisionRecord],
    ) -> DiffReport {
        Self::compare_v2(
            client,
            emulator,
            protocol,
            static_data,
            &[],
            persisted_decisions,
        )
    }

    /// Comprehensive v2 multi-level comparison across all 10 semantic layers + terrain Z-height +
    /// packet payload/flow verification + validated autonomous Gemini AI proposals, strictly enforcing
    /// `DiagnosticCertainty` so unverified hypotheses or intentional customizations NEVER become false errors.
    pub fn compare_v2(
        client: Option<&ClientAnalysisReport>,
        emulator: Option<&EmulatorAnalysisReport>,
        protocol: Option<&ProtocolAuditReport>,
        static_data: Option<&StaticDataAuditReport>,
        staged_ai_proposals: &[StagedAiProposal],
        persisted_decisions: &[DiffDecisionRecord],
    ) -> DiffReport {
        let mut decision_map: HashMap<&str, &DiffDecisionRecord> = HashMap::new();
        for d in persisted_decisions {
            decision_map.insert(d.diff_id.as_str(), d);
        }

        let mut items: Vec<DiffItem> = Vec::new();
        let active_cm_reg_file = emulator
            .map(|e| e.active_client_dispatcher.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or("src/com/aionemu/gameserver/network/factories/AionPacketHandlerFactory.java");

        // 1. Directory & File level checks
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
                    DiffItemInput {
                        level: DiffLevel::Directory,
                        incomp: "REGIONAL_OVERRIDE_MISMATCH",
                        severity: Severity::Medium,
                        certainty: DiagnosticCertainty::Probable,
                        confidence: ConfidenceLevel::High,
                        source_file: "cc.ini / data/europe/",
                        target_file: "data/static_data/static_data.xml",
                        exact_location: "country_code=2",
                        client_value: "Cliente configurado para região europe (cc=2)",
                        emulator_value: "Nenhuma variante *_europe.xml ativa detectada em static_data",
                        evidences: vec![EvidenceItem {
                            source: "Client cc.ini".into(),
                            location: "cc.ini".into(),
                            summary: format!("country_code={:?}, region={}", c.country_code, c.region_tag),
                            confidence: ConfidenceLevel::Observed,
                        }],
                        explanation: "O cliente Europe carrega overrides de data/europe/ sobre data/; o servidor precisa corresponder via *_europe.xml ou catálogo unificado.".into(),
                        recommended_fix: "Validar goodslists_europe.xml e catálogo EU em static_data/items/item_templates.xml.".into(),
                        layman_title: "Região Europa (EU) sem arquivos específicos no servidor".into(),
                        layman_summary: "Seu cliente está configurado para a região Europa, que altera alguns itens e lojas, mas o emulador está usando apenas os arquivos padrão.".into(),
                        layman_action: "Verifique se os itens e lojas da Europa já foram mesclados nos XMLs principais ou ative os overrides *_europe.xml.".into(),
                        packet_flow_class: None,
                        ai_proposal_id: None,
                        possible_intentional_custom: true,
                        fix_hint: None,
                    },
                );
            }

            for missing in &e.static_data.missing_imports {
                push_item(
                    &mut items,
                    &decision_map,
                    DiffItemInput {
                        level: DiffLevel::File,
                        incomp: "MISSING_STATIC_DATA_FILE",
                        severity: Severity::High,
                        certainty: DiagnosticCertainty::ConfirmedIncompatible,
                        confidence: ConfidenceLevel::Observed,
                        source_file: "data/static_data/static_data.xml",
                        target_file: &format!("data/static_data/{missing}"),
                        exact_location: "static_data.xml <import>",
                        client_value: "Referenciado na árvore static_data",
                        emulator_value: "Arquivo ausente no disco",
                        evidences: vec![EvidenceItem {
                            source: "Emulator static_data.xml".into(),
                            location: missing.clone(),
                            summary: "Declaração <import> sem arquivo alvo em disco".into(),
                            confidence: ConfidenceLevel::Observed,
                        }],
                        explanation: format!("O arquivo '{missing}' é importado em static_data.xml mas não foi encontrado."),
                        recommended_fix: format!("Criar '{missing}' a partir do catálogo correspondente do cliente ou remover import obsoleto."),
                        layman_title: format!("Arquivo XML ausente: {missing}"),
                        layman_summary: format!("O servidor tenta carregar '{missing}' ao iniciar, mas esse arquivo não existe na pasta de dados."),
                        layman_action: "Gere o arquivo base em segurança ou remova a referência em static_data.xml.".into(),
                        packet_flow_class: None,
                        ai_proposal_id: None,
                        possible_intentional_custom: false,
                        fix_hint: Some(DiffFixHint {
                            target_relative_path: format!("data/static_data/{missing}"),
                            fix_kind: "ADD_STATIC_DATA".into(),
                            search_anchor: None,
                            replacement_snippet: Some(
                                "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- Gerado pelo Aion Emulator Generator -->\n<root/>\n"
                                    .into(),
                            ),
                        }),
                    },
                );
            }
        }

        // 2. Protocol level checks (Opcode, Payload/Field, Behavior)
        if let Some(proto) = protocol {
            if !proto.crypt_matches_profile {
                push_item(
                    &mut items,
                    &decision_map,
                    DiffItemInput {
                        level: DiffLevel::Behavior,
                        incomp: "CRYPT_PROTOCOL_MISMATCH",
                        severity: Severity::Critical,
                        certainty: DiagnosticCertainty::ConfirmedIncompatible,
                        confidence: ConfidenceLevel::Observed,
                        source_file: "GameVersionProfile",
                        target_file: "src/com/aionemu/gameserver/network/Crypt.java",
                        exact_location: "Crypt.java",
                        client_value: "Constantes do perfil de versão ativo",
                        emulator_value: &proto.crypt_notes.join(" | "),
                        evidences: vec![EvidenceItem {
                            source: "ProtocolEngine".into(),
                            location: "Crypt.java".into(),
                            summary: proto.crypt_notes.join("; "),
                            confidence: ConfidenceLevel::Observed,
                        }],
                        explanation: "Divergência nas constantes de ofuscação de opcodes ou staticServerPacketCode impede comunicação cliente ↔ servidor.".into(),
                        recommended_fix: "Alinhar Crypt.java às constantes comprovadas da versão do cliente.".into(),
                        layman_title: "Chave de criptografia de rede incompatível".into(),
                        layman_summary: "O cliente e o servidor estão usando chaves diferentes para codificar os pacotes de rede, o que impede o jogador de entrar no jogo.".into(),
                        layman_action: "Ajuste as constantes em Crypt.java para coincidir com o cliente Classic 5.0.".into(),
                        packet_flow_class: None,
                        ai_proposal_id: None,
                        possible_intentional_custom: false,
                        fix_hint: None,
                    },
                );
            }

            for pkt in &proto.entries {
                match pkt.status {
                    PacketComparisonStatus::OpcodeMismatch => {
                        let client_op = pkt.client_opcode.unwrap_or(0);
                        let client_wire = pkt.client_wire_opcode.unwrap_or(client_op);
                        let emu_op = pkt.emulator_opcode.unwrap_or(0);
                        let emu_wire = pkt.emulator_wire_opcode.unwrap_or(emu_op);
                        let target_reg = if pkt.direction == "C->S" {
                            active_cm_reg_file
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
                                Some(format!("addPacket({}.class, 0x{:X}", pkt.class_name, emu_wire)),
                                Some(format!(
                                    "addPacket({}.class, 0x{:04X}, {});",
                                    pkt.class_name, client_wire, states
                                )),
                            )
                        } else {
                            (
                                Some(format!("addPacketOpcode({emu_op}, {}.class);", pkt.class_name)),
                                Some(format!("addPacketOpcode({client_op}, {}.class);", pkt.class_name)),
                            )
                        };

                        let sev = if pkt.certainty == DiagnosticCertainty::ConfirmedIncompatible {
                            Severity::Critical
                        } else if pkt.certainty == DiagnosticCertainty::Probable {
                            Severity::High
                        } else {
                            Severity::Low
                        };

                        push_item(
                            &mut items,
                            &decision_map,
                            DiffItemInput {
                                level: DiffLevel::Opcode,
                                incomp: if pkt.direction == "C->S" {
                                    "CM_OPCODE_MISMATCH"
                                } else {
                                    "SM_OPCODE_MISMATCH"
                                },
                                severity: sev,
                                certainty: pkt.certainty,
                                confidence: pkt.confidence.clone(),
                                source_file: pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                                target_file: target_reg,
                                exact_location: &format!(
                                    "{} (0x{:04X} vs 0x{:04X})",
                                    pkt.class_name, client_op, emu_op
                                ),
                                client_value: &format!(
                                    "{} (0x{:04X}, wire 0x{:04X})",
                                    client_op, client_op, client_wire
                                ),
                                emulator_value: &format!(
                                    "{} (0x{:04X}, wire 0x{:04X})",
                                    emu_op, emu_op, emu_wire
                                ),
                                evidences: pkt.evidences.clone(),
                                explanation: pkt.explanation.clone(),
                                recommended_fix: format!(
                                    "Atualizar registro de '{}' em '{}' para opcode 0x{:04X} (wire 0x{:04X}) e revisar serialização ({} chamadas IO).",
                                    pkt.class_name,
                                    target_reg,
                                    client_op,
                                    client_wire,
                                    pkt.emulator_io_sequence.len()
                                ),
                                layman_title: format!(
                                    "Código de rede divergente em {}",
                                    pkt.class_name
                                ),
                                layman_summary: format!(
                                    "O cliente envia/espera o código 0x{:04X} para {}, mas o servidor está escutando 0x{:04X}. Isso faz essa função do jogo falhar ou ser ignorada.",
                                    client_op, pkt.class_name, emu_op
                                ),
                                layman_action: format!(
                                    "Selecione a correção automática ao lado para atualizar o código de {} com backup garantido.",
                                    pkt.class_name
                                ),
                                packet_flow_class: Some(pkt.class_name.clone()),
                                ai_proposal_id: None,
                                possible_intentional_custom: false,
                                fix_hint: Some(DiffFixHint {
                                    target_relative_path: target_reg.to_string(),
                                    fix_kind: "OPCODE_UPDATE".into(),
                                    search_anchor: anchor,
                                    replacement_snippet: repl,
                                }),
                            },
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
                        let sev = if pkt.certainty == DiagnosticCertainty::ConfirmedIncompatible {
                            Severity::High
                        } else {
                            Severity::Medium
                        };
                        push_item(
                            &mut items,
                            &decision_map,
                            DiffItemInput {
                                level: DiffLevel::Opcode,
                                incomp: if pkt.direction == "C->S" {
                                    "CM_PACKET_MISSING"
                                } else {
                                    "SM_PACKET_MISSING"
                                },
                                severity: sev,
                                certainty: pkt.certainty,
                                confidence: pkt.confidence.clone(),
                                source_file: pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                                target_file: &target_file,
                                exact_location: &format!("opcode 0x{:04X}", client_op),
                                client_value: &format!(
                                    "0x{:04X} (wire 0x{:04X}, payload {:?})",
                                    client_op,
                                    pkt.client_wire_opcode.unwrap_or(client_op),
                                    pkt.payload_range
                                ),
                                emulator_value: "Ausente no dispatcher ativo",
                                evidences: pkt.evidences.clone(),
                                explanation: pkt.explanation.clone(),
                                recommended_fix: format!(
                                    "Inspecionar fluxo de '{}' e criar implementação validada no dispatcher '{}'.",
                                    pkt.class_name, active_cm_reg_file
                                ),
                                layman_title: format!("Pacote do cliente ainda não existe: {}", pkt.class_name),
                                layman_summary: format!(
                                    "O cliente Classic 5.0 possui o pacote {} (0x{:04X}), mas o servidor ainda não tem uma classe registrada para responder a ele.",
                                    pkt.class_name, client_op
                                ),
                                layman_action: "Veja os detalhes do fluxo ou use o Agente Gemini para preparar a implementação segura.".into(),
                                packet_flow_class: Some(pkt.class_name.clone()),
                                ai_proposal_id: None,
                                possible_intentional_custom: false,
                                fix_hint: Some(DiffFixHint {
                                    target_relative_path: target_file.clone(),
                                    fix_kind: "CREATE_PACKET".into(),
                                    search_anchor: None,
                                    replacement_snippet: None,
                                }),
                            },
                        );
                    }
                    PacketComparisonStatus::ReassignedOrRenamed => {
                        let client_op = pkt.client_opcode.unwrap_or(0);
                        let active_cls = pkt
                            .emulator_active_class_on_opcode
                            .as_deref()
                            .unwrap_or(&pkt.class_name);
                        push_item(
                            &mut items,
                            &decision_map,
                            DiffItemInput {
                                level: DiffLevel::Class,
                                incomp: "PACKET_REASSIGNED_OR_RENAMED",
                                severity: Severity::Low,
                                certainty: DiagnosticCertainty::Probable,
                                confidence: ConfidenceLevel::Medium,
                                source_file: pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                                target_file: if pkt.direction == "C->S" {
                                    active_cm_reg_file
                                } else {
                                    "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java"
                                },
                                exact_location: &format!("opcode 0x{:04X} ({active_cls})", client_op),
                                client_value: pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                                emulator_value: &format!("Ativo em '{active_cls}'"),
                                evidences: pkt.evidences.clone(),
                                explanation: pkt.explanation.clone(),
                                recommended_fix: format!(
                                    "Confirmar se '{active_cls}' implementa corretamente o pacote nativo; se sim, marcar como 'Customização Intencional'."
                                ),
                                layman_title: format!("Pacote já existe com outro nome ({active_cls})"),
                                layman_summary: format!(
                                    "O código 0x{:04X} já está funcionando no servidor sob o nome '{active_cls}'. Provavelmente não é um bug, apenas um nome diferente da tabela.",
                                    client_op
                                ),
                                layman_action: "Nenhuma ação urgente necessária; você pode marcar como 'Ignorar' ou 'Customização Intencional'.".into(),
                                packet_flow_class: Some(active_cls.to_string()),
                                ai_proposal_id: None,
                                possible_intentional_custom: true,
                                fix_hint: None,
                            },
                        );
                    }
                    PacketComparisonStatus::UnverifiedHypothesis => {
                        let op = pkt.client_opcode.unwrap_or(0);
                        push_item(
                            &mut items,
                            &decision_map,
                            DiffItemInput {
                                level: DiffLevel::Opcode,
                                incomp: "PACKET_UNVERIFIED_HYPOTHESIS",
                                severity: Severity::Informational,
                                certainty: DiagnosticCertainty::UnknownInsufficientEvidence,
                                confidence: ConfidenceLevel::Low,
                                source_file: pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                                target_file: if pkt.direction == "C->S" {
                                    active_cm_reg_file
                                } else {
                                    "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java"
                                },
                                exact_location: &format!("opcode 0x{:04X} (0 capturas)", op),
                                client_value: "Hipótese sem captura PCAP confirmada",
                                emulator_value: "Não registrado (não considerado erro)",
                                evidences: pkt.evidences.clone(),
                                explanation: pkt.explanation.clone(),
                                recommended_fix: "Capturar tráfego real (PCAPNG) ou desempacotar Game.dll antes de criar classe no emulador.".into(),
                                layman_title: format!("Entrada ainda sem prova real ({})", pkt.class_name),
                                layman_summary: "Esta entrada aparece como hipótese na tabela, sem nenhuma captura de rede real confirmando que o jogo a utiliza.".into(),
                                layman_action: "Não precisa alterar nada no servidor enquanto não houver evidência real.".into(),
                                packet_flow_class: Some(pkt.class_name.clone()),
                                ai_proposal_id: None,
                                possible_intentional_custom: true,
                                fix_hint: None,
                            },
                        );
                    }
                    PacketComparisonStatus::UnimplementedCommented => {
                        let op = pkt.client_opcode.or(pkt.emulator_opcode).unwrap_or(0);
                        push_item(
                            &mut items,
                            &decision_map,
                            DiffItemInput {
                                level: DiffLevel::Behavior,
                                incomp: "PACKET_COMMENTED_UNIMPLEMENTED",
                                severity: if pkt.certainty == DiagnosticCertainty::ConfirmedIncompatible {
                                    Severity::Medium
                                } else {
                                    Severity::Low
                                },
                                certainty: pkt.certainty,
                                confidence: pkt.confidence.clone(),
                                source_file: pkt.native_name.as_deref().unwrap_or(&pkt.class_name),
                                target_file: if pkt.direction == "C->S" {
                                    active_cm_reg_file
                                } else {
                                    "src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java"
                                },
                                exact_location: &format!("opcode 0x{:04X}", op),
                                client_value: pkt.native_name.as_deref().unwrap_or("presente"),
                                emulator_value: "Comentado / desativado",
                                evidences: pkt.evidences.clone(),
                                explanation: pkt.explanation.clone(),
                                recommended_fix: "Verificar se o pacote foi desativado intencionalmente no Classic 5.0 (ex.: Housing) ou precisa de ativação.".into(),
                                layman_title: format!("Pacote desativado (comentado): {}", pkt.class_name),
                                layman_summary: format!("O pacote {} está comentado no código do servidor. Alguns sistemas antigos (como Housing) ficam comentados de propósito no Classic.", pkt.class_name),
                                layman_action: "Só reative se você realmente quiser usar esse sistema no servidor.".into(),
                                packet_flow_class: Some(pkt.class_name.clone()),
                                ai_proposal_id: None,
                                possible_intentional_custom: true,
                                fix_hint: None,
                            },
                        );
                    }
                    _ => {}
                }
            }

            // 2b. Packet Payload/Schema fixed-byte incompatibilities from ReconstructedPacketFlow
            for flow in &proto.reconstructed_flows {
                if flow.payload_compatible == Some(false) {
                    let target = flow
                        .server_path
                        .as_deref()
                        .unwrap_or(&flow.server_class);
                    push_item(
                        &mut items,
                        &decision_map,
                        DiffItemInput {
                            level: DiffLevel::Field,
                            incomp: "PACKET_PAYLOAD_SIZE_MISMATCH",
                            severity: Severity::High,
                            certainty: DiagnosticCertainty::ConfirmedIncompatible,
                            confidence: ConfidenceLevel::Observed,
                            source_file: flow
                                .client_native_name
                                .as_deref()
                                .unwrap_or(&flow.server_class),
                            target_file: target,
                            exact_location: &format!(
                                "{} ({} campos IO)",
                                flow.server_class,
                                flow.fields.len()
                            ),
                            client_value: &format!("PCAP {:?}", flow.pcap_payload_range),
                            emulator_value: &format!(
                                "Emulador min={}B, max={:?}B",
                                flow.min_fixed_bytes, flow.max_fixed_bytes
                            ),
                            evidences: flow.evidences.clone(),
                            explanation: flow.payload_note.clone(),
                            recommended_fix: format!(
                                "Revisar sequência de leitura/escrita em '{}' comparando com o tamanho real de payload do cliente Classic 5.0.",
                                flow.server_class
                            ),
                            layman_title: format!(
                                "Tamanho de dados incompatível no pacote {}",
                                flow.server_class
                            ),
                            layman_summary: format!(
                                "O emulador espera uma quantidade fixa de bytes diferente da que o cliente realmente troca em {}. Isso pode causar desconexão ou leitura corrompida.",
                                flow.server_class
                            ),
                            layman_action: "Abra o Fluxo de Pacotes para conferir os campos lidos/escritos e ajuste os tipos faltantes.".into(),
                            packet_flow_class: Some(flow.server_class.clone()),
                            ai_proposal_id: None,
                            possible_intentional_custom: false,
                            fix_hint: None,
                        },
                    );
                }
            }
        }

        // 3. Static Data level checks + Client Terrain Z-height vs NPC Spawns
        if let Some(sd) = static_data {
            for dom in &sd.domains {
                if !dom.server_target_found && dom.client_source_found.is_some() {
                    push_item(
                        &mut items,
                        &decision_map,
                        DiffItemInput {
                            level: DiffLevel::Structure,
                            incomp: "STATIC_DATA_DOMAIN_MISSING",
                            severity: Severity::High,
                            certainty: DiagnosticCertainty::ConfirmedIncompatible,
                            confidence: ConfidenceLevel::Observed,
                            source_file: dom.client_source_found.as_deref().unwrap_or(&dom.domain),
                            target_file: &dom.server_target_path,
                            exact_location: &dom.domain,
                            client_value: &format!("{} registros no cliente", dom.client_record_count),
                            emulator_value: "Destino ausente em static_data",
                            evidences: vec![EvidenceItem {
                                source: "StaticDataEngine".into(),
                                location: dom.domain.clone(),
                                summary: format!(
                                    "Catálogo cliente possui {} IDs sem arquivo correspondente no servidor",
                                    dom.client_record_count
                                ),
                                confidence: ConfidenceLevel::Observed,
                            }],
                            explanation: format!(
                                "Domínio '{}' existe no cliente ({} IDs) mas não possui destino em static_data ({}).",
                                dom.domain, dom.client_record_count, dom.server_target_path
                            ),
                            recommended_fix: format!("Gerar static_data para '{}' usando o Static Data Engine.", dom.domain),
                            layman_title: format!("Catálogo '{}' faltando no servidor", dom.domain),
                            layman_summary: format!("O cliente tem {} registros de '{}', mas o servidor não tem o arquivo XML correspondente.", dom.client_record_count, dom.domain),
                            layman_action: "Gere o catálogo base a partir do cliente mantendo as configurações do servidor.".into(),
                            packet_flow_class: None,
                            ai_proposal_id: None,
                            possible_intentional_custom: false,
                            fix_hint: None,
                        },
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
                        DiffItemInput {
                            level: DiffLevel::Identifier,
                            incomp: "STATIC_DATA_MISSING_IDS",
                            severity: sev,
                            certainty: DiagnosticCertainty::Probable,
                            confidence: ConfidenceLevel::Observed,
                            source_file: dom.client_source_found.as_deref().unwrap_or(&dom.domain),
                            target_file: &dom.server_target_path,
                            exact_location: &format!(
                                "domínio={} (cobertura {:.1}%)",
                                dom.domain, dom.coverage_percent
                            ),
                            client_value: &format!("{} IDs no cliente", dom.client_record_count),
                            emulator_value: &format!(
                                "{} IDs no servidor ({} ausentes; ex.: {})",
                                dom.server_record_count, dom.missing_in_server_count, sample_str
                            ),
                            evidences: vec![EvidenceItem {
                                source: "StaticDataEngine".into(),
                                location: dom.server_java_holder.clone(),
                                summary: format!(
                                    "Matched={} / Client={} ({:.2}%)",
                                    dom.matched_ids, dom.client_record_count, dom.coverage_percent
                                ),
                                confidence: ConfidenceLevel::Observed,
                            }],
                            explanation: format!(
                                "Existem {} identificadores em '{}' do cliente ausentes no servidor (holder Java: {}).",
                                dom.missing_in_server_count, dom.domain, dom.server_java_holder
                            ),
                            recommended_fix: format!(
                                "Sincronizar IDs ausentes em '{}' preservando campos exclusivos do servidor.",
                                dom.domain
                            ),
                            layman_title: format!(
                                "{} registro(s) de '{}' do cliente não existem no servidor",
                                dom.missing_in_server_count, dom.domain
                            ),
                            layman_summary: format!(
                                "O servidor cobre {:.1}% dos '{}' do cliente (exemplos faltantes: {}).",
                                dom.coverage_percent, dom.domain, sample_str
                            ),
                            layman_action: "Sincronize apenas os IDs necessários sem sobrescrever seus ajustes customizados.".into(),
                            packet_flow_class: None,
                            ai_proposal_id: None,
                            possible_intentional_custom: false,
                            fix_hint: None,
                        },
                    );
                }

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
                        DiffItemInput {
                            level: DiffLevel::Field,
                            incomp: "SERVER_ONLY_CUSTOM_IDS",
                            severity: Severity::Informational,
                            certainty: DiagnosticCertainty::NotFoundInSource,
                            confidence: ConfidenceLevel::Observed,
                            source_file: dom.client_source_found.as_deref().unwrap_or(&dom.domain),
                            target_file: &dom.server_target_path,
                            exact_location: &format!("domínio={}", dom.domain),
                            client_value: "Ausente no catálogo base do cliente",
                            emulator_value: &format!(
                                "{} IDs exclusivos no servidor (ex.: {})",
                                dom.server_only_custom_count, sample_str
                            ),
                            evidences: vec![EvidenceItem {
                                source: "StaticDataEngine".into(),
                                location: dom.domain.clone(),
                                summary: "IDs presentes apenas no emulador — possível customização intencional".into(),
                                confidence: ConfidenceLevel::Observed,
                            }],
                            explanation: "IDs existentes somente no servidor podem representar conteúdo customizado (Lost Academy) ou legado; não são classificados como erro.".into(),
                            recommended_fix: "Revisar e marcar como 'Customização Intencional' ou 'Ignorar' conforme política do servidor.".into(),
                            layman_title: format!("Conteúdo exclusivo do seu servidor em '{}'", dom.domain),
                            layman_summary: format!("Foram encontrados {} registros exclusivos do emulador. Eles são protegidos e nunca são removidos automaticamente.", dom.server_only_custom_count),
                            layman_action: "Pode manter como está ou marcar como 'Customização Intencional'.".into(),
                            packet_flow_class: None,
                            ai_proposal_id: None,
                            possible_intentional_custom: true,
                            fix_hint: None,
                        },
                    );
                }
            }

            // 3b. Client Terrain `land_map.h32` vs Emulator NPC Spawns Z-height anomalies (ALWAYS Probable!)
            if let Some(ref terrain_rep) = sd.spawn_terrain {
                for anom in terrain_rep.anomalies.iter().take(120) {
                    push_item(
                        &mut items,
                        &decision_map,
                        DiffItemInput {
                            level: DiffLevel::Field,
                            incomp: "NPC_SPAWN_Z_HEIGHT_ANOMALY",
                            severity: Severity::Medium,
                            certainty: DiagnosticCertainty::Probable,
                            confidence: ConfidenceLevel::High,
                            source_file: &format!("Levels/{}/land_map.h32", anom.map_name),
                            target_file: &anom.xml_relative_path,
                            exact_location: &format!(
                                "map={} npc={} linha {} ({:.1}, {:.1})",
                                anom.map_id, anom.npc_id, anom.line_number, anom.x, anom.y
                            ),
                            client_value: &format!(
                                "Terreno cliente Z = {:.3} (sugestão {:.3})",
                                anom.client_terrain_z,
                                anom.client_terrain_z + 0.15
                            ),
                            emulator_value: &format!(
                                "Spawn XML Z = {:.3} (delta {:+.2}m)",
                                anom.emulator_z, anom.delta_z
                            ),
                            evidences: vec![EvidenceItem {
                                source: "Client Terrain land_map.h32".into(),
                                location: format!("Levels/{} @ ({:.1}, {:.1})", anom.map_name, anom.x, anom.y),
                                summary: format!(
                                    "Interpolação 2-triângulos: Z_terreno={:.3} vs Z_spawn={:.3} (abaixo do chão em {:.2}m; validar se não é caverna/CGF 3D).",
                                    anom.client_terrain_z,
                                    anom.emulator_z,
                                    -anom.delta_z
                                ),
                                confidence: ConfidenceLevel::High,
                            }],
                            explanation: format!(
                                "NPC {} no mapa {} ({}) está posicionado {:.2}m abaixo da malha base do terreno do cliente (Z={:.3} vs terreno={:.3}). Classificado como PROVÁVEL porque cavernas e estruturas 3D (CGF) podem ficar abaixo do terreno base.",
                                anom.npc_id, anom.map_id, anom.map_name, -anom.delta_z, anom.emulator_z, anom.client_terrain_z
                            ),
                            recommended_fix: format!(
                                "Ajustar atributo z na linha {} para {:.3} caso este NPC esteja em superfície aberta (não em caverna/ponte).",
                                anom.line_number,
                                anom.client_terrain_z + 0.15
                            ),
                            layman_title: format!(
                                "NPC {} possivelmente enterrado no mapa {}",
                                anom.npc_id, anom.map_name
                            ),
                            layman_summary: format!(
                                "A altura (Z) deste NPC no XML ({:.1}m) está {:.1}m abaixo do chão do terreno do cliente ({:.1}m). Se não for dentro de uma caverna, ele vai aparecer embaixo do solo.",
                                anom.emulator_z, -anom.delta_z, anom.client_terrain_z
                            ),
                            layman_action: "Confira se o ponto é em área aberta e aplique a correção granular da linha Z com 1 clique.".into(),
                            packet_flow_class: None,
                            ai_proposal_id: None,
                            possible_intentional_custom: true,
                            fix_hint: Some(DiffFixHint {
                                target_relative_path: anom.xml_relative_path.clone(),
                                fix_kind: "SPAWN_Z_FIX".into(),
                                search_anchor: Some(anom.spot_line_original.clone()),
                                replacement_snippet: Some(anom.spot_line_suggested.clone()),
                            }),
                        },
                    );
                }
            }
        }

        // 4. Emulator AST semantic issues (honoring exact DiagnosticCertainty from Phase A!)
        if let Some(emu) = emulator {
            for issue in &emu.issues {
                let (level, incomp, layman_title, layman_summary, layman_action) = match issue.kind {
                    CodeIssueKind::MissingPacketClass => (
                        DiffLevel::Class,
                        "MISSING_PACKET_CLASS",
                        format!("Classe de pacote não encontrada: {}", issue.symbol),
                        format!("O registro de rede aponta para '{}', mas o arquivo Java dessa classe não existe no emulador.", issue.symbol),
                        "Crie a classe Java faltante ou remova o registro quebrado.".to_string(),
                    ),
                    CodeIssueKind::UnregisteredPacket => (
                        DiffLevel::Class,
                        "UNREGISTERED_PACKET_CLASS",
                        format!("Classe de pacote sem registro ativo: {}", issue.symbol),
                        format!("A classe '{}' existe no código-fonte, mas não está registrada na tabela ativa de opcodes.", issue.symbol),
                        "Registre a classe caso o cliente Classic 5.0 utilize esse pacote, ou ignore se for legado.".to_string(),
                    ),
                    CodeIssueKind::UnannotatedHandler => (
                        DiffLevel::Class,
                        "UNANNOTATED_HANDLER",
                        format!("Handler sem anotação obrigatória: {}", issue.symbol),
                        format!("O handler '{}' não possui anotação de registro (@AIName / @QuestHandler) e pode não ser carregado pelo servidor.", issue.symbol),
                        "Adicione a anotação correspondente ou marque a classe como abstract se for apenas base.".to_string(),
                    ),
                    CodeIssueKind::EmptyMethod => (
                        DiffLevel::Method,
                        "EMPTY_CRITICAL_METHOD",
                        format!("Método vazio em pacote: {}", issue.symbol),
                        format!("O método '{}' está vazio, então o servidor recebe o pacote mas não executa nenhuma lógica.", issue.symbol),
                        "Verifique se o pacote realmente não precisa de ação ou implemente o comportamento esperado.".to_string(),
                    ),
                    CodeIssueKind::StubOrTodo => (
                        DiffLevel::Method,
                        "STUB_OR_TODO_METHOD",
                        format!("Trecho marcado como pendente (TODO): {}", issue.symbol),
                        "Existe um comentário TODO/FIXME neste trecho indicando trabalho incompleto.".to_string(),
                        "Revise quando possível; não bloqueia a execução imediata.".to_string(),
                    ),
                    CodeIssueKind::BrokenInternalImport => (
                        DiffLevel::Dependency,
                        "BROKEN_INTERNAL_IMPORT",
                        format!("Import interno quebrado em {}", issue.symbol),
                        format!("O arquivo importa '{}', mas essa classe não foi localizada no projeto.", issue.symbol),
                        "Corrija o pacote importado ou restaure a classe ausente.".to_string(),
                    ),
                    CodeIssueKind::SyntaxError => (
                        DiffLevel::Structure,
                        "JAVA_SYNTAX_ERROR",
                        format!("Erro de sintaxe Java em {}", issue.file),
                        "O analisador Java 25 detectou uma estrutura sintática inválida que impedirá a compilação.".to_string(),
                        "Abra o arquivo na linha indicada e corrija a sintaxe antes de compilar.".to_string(),
                    ),
                    CodeIssueKind::OpcodeStateCollision => (
                        DiffLevel::Opcode,
                        "OPCODE_STATE_COLLISION",
                        format!("Colisão de opcode no mesmo estado: {}", issue.symbol),
                        "Dois pacotes diferentes estão usando exatamente o mesmo código no mesmo estado de conexão; o segundo sobrescreve o primeiro.".to_string(),
                        "Corrija o código wire duplicado em AionPacketHandlerFactory.java.".to_string(),
                    ),
                    CodeIssueKind::UnresolvedOpcodeConstant => (
                        DiffLevel::Opcode,
                        "UNRESOLVED_OPCODE_CONSTANT",
                        format!("Constante de opcode não resolvida: {}", issue.symbol),
                        "O registro usa uma constante Java cujo valor numérico não pôde ser resolvido estaticamente.".to_string(),
                        "Confira o valor da constante na classe informada.".to_string(),
                    ),
                    CodeIssueKind::MissingStaticDataImport => continue,
                };

                push_item(
                    &mut items,
                    &decision_map,
                    DiffItemInput {
                        level,
                        incomp,
                        severity: issue.severity.clone(),
                        certainty: issue.certainty,
                        confidence: if issue.certainty == DiagnosticCertainty::ConfirmedIncompatible {
                            ConfidenceLevel::Observed
                        } else {
                            ConfidenceLevel::Medium
                        },
                        source_file: "Emulator AST (Java 25)",
                        target_file: &issue.file,
                        exact_location: &format!("{} (linha {})", issue.symbol, issue.line),
                        client_value: "Implementação íntegra e registrada",
                        emulator_value: &issue.message,
                        evidences: vec![EvidenceItem {
                            source: "tree-sitter-java AST".into(),
                            location: format!("{}:{}", issue.file, issue.line),
                            summary: issue.message.clone(),
                            confidence: ConfidenceLevel::Observed,
                        }],
                        explanation: issue.message.clone(),
                        recommended_fix: "Revisar a classe/método no emulador ou aplicar correção granular no painel ao lado.".into(),
                        layman_title,
                        layman_summary,
                        layman_action,
                        packet_flow_class: if issue.symbol.starts_with("CM_")
                            || issue.symbol.starts_with("SM_")
                            || issue.symbol.starts_with("S_")
                        {
                            Some(issue.symbol.clone())
                        } else {
                            None
                        },
                        ai_proposal_id: None,
                        possible_intentional_custom: matches!(
                            issue.kind,
                            CodeIssueKind::StubOrTodo
                                | CodeIssueKind::UnregisteredPacket
                                | CodeIssueKind::UnresolvedOpcodeConstant
                        ),
                        fix_hint: None,
                    },
                );
            }
        }

        // 5. Autonomous Gemini AI validated staged proposals surfaced directly in DIFF!
        for prop in staged_ai_proposals {
            if !matches!(
                prop.status,
                StagedProposalStatus::ValidatedReady | StagedProposalStatus::ValidationWarnings
            ) {
                continue;
            }
            let val_note = if prop.validation_issues.is_empty() {
                "AST Java 25 / XML OK".to_string()
            } else {
                prop.validation_issues.join("; ")
            };
            push_item(
                &mut items,
                &decision_map,
                DiffItemInput {
                    level: DiffLevel::Behavior,
                    incomp: "AI_AUTONOMOUS_PROPOSAL",
                    severity: Severity::Medium,
                    certainty: DiagnosticCertainty::Probable,
                    confidence: ConfidenceLevel::High,
                    source_file: &format!("Agente Gemini ({})", prop.model),
                    target_file: &prop.target_relative_path,
                    exact_location: prop.trigger_kind.label_pt(),
                    client_value: &prop.title,
                    emulator_value: "Proposta validada em staging isolado (pronta para DIFF)",
                    evidences: vec![EvidenceItem {
                        source: format!("Agente Autônomo Gemini ({})", prop.model),
                        location: prop.staging_file_path.clone(),
                        summary: format!(
                            "Status={} ({}) • custo=${:.5}",
                            prop.status.as_str(),
                            val_note,
                            prop.estimated_cost_usd
                        ),
                        confidence: ConfidenceLevel::High,
                    }],
                    explanation: prop.technical_rationale.clone(),
                    recommended_fix: "Revisar o código proposto no DIFF granular, simular (Dry-Run) e aplicar somente se aprovado.".into(),
                    layman_title: format!("Sugestão automática da IA: {}", prop.title),
                    layman_summary: prop.layman_explanation.clone(),
                    layman_action: "Clique para visualizar o DIFF linha a linha e decida se deseja aplicar ou descartar.".into(),
                    packet_flow_class: None,
                    ai_proposal_id: Some(prop.proposal_id.clone()),
                    possible_intentional_custom: false,
                    fix_hint: prop.proposed_code.as_ref().map(|code| DiffFixHint {
                        target_relative_path: prop.target_relative_path.clone(),
                        fix_kind: "AI_STAGED_PATCH".into(),
                        search_anchor: None,
                        replacement_snippet: Some(code.clone()),
                    }),
                },
            );
        }

        // Sort: Certainty (Confirmed -> Probable -> Inconclusive -> NotFound), then Severity (Critical -> Info)
        items.sort_by_key(|it| {
            let cert_rank = match it.certainty {
                DiagnosticCertainty::ConfirmedIncompatible => 0,
                DiagnosticCertainty::Probable => 1,
                DiagnosticCertainty::UnknownInsufficientEvidence => 2,
                DiagnosticCertainty::NotFoundInSource => 3,
            };
            let sev_rank = match it.severity {
                Severity::Critical => 0,
                Severity::High => 1,
                Severity::Medium => 2,
                Severity::Low => 3,
                Severity::Informational => 4,
            };
            (cert_rank, sev_rank)
        });

        let mut by_severity = BTreeMap::new();
        let mut by_level = BTreeMap::new();
        let mut critical_count = 0;
        let mut high_count = 0;
        let mut medium_count = 0;
        let mut low_count = 0;
        let mut informational_count = 0;
        let mut confirmed_count = 0;
        let mut probable_count = 0;
        let mut inconclusive_count = 0;
        let mut not_found_count = 0;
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
            match it.certainty {
                DiagnosticCertainty::ConfirmedIncompatible => confirmed_count += 1,
                DiagnosticCertainty::Probable => probable_count += 1,
                DiagnosticCertainty::UnknownInsufficientEvidence => inconclusive_count += 1,
                DiagnosticCertainty::NotFoundInSource => not_found_count += 1,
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
            confirmed_count,
            probable_count,
            inconclusive_count,
            not_found_count,
            intentional_custom_candidates,
            fixable_count,
            items,
        }
    }
}

struct DiffItemInput<'a> {
    level: DiffLevel,
    incomp: &'a str,
    severity: Severity,
    certainty: DiagnosticCertainty,
    confidence: ConfidenceLevel,
    source_file: &'a str,
    target_file: &'a str,
    exact_location: &'a str,
    client_value: &'a str,
    emulator_value: &'a str,
    evidences: Vec<EvidenceItem>,
    explanation: String,
    recommended_fix: String,
    layman_title: String,
    layman_summary: String,
    layman_action: String,
    packet_flow_class: Option<String>,
    ai_proposal_id: Option<String>,
    possible_intentional_custom: bool,
    fix_hint: Option<DiffFixHint>,
}

fn push_item(
    out: &mut Vec<DiffItem>,
    decision_map: &HashMap<&str, &DiffDecisionRecord>,
    inp: DiffItemInput<'_>,
) {
    let key = format!(
        "{:?}|{}|{}|{}|{}",
        inp.level, inp.incomp, inp.source_file, inp.target_file, inp.exact_location
    );
    let id = format!("diff-{}", &sha256_bytes(key.as_bytes())[..16]);
    let (decision, operator_note) = decision_map
        .get(id.as_str())
        .map(|d| (d.decision.clone(), d.note.clone()))
        .unwrap_or((DiffDecision::Pending, String::new()));

    out.push(DiffItem {
        id,
        level: inp.level,
        incompatibility_type: inp.incomp.to_string(),
        severity: inp.severity,
        certainty: inp.certainty,
        confidence: inp.confidence,
        source_file: inp.source_file.to_string(),
        target_file: inp.target_file.to_string(),
        exact_location: inp.exact_location.to_string(),
        client_value: inp.client_value.to_string(),
        emulator_value: inp.emulator_value.to_string(),
        evidences: inp.evidences,
        technical_explanation: inp.explanation,
        recommended_fix: inp.recommended_fix,
        layman_title: inp.layman_title,
        layman_summary: inp.layman_summary,
        layman_action: inp.layman_action,
        packet_flow_class: inp.packet_flow_class,
        ai_proposal_id: inp.ai_proposal_id,
        possible_intentional_custom: inp.possible_intentional_custom,
        decision,
        operator_note,
        fix_hint: inp.fix_hint,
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
                ..Default::default()
            }],
            ..Default::default()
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
        assert_eq!(custom_item.certainty, DiagnosticCertainty::NotFoundInSource);
        assert!(!custom_item.layman_title.is_empty());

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
