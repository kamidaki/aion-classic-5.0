use crate::theme;
use eg_core::{ConfidenceLevel, EvidenceItem};
use eg_engine::PlatformEngine;
use eg_protocol_engine::{
    PacketComparisonStatus, PacketFieldSpec, PacketFieldType, PacketGenerationOutcome,
    PacketSpecInput, ReconstructedPacketFlow,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProtocolSubTab {
    #[default]
    Flows,
    Generator,
}

pub struct ProtocolViewState {
    pub sub_tab: ProtocolSubTab,
    pub filter: String,
    pub dir_filter: String, // "" | "C->S" | "S->C"
    pub only_issues: bool,
    pub only_payload_mismatch: bool,
    pub selected_flow_id: Option<String>,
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
            sub_tab: ProtocolSubTab::Flows,
            filter: String::new(),
            dir_filter: String::new(),
            only_issues: false,
            only_payload_mismatch: false,
            selected_flow_id: None,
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
    layman_mode: bool,
    on_navigate: &mut Option<crate::NavSection>,
) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Fluxo Bidirecional de Pacotes & Protocolo")
                    .size(18.0)
                    .strong(),
            );
            let sub = if layman_mode {
                "Veja o caminho completo de cada comando do jogo: do Cliente até o Servidor, validações, serviços e resposta de volta."
            } else {
                "Reconstrução end-to-end C_* ↔ AionPacketHandlerFactory (wire) ↔ CM_*/SM_* AST (readImpl/writeImpl/runImpl) ↔ Services ↔ S_*."
            };
            ui.label(egui::RichText::new(sub).size(11.5).color(theme::TEXT_SECONDARY));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::primary_button(ui, "Auditar Protocolo & Fluxos").clicked() {
                engine.spawn_background(
                    "PROTOCOL",
                    "Reconstrução de Fluxos CM / SM".into(),
                    |eng, h| {
                        let rep = eng.run_protocol_audit(Some(&h))?;
                        Ok(format!(
                            "{} fluxos reconstruídos (OK={}, divergentes={}, payload_err={})",
                            rep.reconstructed_flows.len(),
                            rep.matched_count,
                            rep.mismatch_count,
                            rep.payload_mismatch_count
                        ))
                    },
                );
            }
        });
    });
    ui.add_space(6.0);

    // Sub-tabs
    ui.horizontal(|ui| {
        if ui
            .selectable_label(
                state.sub_tab == ProtocolSubTab::Flows,
                "Fluxos Reconstruídos (C ↔ CM ↔ Service ↔ SM ↔ S)",
            )
            .clicked()
        {
            state.sub_tab = ProtocolSubTab::Flows;
        }
        if ui
            .selectable_label(
                state.sub_tab == ProtocolSubTab::Generator,
                "Gerador de Pacotes CM / SM (Java 25)",
            )
            .clicked()
        {
            state.sub_tab = ProtocolSubTab::Generator;
        }
    });
    ui.add_space(6.0);

    if state.sub_tab == ProtocolSubTab::Generator {
        render_generator(ui, engine, state, on_navigate);
        return;
    }

    let report_opt = engine.state.read().ok().and_then(|s| s.protocol_report.clone());
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Aguardando reconstrução de fluxos pelo pipeline ou clique em 'Auditar Protocolo & Fluxos'.");
        });
        return;
    };

    // Summary Strip
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(
                ui,
                if rep.crypt_matches_profile { "CRYPT 5.0 OK" } else { "CRYPT DIVERGENTE" },
                if rep.crypt_matches_profile { theme::STATUS_OK } else { theme::STATUS_ERR },
            );
            theme::badge(ui, &format!("Sincronizados: {}", rep.matched_count), theme::STATUS_OK);
            theme::badge(ui, &format!("Divergências: {}", rep.mismatch_count), theme::STATUS_ERR);
            theme::badge(
                ui,
                &format!("Renomeados/Ativos: {}", rep.reassigned_or_renamed_count),
                theme::STATUS_WARN,
            );
            theme::badge(
                ui,
                &format!("Payload Incompatível: {}", rep.payload_mismatch_count),
                if rep.payload_mismatch_count > 0 { theme::STATUS_ERR } else { theme::STATUS_OK },
            );
            ui.separator();
            ui.checkbox(&mut state.only_issues, "Só divergências");
            ui.checkbox(&mut state.only_payload_mismatch, "Só payload incompatível");
            if ui.selectable_label(state.dir_filter.is_empty(), "Todos").clicked() {
                state.dir_filter.clear();
            }
            if ui.selectable_label(state.dir_filter == "C->S", "C->S").clicked() {
                state.dir_filter = "C->S".into();
            }
            if ui.selectable_label(state.dir_filter == "S->C", "S->C").clicked() {
                state.dir_filter = "S->C".into();
            }
            ui.add_sized(
                [190.0, 22.0],
                egui::TextEdit::singleline(&mut state.filter).hint_text("Filtrar pacote/opcode..."),
            );
        });
    });

    ui.add_space(8.0);
    let q = state.filter.to_ascii_lowercase();
    let filtered: Vec<&ReconstructedPacketFlow> = rep
        .reconstructed_flows
        .iter()
        .filter(|f| {
            if !state.dir_filter.is_empty() && f.direction != state.dir_filter {
                return false;
            }
            if state.only_issues && f.comparison_status == PacketComparisonStatus::Matched {
                return false;
            }
            if state.only_payload_mismatch && f.payload_compatible != Some(false) {
                return false;
            }
            q.is_empty()
                || f.server_class.to_ascii_lowercase().contains(&q)
                || f.client_native_name
                    .as_deref()
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .contains(&q)
                || f.logical_opcode
                    .map(|o| format!("0x{o:04x}").contains(&q))
                    .unwrap_or(false)
        })
        .collect();

    if state.selected_flow_id.is_none()
        || !filtered
            .iter()
            .any(|f| Some(f.flow_id.as_str()) == state.selected_flow_id.as_deref())
    {
        if let Some(best) = filtered
            .iter()
            .find(|f| !f.fields.is_empty() && (!f.services_called.is_empty() || !f.response_sm_packets.is_empty()))
            .or_else(|| filtered.first())
        {
            state.selected_flow_id = Some(best.flow_id.clone());
        }
    }

    let active_flow = state
        .selected_flow_id
        .as_deref()
        .and_then(|id| filtered.iter().find(|f| f.flow_id == id).copied())
        .or_else(|| filtered.first().copied());

    let avail_w = ui.available_width();
    let left_w = (avail_w * 0.36).clamp(300.0, 440.0);
    let right_w = (avail_w - left_w - 10.0).max(400.0);

    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(left_w, 520.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                theme::card_frame().show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!("Pacotes Mapeados ({})", filtered.len()))
                            .strong()
                            .size(13.5),
                    );
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("packet_flow_list")
                        .max_height(470.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for f in filtered.iter().take(300) {
                                let is_sel =
                                    state.selected_flow_id.as_deref() == Some(f.flow_id.as_str());
                                let status_col = match f.comparison_status {
                                    PacketComparisonStatus::Matched => theme::STATUS_OK,
                                    PacketComparisonStatus::OpcodeMismatch => theme::STATUS_ERR,
                                    PacketComparisonStatus::MissingInEmulator => theme::STATUS_WARN,
                                    _ => theme::STATUS_INFO,
                                };
                                let resp = egui::Frame::new()
                                    .fill(if is_sel {
                                        egui::Color32::from_rgb(19, 34, 58)
                                    } else {
                                        theme::BG_CANVAS
                                    })
                                    .stroke(egui::Stroke::new(
                                        if is_sel { 1.2 } else { 1.0 },
                                        if is_sel {
                                            theme::ACCENT_CYAN
                                        } else {
                                            theme::BORDER_SUBTLE
                                        },
                                    ))
                                    .corner_radius(egui::CornerRadius::same(7))
                                    .inner_margin(egui::Margin::same(8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal_wrapped(|ui| {
                                            theme::badge(ui, &f.direction, theme::ACCENT_SKY);
                                            if let Some(op) = f.logical_opcode {
                                                ui.monospace(
                                                    egui::RichText::new(format!("0x{op:04X}"))
                                                        .size(11.0)
                                                        .color(status_col),
                                                );
                                            }
                                            ui.monospace(
                                                egui::RichText::new(&f.server_class)
                                                    .size(11.5)
                                                    .strong(),
                                            );
                                        });
                                        ui.horizontal_wrapped(|ui| {
                                            if let Some(ref nat) = f.client_native_name {
                                                ui.label(
                                                    egui::RichText::new(nat)
                                                        .size(10.5)
                                                        .color(theme::TEXT_MUTED),
                                                );
                                            }
                                            ui.label(
                                                egui::RichText::new(format!("{} campos", f.fields.len()))
                                                    .size(10.5)
                                                    .color(theme::TEXT_SECONDARY),
                                            );
                                            if f.payload_compatible == Some(false) {
                                                theme::badge(ui, "PAYLOAD ERR", theme::STATUS_ERR);
                                            }
                                        });
                                    })
                                    .response
                                    .interact(egui::Sense::click());
                                if resp.clicked() {
                                    state.selected_flow_id = Some(f.flow_id.clone());
                                }
                                ui.add_space(4.0);
                            }
                        });
                });
            },
        );

        ui.add_space(8.0);

        ui.allocate_ui_with_layout(
            egui::vec2(right_w, 520.0),
            egui::Layout::top_down(egui::Align::LEFT),
            |ui| {
                theme::card_frame().show(ui, |ui| {
                    let Some(flow) = active_flow else {
                        ui.label("Selecione um pacote à esquerda para inspecionar o fluxo completo.");
                        return;
                    };

                    ui.horizontal_wrapped(|ui| {
                        theme::badge(ui, &flow.direction, theme::ACCENT_CYAN);
                        ui.label(
                            egui::RichText::new(&flow.server_class)
                                .size(15.5)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        if let Some(ref nat) = flow.client_native_name {
                            theme::badge(ui, nat, theme::ACCENT_SKY);
                        }
                        if let Some(op) = flow.logical_opcode {
                            theme::badge(
                                ui,
                                &format!(
                                    "Logical 0x{op:04X} | Wire {}",
                                    flow.wire_opcode
                                        .map(|w| format!("0x{w:04X}"))
                                        .unwrap_or_else(|| "—".into())
                                ),
                                theme::STATUS_INFO,
                            );
                        }
                    });
                    ui.add_space(6.0);

                    // Layman flow summary
                    egui::Frame::new()
                        .fill(theme::BG_CANVAS)
                        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(if layman_mode {
                                    "Resumo do Fluxo no Jogo:"
                                } else {
                                    "Fluxo Bidirecional Reconstruído:"
                                })
                                .size(11.5)
                                .strong()
                                .color(theme::ACCENT_CYAN),
                            );
                            ui.label(egui::RichText::new(&flow.layman_summary).size(12.2));
                        });

                    ui.add_space(8.0);
                    // 4-Box Horizontal Pipeline Diagram: Cliente -> Dispatcher -> Campos IO -> Serviços/SM
                    ui.columns(4, |cols| {
                        flow_box(
                            &mut cols[0],
                            "1. Cliente / Binário",
                            &format!(
                                "{}\nPCAP: {:?} ({}x)",
                                flow.client_native_name.as_deref().unwrap_or("—"),
                                flow.pcap_payload_range,
                                flow.pcap_occurrences
                            ),
                            theme::ACCENT_SKY,
                        );
                        flow_box(
                            &mut cols[1],
                            "2. Dispatcher & Estados",
                            &format!(
                                "Estados: {}\nStatus: {:?}",
                                if flow.states.is_empty() {
                                    "Server->Client".into()
                                } else {
                                    flow.states.join(", ")
                                },
                                flow.comparison_status
                            ),
                            theme::ACCENT_CYAN,
                        );
                        flow_box(
                            &mut cols[2],
                            "3. Serialização AST",
                            &format!(
                                "{} chamadas IO\nMin {}B | Max {:?}B\nHelper={}",
                                flow.fields.len(),
                                flow.min_fixed_bytes,
                                flow.max_fixed_bytes,
                                flow.delegates_io_helper
                            ),
                            match flow.payload_compatible {
                                Some(true) => theme::STATUS_OK,
                                Some(false) => theme::STATUS_ERR,
                                None => theme::STATUS_WARN,
                            },
                        );
                        let downstream = if flow.direction == "C->S" {
                            format!(
                                "Serviços: {}\nRespostas SM: {}",
                                if flow.services_called.is_empty() {
                                    "—".into()
                                } else {
                                    flow.services_called.iter().take(2).cloned().collect::<Vec<_>>().join(", ")
                                },
                                if flow.response_sm_packets.is_empty() {
                                    "—".into()
                                } else {
                                    flow.response_sm_packets.iter().take(2).cloned().collect::<Vec<_>>().join(", ")
                                }
                            )
                        } else {
                            format!(
                                "Enviado por ({}):\n{}",
                                flow.sm_callers.len(),
                                if flow.sm_callers.is_empty() {
                                    "—".into()
                                } else {
                                    flow.sm_callers.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
                                }
                            )
                        };
                        flow_box(&mut cols[3], "4. Serviços & Respostas", &downstream, theme::STATUS_OK);
                    });

                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(&flow.payload_note)
                            .size(11.2)
                            .color(match flow.payload_compatible {
                                Some(true) => theme::STATUS_OK,
                                Some(false) => theme::STATUS_ERR,
                                None => theme::TEXT_SECONDARY,
                            }),
                    );

                    if let Some(ref packed) = flow.client_packed_note {
                        ui.label(
                            egui::RichText::new(format!("Nota do Cliente: {packed}"))
                                .size(10.8)
                                .color(theme::STATUS_WARN),
                        );
                    }

                    ui.add_space(6.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "Campos & Ordem de Serialização ({} operações em {})",
                            flow.fields.len(),
                            flow.server_path.as_deref().unwrap_or(&flow.server_class)
                        ))
                        .strong()
                        .size(12.2),
                    );
                    theme::code_frame().show(ui, |ui| {
                        egui::ScrollArea::vertical()
                            .id_salt("packet_fields_scroll")
                            .max_height(185.0)
                            .show(ui, |ui| {
                                if flow.fields.is_empty() {
                                    ui.label(
                                        egui::RichText::new("Nenhuma chamada read*/write* direta neste método.")
                                            .color(theme::TEXT_MUTED),
                                    );
                                } else {
                                    for (i, fld) in flow.fields.iter().enumerate() {
                                        let flags = match (fld.in_loop, fld.in_branch) {
                                            (true, true) => " [LOOP + COND]",
                                            (true, false) => " [LOOP]",
                                            (false, true) => " [COND]",
                                            (false, false) => "",
                                        };
                                        let bytes_s = fld
                                            .fixed_bytes
                                            .map(|b| format!("{b}B"))
                                            .unwrap_or_else(|| "var".into());
                                        ui.monospace(
                                            egui::RichText::new(format!(
                                                "{:>2}. L{:<4} {:<8} {:<26} ({}){}",
                                                i + 1,
                                                fld.line,
                                                fld.method,
                                                fld.field_hint,
                                                bytes_s,
                                                flags
                                            ))
                                            .size(11.0)
                                            .color(if fld.in_loop || fld.in_branch {
                                                theme::STATUS_WARN
                                            } else {
                                                theme::TEXT_PRIMARY
                                            }),
                                        );
                                    }
                                }
                                if let Some(ref pseudo) = flow.client_ghidra_pseudocode {
                                    ui.separator();
                                    ui.label(
                                        egui::RichText::new("Pseudocódigo C (Ghidra DecompInterface):")
                                            .strong()
                                            .color(theme::ACCENT_CYAN),
                                    );
                                    ui.monospace(egui::RichText::new(pseudo).size(10.5));
                                }
                            });
                    });
                });
            },
        );
    });
}

