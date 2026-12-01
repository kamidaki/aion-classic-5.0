use crate::theme;
use eg_core::{ConfidenceLevel, EvidenceItem};
use eg_engine::PlatformEngine;
use eg_protocol_engine::{
    PacketComparisonStatus, PacketFieldSpec, PacketFieldType, PacketGenerationOutcome,
    PacketSpecInput,
};

pub struct ProtocolViewState {
    pub filter: String,
    pub only_issues: bool,
    pub gen_is_cm: bool,
    pub gen_class: String,
    pub gen_native: String,
    pub gen_opcode_hex: String,
    pub gen_fields_csv: String,
    pub gen_sm_response: String,
    pub gen_evidence: String,
    pub gen_feedback: Option<String>,
}

impl Default for ProtocolViewState {
    fn default() -> Self {
        Self {
            filter: String::new(),
            only_issues: false,
            gen_is_cm: true,
            gen_class: "CM_CUSTOM_ACTION".into(),
            gen_native: "C_CUSTOM_ACTION".into(),
            gen_opcode_hex: "0x0140".into(),
            gen_fields_csv: "targetObjectId:int,actionType:ubyte".into(),
            gen_sm_response: "SM_SYSTEM_MESSAGE".into(),
            gen_evidence: "PCAPNG frame#1: 5 bytes (u32 targetObjectId + u8 actionType)".into(),
            gen_feedback: None,
        }
    }
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut ProtocolViewState,
    on_navigate: &mut Option<crate::NavSection>,
) {
    ui.horizontal(|ui| {
        ui.heading("Protocol Analyzer — Auditoria & Gerador de Pacotes CM / SM");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.button("Auditar Protocolo").clicked() {
                engine.spawn_background("PROTOCOL", "Auditoria de Protocolo CM / SM".into(), |eng, h| {
                    let rep = eng.run_protocol_audit(Some(&h))?;
                    Ok(format!(
                        "{} pacotes comparados (OK={}, divergentes={}, ausentes={})",
                        rep.total_compared, rep.matched_count, rep.mismatch_count, rep.missing_in_emulator_count
                    ))
                });
            }
        });
    });
    ui.add_space(6.0);

    // Interactive CM / SM Generator Card
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Gerador Funcional de Pacotes CM / SM (Java 25)").strong().size(13.5));
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.radio_value(&mut state.gen_is_cm, true, "Pacote CM (C->S)");
            ui.radio_value(&mut state.gen_is_cm, false, "Pacote SM (S->C)");
            ui.label("Classe:");
            ui.add(egui::TextEdit::singleline(&mut state.gen_class).desired_width(180.0));
            ui.label("Nativo:");
            ui.add(egui::TextEdit::singleline(&mut state.gen_native).desired_width(160.0));
            ui.label("Opcode:");
            ui.add(egui::TextEdit::singleline(&mut state.gen_opcode_hex).desired_width(80.0));
        });
        ui.horizontal(|ui| {
            ui.label("Campos (nome:tipo,...):");
            ui.add(
                egui::TextEdit::singleline(&mut state.gen_fields_csv)
                    .desired_width(360.0)
                    .hint_text("ex: targetId:int,flag:ubyte,name:string (deixe vazio p/ testar bloqueio sem evidência)"),
            );
            ui.label("SM Resposta:");
            ui.add(egui::TextEdit::singleline(&mut state.gen_sm_response).desired_width(150.0));
        });
        ui.horizontal(|ui| {
            ui.label("Evidência:");
            ui.add(egui::TextEdit::singleline(&mut state.gen_evidence).desired_width(420.0));
            if ui.button("Gerar & Enviar para Correction Center").clicked() {
                let op = parse_opcode(&state.gen_opcode_hex).unwrap_or(0);
                let fields = parse_fields_csv(&state.gen_fields_csv);
                let evidences = if state.gen_evidence.trim().is_empty() {
                    Vec::new()
                } else {
                    vec![EvidenceItem {
                        source: "Operador / Evidência Verificada".into(),
                        location: format!("opcode 0x{op:04X}"),
                        summary: state.gen_evidence.trim().to_string(),
                        confidence: ConfidenceLevel::Observed,
                    }]
                };
                let spec = PacketSpecInput {
                    class_name: state.gen_class.trim().to_string(),
                    native_name: state.gen_native.trim().to_string(),
                    opcode: op,
                    package_base: "com.aionemu.gameserver".into(),
                    valid_states: vec!["IN_GAME".into()],
                    fields,
                    service_call_hint: None,
                    response_sm_class: if state.gen_sm_response.trim().is_empty() {
                        None
                    } else {
                        Some(state.gen_sm_response.trim().to_string())
                    },
                    evidences,
                    confidence: ConfidenceLevel::Observed,
                };
                let is_cm = state.gen_is_cm;
                let _ = &on_navigate;
                engine.spawn_background(
                    "PROTOCOL",
                    format!("Gerar pacote {} (0x{:04X})", spec.class_name, spec.opcode),
                    move |eng, h| {
                        h.update("PacketGen", 0, 1, 0, 0, "Gerando classe Java 25 a partir de evidências...");
                        match eng.build_packet_proposal(&spec, is_cm) {
                            Ok(PacketGenerationOutcome::Generated(bundle)) => {
                                let msg = format!(
                                    "Gerado '{}' — registro: {}",
                                    bundle.relative_java_path,
                                    bundle.registration_line.trim()
                                );
                                if let Ok(mut st) = eng.state.write() {
                                    st.last_protocol_feedback = Some(msg.clone());
                                    st.open_correction_center_requested = true;
                                }
                                Ok(msg)
                            }
                            Ok(PacketGenerationOutcome::InsufficientEvidence {
                                missing_evidences,
                                investigation_steps,
                                ..
                            }) => {
                                let msg = format!(
                                    "Geração recusada por falta de evidências (não fabricamos código): {} | Próximos passos: {}",
                                    missing_evidences.join("; "),
                                    investigation_steps.join("; ")
                                );
                                if let Ok(mut st) = eng.state.write() {
                                    st.last_protocol_feedback = Some(msg.clone());
                                }
                                Ok(msg)
                            }
                            Err(e) => {
                                if let Ok(mut st) = eng.state.write() {
                                    st.last_protocol_feedback = Some(format!("Erro: {e}"));
                                }
                                Err(e)
                            }
                        }
                    },
                );
            }
        });
        let fb_opt = engine
            .state
            .read()
            .ok()
            .and_then(|s| s.last_protocol_feedback.clone())
            .or_else(|| state.gen_feedback.clone());
        if let Some(ref fb) = fb_opt {
            ui.label(egui::RichText::new(fb).size(11.5).color(theme::ACCENT_CYAN));
        }
    });

    ui.add_space(10.0);
    let report_opt = engine.state.read().ok().and_then(|s| s.protocol_report.clone());
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Clique em 'Auditar Protocolo' para cruzar Crypt.java, AionClientPacketFactory, ServerPacketsOpcodes, CSVs oficiais e Ghidra.");
        });
        return;
    };

    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                if rep.crypt_matches_profile { "CRYPT OK" } else { "CRYPT DIVERGENTE" },
                if rep.crypt_matches_profile { theme::STATUS_OK } else { theme::STATUS_ERR },
            );
            theme::badge(ui, &format!("Matched: {}", rep.matched_count), theme::STATUS_OK);
            theme::badge(ui, &format!("Mismatch: {}", rep.mismatch_count), theme::STATUS_ERR);
            theme::badge(ui, &format!("Ausentes: {}", rep.missing_in_emulator_count), theme::STATUS_WARN);
            ui.checkbox(&mut state.only_issues, "Somente divergências");
            ui.add(egui::TextEdit::singleline(&mut state.filter).hint_text("Filtrar pacote ou opcode..."));
        });
        ui.add_space(6.0);
        let q = state.filter.to_ascii_lowercase();
        egui::ScrollArea::vertical().max_height(340.0).show(ui, |ui| {
            for e in rep
                .entries
                .iter()
                .filter(|e| {
                    if state.only_issues && e.status == PacketComparisonStatus::Matched {
                        return false;
                    }
                    q.is_empty()
                        || e.class_name.to_ascii_lowercase().contains(&q)
                        || e.native_name.as_deref().unwrap_or("").to_ascii_lowercase().contains(&q)
                })
                .take(250)
            {
                let col = match e.status {
                    PacketComparisonStatus::Matched => theme::STATUS_OK,
                    PacketComparisonStatus::OpcodeMismatch => theme::STATUS_ERR,
                    PacketComparisonStatus::MissingInEmulator => theme::STATUS_WARN,
                    _ => theme::STATUS_INFO,
                };
                ui.horizontal_wrapped(|ui| {
                    theme::badge(ui, &e.direction, theme::ACCENT_SKY);
                    theme::badge(ui, &format!("{:?}", e.status), col);
                    ui.monospace(egui::RichText::new(&e.class_name).strong());
                    ui.monospace(
                        egui::RichText::new(format!(
                            "cli={:?} emu={:?} wire={:?} io=[{}]",
                            e.client_opcode.map(|v| format!("0x{v:04X}")),
                            e.emulator_opcode.map(|v| format!("0x{v:04X}")),
                            e.client_wire_opcode.map(|v| format!("0x{v:04X}")),
                            e.emulator_io_sequence.iter().take(6).cloned().collect::<Vec<_>>().join(",")
                        ))
                        .size(11.0)
                        .color(theme::TEXT_SECONDARY),
                    );
                });
            }
        });
    });
}

fn parse_opcode(s: &str) -> Option<u16> {
    let t = s.trim();
    if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u16::from_str_radix(h, 16).ok()
    } else {
        t.parse::<u16>().ok()
    }
}

fn parse_fields_csv(csv: &str) -> Vec<PacketFieldSpec> {
    let mut out = Vec::new();
    for item in csv.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let (name, ty_str) = item.split_once(':').unwrap_or((item, "int"));
        let ft = match ty_str.trim().to_ascii_lowercase().as_str() {
            "byte" | "c" => PacketFieldType::Byte,
            "ubyte" | "uc" => PacketFieldType::UnsignedByte,
            "short" | "h" => PacketFieldType::Short,
            "ushort" | "uh" => PacketFieldType::UnsignedShort,
            "long" | "q" => PacketFieldType::Long,
            "float" | "f" => PacketFieldType::Float,
            "double" | "df" => PacketFieldType::Double,
            "string" | "s" => PacketFieldType::String,
            _ => PacketFieldType::Int,
        };
        out.push(PacketFieldSpec {
            name: name.trim().to_string(),
            field_type: ft,
            condition: None,
            validation: None,
            description: format!("Campo '{name}' especificado por evidência"),
        });
    }
    out
}