fn flow_box(ui: &mut egui::Ui, title: &str, body: &str, accent: egui::Color32) {
    egui::Frame::new()
        .fill(theme::BG_CANVAS)
        .stroke(egui::Stroke::new(1.0, accent))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new(title).size(11.0).strong().color(accent));
            ui.add_space(3.0);
            ui.label(egui::RichText::new(body).size(10.8).color(theme::TEXT_PRIMARY));
        });
}

fn render_generator(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut ProtocolViewState,
    on_navigate: &mut Option<crate::NavSection>,
) {
    theme::card_frame().show(ui, |ui| {
        ui.label(
            egui::RichText::new("Gerador Funcional de Pacotes CM / SM (Java 25 — AionPacketHandlerFactory)")
                .strong()
                .size(14.0),
        );
        ui.add_space(6.0);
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
                    .hint_text("ex: targetId:int,flag:ubyte,name:string"),
            );
            ui.label("SM Resposta:");
            ui.add(egui::TextEdit::singleline(&mut state.gen_sm_response).desired_width(150.0));
        });
        ui.horizontal(|ui| {
            ui.label("Evidência:");
            ui.add(egui::TextEdit::singleline(&mut state.gen_evidence).desired_width(420.0));
            if theme::primary_button(ui, "Gerar & Abrir no DIFF").clicked() {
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
                                }
                                Ok(msg)
                            }
                            Ok(PacketGenerationOutcome::InsufficientEvidence {
                                missing_evidences,
                                ..
                            }) => {
                                let msg = format!(
                                    "Geração recusada por falta de evidências: {}",
                                    missing_evidences.join("; ")
                                );
                                if let Ok(mut st) = eng.state.write() {
                                    st.last_protocol_feedback = Some(msg.clone());
                                }
                                Ok(msg)
                            }
                            Err(e) => Err(e),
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
