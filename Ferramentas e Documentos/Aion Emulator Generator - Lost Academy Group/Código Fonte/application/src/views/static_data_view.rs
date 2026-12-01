use crate::theme;
use eg_engine::PlatformEngine;
use eg_static_data_engine::{
    DomainCategory, EpistemicClassification, InstanceAuditRecord, QuestAuditRecord,
    QuestHandlerKind, StaticDataDomainAudit,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StaticDataSelection {
    OverviewAndTerrain,
    QuestInspector,
    InstanceInspector,
    DependencyGraph,
    Domain(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestInspectorTab {
    StaticData,
    Npcs,
    Items,
    Rewards,
    Conditions,
    Steps,
    JavaHandler,
    GhidraEvidence,
    Dependencies,
    Diff,
    History,
}

impl QuestInspectorTab {
    const ALL: [Self; 11] = [
        Self::StaticData,
        Self::Npcs,
        Self::Items,
        Self::Rewards,
        Self::Conditions,
        Self::Steps,
        Self::JavaHandler,
        Self::GhidraEvidence,
        Self::Dependencies,
        Self::Diff,
        Self::History,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::StaticData => "Dados Estáticos",
            Self::Npcs => "NPCs",
            Self::Items => "Itens",
            Self::Rewards => "Recompensas",
            Self::Conditions => "Condições",
            Self::Steps => "Etapas",
            Self::JavaHandler => "Handler Java",
            Self::GhidraEvidence => "Evidências DLL/Ghidra",
            Self::Dependencies => "Dependências",
            Self::Diff => "Diff",
            Self::History => "Histórico",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstanceInspectorTab {
    StaticData,
    SpawnsAndBosses,
    PortalsAndExits,
    CooltimeAndConditions,
    JavaHandler,
    GhidraEvidence,
    Diff,
}

impl InstanceInspectorTab {
    const ALL: [Self; 7] = [
        Self::StaticData,
        Self::SpawnsAndBosses,
        Self::PortalsAndExits,
        Self::CooltimeAndConditions,
        Self::JavaHandler,
        Self::GhidraEvidence,
        Self::Diff,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::StaticData => "Dados Estáticos",
            Self::SpawnsAndBosses => "Spawns & Bosses",
            Self::PortalsAndExits => "Portais & Saídas",
            Self::CooltimeAndConditions => "Condições & Cooltime",
            Self::JavaHandler => "Handler Java",
            Self::GhidraEvidence => "Evidências DLL/Ghidra",
            Self::Diff => "Diff",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestFilter {
    All,
    MissingInServer,
    NoHandler,
    IncompleteOrDuplicate,
    Divergent,
    SurplusInServer,
    WithDllEvidence,
}

#[derive(Debug, Clone)]
pub enum PendingDestructiveConfirm {
    RemoveSurplusDomain {
        domain: String,
        display_name: String,
        ids: Vec<u64>,
    },
    RemoveSurplusQuest {
        quest_id: u32,
        title: String,
    },
}

pub struct StaticDataViewState {
    pub selection: StaticDataSelection,
    pub quest_search: String,
    pub quest_filter: QuestFilter,
    pub selected_quest_id: Option<u32>,
    pub quest_tab: QuestInspectorTab,
    pub instance_search: String,
    pub instance_only_issues: bool,
    pub selected_instance_id: Option<u32>,
    pub instance_tab: InstanceInspectorTab,
    pub domain_search: String,
    pub run_ghidra_on_index: bool,
    pub pending_confirm: Option<PendingDestructiveConfirm>,
}

impl Default for StaticDataViewState {
    fn default() -> Self {
        Self {
            selection: StaticDataSelection::OverviewAndTerrain,
            quest_search: String::new(),
            quest_filter: QuestFilter::All,
            selected_quest_id: None,
            quest_tab: QuestInspectorTab::StaticData,
            instance_search: String::new(),
            instance_only_issues: false,
            selected_instance_id: None,
            instance_tab: InstanceInspectorTab::StaticData,
            domain_search: String::new(),
            run_ghidra_on_index: false,
            pending_confirm: None,
        }
    }
}

pub fn render(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    state: &mut StaticDataViewState,
    layman_mode: bool,
) {
    // Top Header (title + action buttons cleanly separated from subtitle to prevent overlap)
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new("Auditoria Granular por Domínio • Quests • Instances • Dependências")
                .size(17.5)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::primary_button(ui, "Auditar 30 Domínios + Quests + Instances").clicked() {
                engine.spawn_background(
                    "STATIC_DATA",
                    "Auditoria Granular v3 (30 Domínios + Quests + Instances)".into(),
                    |eng, h| {
                        let rep = eng.run_static_data_audit(Some(&h))?;
                        let q_cnt = rep
                            .quest_audit
                            .as_ref()
                            .map(|q| q.total_client_quests)
                            .unwrap_or(0);
                        let i_cnt = rep
                            .instance_audit
                            .as_ref()
                            .map(|i| i.total_instances_found)
                            .unwrap_or(0);
                        Ok(format!(
                            "{}/{} domínios | {} ausentes | {} divergentes | {} quests | {} instances",
                            rep.domains_mapped,
                            rep.total_domains,
                            rep.total_missing_in_server,
                            rep.total_divergent_records,
                            q_cnt,
                            i_cnt
                        ))
                    },
                );
            }
            if ui
                .button("Indexar ScriptDLL64 + RE")
                .on_hover_text("Extrai classes MSVC RTTI/VTable de ScriptDLL64.dll e persiste evidências no SQLite.")
                .clicked()
            {
                let with_ghidra = state.run_ghidra_on_index;
                engine.spawn_background(
                    "REVERSE_ENGINEERING",
                    "Indexação Persistente RE (ScriptDLL64 + Ghidra)".into(),
                    move |eng, h| {
                        let rep = eng.run_re_evidence_indexing(with_ghidra, Some(&h))?;
                        Ok(format!(
                            "{} DLLs | {} classes RTTI | {} Quest IDs | {} evidências persistidas",
                            rep.dlls_inspected,
                            rep.total_rtti_classes,
                            rep.distinct_quest_ids_indexed,
                            rep.total_evidence_rows_persisted
                        ))
                    },
                );
            }
            ui.checkbox(&mut state.run_ghidra_on_index, "+Ghidra");
        });
    });
    let sub = if layman_mode {
        "Inspeciona separadamente cada domínio do jogo (Itens, NPCs, Quests, Instances, Teleports, Lojas...), mostra exatamente o que falta ou diverge e aplica correções seguras apenas no emulador gerado."
    } else {
        "30 domínios DATA/ <-> static_data/ (override *_europe.xml) • Diff multi-atributo • Auditoria individual de Quests & Instances enriquecida por ScriptDLL64.dll/Ghidra • Grafo de Dependências • Z-Height land_map.h32."
    };
    ui.label(egui::RichText::new(sub).size(11.3).color(theme::TEXT_SECONDARY));

    ui.add_space(6.0);

    // Protection & Action Feedback Banner
    let (report_opt, re_opt, feedback_opt) = engine
        .state
        .read()
        .ok()
        .map(|s| {
            (
                s.static_data_report.clone(),
                s.re_index_report.clone(),
                s.last_domain_action_feedback.clone(),
            )
        })
        .unwrap_or((None, None, None));

    theme::accent_card_frame(theme::STATUS_OK).show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            theme::badge(ui, "PROTEÇÃO ATIVA", theme::STATUS_OK);
            ui.label(
                egui::RichText::new(
                    "Pastas originais (Emulador - Produto Final / Código Fonte - Emulador) são estritamente somente-leitura. Todas as ações gravam exclusivamente em Produto Compilado/runtime/generated.",
                )
                .size(11.0)
                .color(theme::TEXT_SECONDARY),
            );
            if let Some(ref re) = re_opt {
                theme::badge(
                    ui,
                    &format!(
                        "RE SQLite: {} RTTI | {} Quest IDs | {} Inst. Prefixos",
                        re.total_rtti_classes,
                        re.distinct_quest_ids_indexed,
                        re.distinct_instance_prefixes_indexed
                    ),
                    theme::ACCENT_CYAN,
                );
            }
        });
    });

    if let Some((ok, msg)) = feedback_opt {
        ui.add_space(4.0);
        theme::accent_card_frame(if ok { theme::STATUS_OK } else { theme::STATUS_WARN }).show(
            ui,
            |ui| {
                ui.horizontal_wrapped(|ui| {
                    theme::badge(
                        ui,
                        if ok { "AÇÃO CONCLUÍDA" } else { "AVISO" },
                        if ok { theme::STATUS_OK } else { theme::STATUS_WARN },
                    );
                    ui.label(egui::RichText::new(msg).size(11.5));
                });
            },
        );
    }

    // Confirmation modal for destructive actions (Section 9)
    render_confirmation_modal(ui.ctx(), engine, state);

    ui.add_space(8.0);
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Nenhuma auditoria v3 carregada ainda. Clique em 'Auditar 30 Domínios + Quests + Instances' acima (ou execute a Etapa 6 do Pipeline).");
        });
        return;
    };

    // Split workspace: Left Domain Navigation Rail + Right Detail Area
    ui.horizontal_top(|ui| {
        // LEFT NAVIGATION RAIL (255px)
        ui.vertical(|ui| {
            ui.set_width(255.0);
            theme::card_frame().show(ui, |ui| {
                ui.label(
                    egui::RichText::new("NAVEGAÇÃO POR DOMÍNIO")
                        .size(10.5)
                        .strong()
                        .color(theme::TEXT_MUTED),
                );
                ui.add_space(4.0);
                ui.add(
                    egui::TextEdit::singleline(&mut state.domain_search)
                        .hint_text("Filtrar domínio...")
                        .desired_width(228.0),
                );
                ui.add_space(6.0);

                egui::ScrollArea::vertical()
                    .id_salt("domain_nav_rail")
                    .max_height(560.0)
                    .show(ui, |ui| {
                        // Top 4 specialized workspaces
                        let z_cnt = rep.spawn_terrain.as_ref().map(|t| t.anomalies.len()).unwrap_or(0);
                        nav_item(
                            ui,
                            &mut state.selection,
                            StaticDataSelection::OverviewAndTerrain,
                            "Visão Geral & Terreno Z",
                            if z_cnt > 0 { Some((format!("{z_cnt} Z"), theme::STATUS_WARN)) } else { Some(("OK".into(), theme::STATUS_OK)) },
                        );

                        let q_badge = rep.quest_audit.as_ref().map(|qa| {
                            let issues = qa.missing_in_server_count + qa.quests_missing_handler;
                            (
                                format!("{} Q", qa.total_client_quests),
                                if issues > 0 { theme::STATUS_WARN } else { theme::STATUS_OK },
                            )
                        });
                        nav_item(
                            ui,
                            &mut state.selection,
                            StaticDataSelection::QuestInspector,
                            "Inspetor de Quests (11 abas)",
                            q_badge,
                        );

                        let i_badge = rep.instance_audit.as_ref().map(|ia| {
                            (
                                format!("{} I", ia.total_instances_found),
                                if ia.instances_missing_handler > 0 {
                                    theme::STATUS_WARN
                                } else {
                                    theme::STATUS_OK
                                },
                            )
                        });
                        nav_item(
                            ui,
                            &mut state.selection,
                            StaticDataSelection::InstanceInspector,
                            "Inspetor de Instances (7 abas)",
                            i_badge,
                        );

                        let dg_badge = rep.dependency_graph.as_ref().map(|dg| {
                            (
                                format!("{} quebr.", dg.broken_references.len()),
                                if dg.broken_references.is_empty() {
                                    theme::STATUS_OK
                                } else {
                                    theme::STATUS_ERR
                                },
                            )
                        });
                        nav_item(
                            ui,
                            &mut state.selection,
                            StaticDataSelection::DependencyGraph,
                            "Grafo de Dependências",
                            dg_badge,
                        );

                        ui.separator();

                        let needle = state.domain_search.trim().to_ascii_lowercase();
                        for cat in [
                            DomainCategory::Core,
                            DomainCategory::World,
                            DomainCategory::EconomyAndUi,
                            DomainCategory::Quests,
                            DomainCategory::Instances,
                            DomainCategory::ClassicSystems,
                        ] {
                            let matching: Vec<&StaticDataDomainAudit> = rep
                                .domains
                                .iter()
                                .filter(|d| {
                                    d.category == cat
                                        && (needle.is_empty()
                                            || d.domain.to_ascii_lowercase().contains(&needle)
                                            || d.display_name.to_ascii_lowercase().contains(&needle))
                                })
                                .collect();
                            if matching.is_empty() {
                                continue;
                            }
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(cat.label_pt())
                                    .size(10.0)
                                    .strong()
                                    .color(theme::ACCENT_CYAN),
                            );
                            for dom in matching {
                                let col = if dom.divergent_records_count > 0 || dom.missing_in_server_count > 0 {
                                    theme::STATUS_WARN
                                } else if dom.coverage_percent >= 95.0 {
                                    theme::STATUS_OK
                                } else {
                                    theme::STATUS_ERR
                                };
                                let label_badge = if dom.divergent_records_count > 0 {
                                    format!("{} div", dom.divergent_records_count)
                                } else if dom.missing_in_server_count > 0 {
                                    format!("-{}", dom.missing_in_server_count)
                                } else {
                                    format!("{:.0}%", dom.coverage_percent)
                                };
                                nav_item(
                                    ui,
                                    &mut state.selection,
                                    StaticDataSelection::Domain(dom.domain.clone()),
                                    if dom.display_name.is_empty() {
                                        &dom.domain
                                    } else {
                                        &dom.display_name
                                    },
                                    Some((label_badge, col)),
                                );
                            }
                        }
                    });
            });
        });

        ui.add_space(10.0);

        // RIGHT DETAIL PANE
        ui.vertical(|ui| {
            ui.set_min_width(ui.available_width().max(520.0));
            match state.selection.clone() {
                StaticDataSelection::OverviewAndTerrain => {
                    render_overview_and_terrain(ui, &rep, state);
                }
                StaticDataSelection::QuestInspector => {
                    render_quest_inspector(ui, engine, &rep, state, layman_mode);
                }
                StaticDataSelection::InstanceInspector => {
                    render_instance_inspector(ui, engine, &rep, state, layman_mode);
                }
                StaticDataSelection::DependencyGraph => {
                    render_dependency_graph(ui, engine, &rep);
                }
                StaticDataSelection::Domain(dom_key) => {
                    if let Some(dom) = rep.domains.iter().find(|d| d.domain == dom_key) {
                        render_domain_detail(ui, engine, dom, state);
                    } else {
                        ui.label("Domínio não encontrado no relatório atual.");
                    }
                }
            }
        });
    });
}

fn nav_item(
    ui: &mut egui::Ui,
    current: &mut StaticDataSelection,
    target: StaticDataSelection,
    label: &str,
    badge: Option<(String, egui::Color32)>,
) {
    let selected = *current == target;
    let fill = if selected {
        egui::Color32::from_rgba_unmultiplied(34, 211, 238, 28)
    } else {
        egui::Color32::TRANSPARENT
    };
    let stroke = if selected {
        egui::Stroke::new(1.0, theme::ACCENT_CYAN)
    } else {
        egui::Stroke::NONE
    };
    let resp = egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(6, 4))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(label)
                        .size(11.3)
                        .color(if selected {
                            theme::TEXT_PRIMARY
                        } else {
                            theme::TEXT_SECONDARY
                        }),
                );
                if let Some((btxt, bcol)) = badge {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        theme::badge(ui, &btxt, bcol);
                    });
                }
            });
        })
        .response
        .interact(egui::Sense::click());
    if resp.clicked() {
        *current = target;
    }
}

fn render_overview_and_terrain(
    ui: &mut egui::Ui,
    rep: &eg_static_data_engine::StaticDataAuditReport,
    state: &mut StaticDataViewState,
) {
    // Summary KPI Grid
    ui.columns(5, |cols| {
        kpi_box(
            &mut cols[0],
            "Domínios Mapeados",
            &format!("{}/{}", rep.domains_mapped, rep.total_domains),
            theme::ACCENT_CYAN,
        );
        kpi_box(
            &mut cols[1],
            "IDs Ausentes (Client -> Emu)",
            &rep.total_missing_in_server.to_string(),
            if rep.total_missing_in_server == 0 { theme::STATUS_OK } else { theme::STATUS_WARN },
        );
        kpi_box(
            &mut cols[2],
            "Registros Divergentes",
            &format!("{} ({} diffs)", rep.total_divergent_records, rep.total_property_diffs),
            if rep.total_divergent_records == 0 { theme::STATUS_OK } else { theme::STATUS_WARN },
        );
        let broken = rep
            .dependency_graph
            .as_ref()
            .map(|g| g.broken_references.len())
            .unwrap_or(0);
        kpi_box(
            &mut cols[3],
            "Refs Quebradas",
            &broken.to_string(),
            if broken == 0 { theme::STATUS_OK } else { theme::STATUS_ERR },
        );
        kpi_box(
            &mut cols[4],
            "Excedentes no Servidor",
            &rep.total_server_only_custom.to_string(),
            theme::ACCENT_SKY,
        );
    });

    ui.add_space(8.0);

    // Quick summary cards for Quests & Instances
    ui.columns(2, |cols| {
        if let Some(ref qa) = rep.quest_audit {
            theme::card_frame().show(&mut cols[0], |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Auditoria Individual de Quests").strong().size(13.0));
                    if ui.small_button("Abrir Inspetor ->").clicked() {
                        state.selection = StaticDataSelection::QuestInspector;
                    }
                });
                ui.monospace(format!(
                    "Client={} | Server={} | Match={} | Faltantes={} | Excedentes={}",
                    qa.total_client_quests,
                    qa.total_server_quests,
                    qa.matched_quests,
                    qa.missing_in_server_count,
                    qa.surplus_in_server_count
                ));
                ui.monospace(format!(
                    "Java={} | XML={} | Sem Handler={} | Incompletos={} | Duplicados={} | DLL RTTI={}",
                    qa.quests_with_java_handler,
                    qa.quests_with_xml_handler,
                    qa.quests_missing_handler,
                    qa.quests_incomplete_handler,
                    qa.quests_duplicate_handler,
                    qa.quests_with_dll_evidence
                ));
            });
        }
        if let Some(ref ia) = rep.instance_audit {
            theme::card_frame().show(&mut cols[1], |ui| {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("Auditoria Individual de Instances").strong().size(13.0));
                    if ui.small_button("Abrir Inspetor ->").clicked() {
                        state.selection = StaticDataSelection::InstanceInspector;
                    }
                });
                ui.monospace(format!(
                    "Total={} | Com Handler={} | Sem Handler={} | Incompletos={}",
                    ia.total_instances_found,
                    ia.instances_with_handler,
                    ia.instances_missing_handler,
                    ia.instances_incomplete_handler
                ));
                ui.monospace(format!(
                    "Evidência ScriptDLL64={} | Cooltime Divergente={}",
                    ia.instances_with_dll_evidence, ia.instances_with_divergent_cooltime
                ));
            });
        }
    });

    ui.add_space(8.0);

    // Terrain Z-height card
    if let Some(ref terrain) = rep.spawn_terrain {
        theme::accent_card_frame(theme::ACCENT_CYAN).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Auditoria de Altura Z-Height (land_map.h32 ↔ Spawns NPCs)")
                        .strong()
                        .size(13.0),
                );
                theme::badge(ui, &format!("Mapas: {}", terrain.maps_loaded), theme::ACCENT_CYAN);
                theme::badge(ui, &format!("Spots: {}", terrain.spots_checked), theme::STATUS_OK);
                theme::badge(
                    ui,
                    &format!("Anomalias: {}", terrain.anomalies.len()),
                    if terrain.anomalies.is_empty() { theme::STATUS_OK } else { theme::STATUS_WARN },
                );
            });
            for n in &terrain.notes {
                ui.label(egui::RichText::new(n).size(10.8).color(theme::TEXT_SECONDARY));
            }
            if !terrain.anomalies.is_empty() {
                ui.add_space(4.0);
                theme::code_frame().show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(150.0).show(ui, |ui| {
                        for a in terrain.anomalies.iter().take(40) {
                            ui.monospace(
                                egui::RichText::new(format!(
                                    "{}:L{} | map={} ({}) npc={} | emuZ={:.2} vs terrainZ={:.2} ({:+.2}m)",
                                    a.xml_relative_path,
                                    a.line_number,
                                    a.map_id,
                                    a.map_name,
                                    a.npc_id,
                                    a.emulator_z,
                                    a.client_terrain_z,
                                    a.delta_z
                                ))
                                .size(10.5),
                            );
                        }
                    });
                });
            }
        });
    }

    ui.add_space(8.0);

    // Compact table of all 30 domains
    theme::card_frame().show(ui, |ui| {
        ui.label(egui::RichText::new("Resumo dos 30 Domínios Auditados (clique para inspecionar)").strong());
        ui.add_space(4.0);
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for d in &rep.domains {
                ui.horizontal(|ui| {
                    if ui
                        .small_button(if d.display_name.is_empty() {
                            &d.domain
                        } else {
                            &d.display_name
                        })
                        .clicked()
                    {
                        state.selection = StaticDataSelection::Domain(d.domain.clone());
                    }
                    theme::badge(
                        ui,
                        &format!("{:.1}%", d.coverage_percent),
                        if d.coverage_percent >= 95.0 {
                            theme::STATUS_OK
                        } else if d.coverage_percent >= 70.0 {
                            theme::STATUS_WARN
                        } else {
                            theme::STATUS_ERR
                        },
                    );
                    ui.monospace(
                        egui::RichText::new(format!(
                            "C={} | S={} | Match={} | Aus={} | Div={} ({} diffs) | Dup={} | Ext={}",
                            d.client_record_count,
                            d.server_record_count,
                            d.matched_ids,
                            d.missing_in_server_count,
                            d.divergent_records_count,
                            d.total_property_diffs,
                            d.duplicate_ids.len(),
                            d.server_only_custom_count
                        ))
                        .size(10.8),
                    );
                });
            }
        });
    });
}

fn render_domain_detail(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    dom: &StaticDataDomainAudit,
    state: &mut StaticDataViewState,
) {
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(format!(
                    "{} ({})",
                    if dom.display_name.is_empty() {
                        &dom.domain
                    } else {
                        &dom.display_name
                    },
                    dom.domain
                ))
                .size(16.0)
                .strong()
                .color(theme::ACCENT_CYAN),
            );
            theme::badge(ui, dom.category.label_pt(), theme::ACCENT_SKY);
            theme::badge(
                ui,
                &format!("Cobertura {:.1}%", dom.coverage_percent),
                if dom.coverage_percent >= 95.0 {
                    theme::STATUS_OK
                } else if dom.coverage_percent >= 70.0 {
                    theme::STATUS_WARN
                } else {
                    theme::STATUS_ERR
                },
            );
        });
        ui.monospace(
            egui::RichText::new(format!(
                "Cliente: {}  ↔  Servidor: {} ({})",
                dom.client_source_found.as_deref().unwrap_or("não encontrado"),
                dom.server_target_path,
                dom.server_java_holder
            ))
            .size(10.8)
            .color(theme::TEXT_MUTED),
        );

        ui.add_space(6.0);
        ui.columns(6, |cols| {
            kpi_box(&mut cols[0], "Cliente", &dom.client_record_count.to_string(), theme::ACCENT_CYAN);
            kpi_box(&mut cols[1], "Emulador", &dom.server_record_count.to_string(), theme::ACCENT_SKY);
            kpi_box(&mut cols[2], "Compatíveis", &dom.matched_ids.to_string(), theme::STATUS_OK);
            kpi_box(
                &mut cols[3],
                "Ausentes",
                &dom.missing_in_server_count.to_string(),
                if dom.missing_in_server_count == 0 { theme::STATUS_OK } else { theme::STATUS_WARN },
            );
            kpi_box(
                &mut cols[4],
                "Divergentes",
                &format!("{} ({})", dom.divergent_records_count, dom.total_property_diffs),
                if dom.divergent_records_count == 0 { theme::STATUS_OK } else { theme::STATUS_WARN },
            );
            kpi_box(
                &mut cols[5],
                "Duplic./Exced.",
                &format!("{} / {}", dom.duplicate_ids.len(), dom.server_only_custom_count),
                if dom.duplicate_ids.is_empty() { theme::TEXT_SECONDARY } else { theme::STATUS_ERR },
            );
        });

        // Contextual Action Buttons (Section 9)
        if !dom.contextual_actions.is_empty() {
            ui.add_space(8.0);
            ui.label(egui::RichText::new("Ações Contextuais (aplicam apenas em runtime/generated):").strong().size(11.5));
            ui.horizontal_wrapped(|ui| {
                for act in &dom.contextual_actions {
                    let btn = if act.destructive {
                        ui.add(
                            egui::Button::new(egui::RichText::new(&act.label).color(theme::STATUS_ERR))
                                .stroke(egui::Stroke::new(1.0, theme::STATUS_ERR)),
                        )
                    } else {
                        theme::primary_button(ui, &act.label)
                    };
                    if btn.on_hover_text(&act.description).clicked() {
                        if act.action_id == "add_missing:items" {
                            engine.spawn_background(
                                "STATIC_DATA",
                                "Adicionar itens faltantes em runtime/generated".into(),
                                |eng, _| {
                                    let res = eng.apply_domain_add_missing_items(Some(250))?;
                                    Ok(format!("{} itens inseridos (idempotente)", res.records_added))
                                },
                            );
                        } else if let Some(dname) = act.action_id.strip_prefix("fix_divergent:") {
                            let d = dname.to_string();
                            engine.spawn_background(
                                "STATIC_DATA",
                                format!("Sincronizar definições de '{d}' em runtime/generated"),
                                move |eng, _| {
                                    let res = eng.apply_domain_fix_divergent(&d, None)?;
                                    Ok(format!("{} registros sincronizados", res.records_updated))
                                },
                            );
                        } else if let Some(dname) = act.action_id.strip_prefix("remove_surplus:") {
                            state.pending_confirm = Some(PendingDestructiveConfirm::RemoveSurplusDomain {
                                domain: dname.to_string(),
                                display_name: dom.display_name.clone(),
                                ids: dom.sample_server_only_ids.clone(),
                            });
                        }
                    }
                }
            });
        }
    });

    ui.add_space(8.0);

    // Property-level Multi-Attribute Diff Table (Section 3.2)
    if !dom.sample_divergent_records.is_empty() {
        theme::card_frame().show(ui, |ui| {
            ui.label(
                egui::RichText::new(format!(
                    "Divergências de Atributos ({} registros divergentes, {} diffs — exibindo até 120)",
                    dom.divergent_records_count, dom.total_property_diffs
                ))
                .strong(),
            );
            ui.add_space(4.0);
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                egui::Grid::new(format!("prop_diff_{}", dom.domain))
                    .striped(true)
                    .num_columns(6)
                    .spacing([10.0, 4.0])
                    .show(ui, |ui| {
                        for hdr in ["ID", "Nome", "Propriedade", "Cliente", "Emulador", "Nota"] {
                            ui.label(egui::RichText::new(hdr).strong().size(11.0).color(theme::ACCENT_CYAN));
                        }
                        ui.end_row();
                        for rec in &dom.sample_divergent_records {
                            for d in &rec.diffs {
                                ui.monospace(rec.id.to_string());
                                ui.label(egui::RichText::new(truncate(&rec.name, 26)).size(11.0));
                                ui.monospace(egui::RichText::new(&d.property).color(theme::STATUS_WARN));
                                ui.monospace(egui::RichText::new(&d.client_value).color(theme::STATUS_OK));
                                ui.monospace(egui::RichText::new(&d.emulator_value).color(theme::STATUS_ERR));
                                ui.label(egui::RichText::new(&d.semantic_note).size(10.5).color(theme::TEXT_SECONDARY));
                                ui.end_row();
                            }
                        }
                    });
            });
        });
        ui.add_space(8.0);
    }

    // Missing / Surplus / Duplicate IDs + Recommendations + Notes
    ui.columns(2, |cols| {
        theme::card_frame().show(&mut cols[0], |ui| {
            ui.label(egui::RichText::new("Amostra de IDs Ausentes no Emulador").strong());
            if dom.sample_missing_ids.is_empty() {
                ui.label(egui::RichText::new("Nenhum ID ausente.").color(theme::STATUS_OK));
            } else {
                ui.monospace(
                    dom.sample_missing_ids
                        .iter()
                        .take(30)
                        .map(|id| id.to_string())
                        .collect::<Vec<_>>()
                        .join(", "),
                );
            }
            ui.add_space(6.0);
            ui.label(egui::RichText::new("IDs Duplicados no Emulador").strong());
            if dom.duplicate_ids.is_empty() {
                ui.label(egui::RichText::new("Zero duplicados.").color(theme::STATUS_OK));
            } else {
                ui.monospace(
                    egui::RichText::new(
                        dom.duplicate_ids
                            .iter()
                            .take(20)
                            .map(|id| id.to_string())
                            .collect::<Vec<_>>()
                            .join(", "),
                    )
                    .color(theme::STATUS_ERR),
                );
            }
        });
        theme::card_frame().show(&mut cols[1], |ui| {
            ui.label(egui::RichText::new("Recomendações & Regras do Domínio").strong());
            for r in &dom.recommendations {
                ui.label(egui::RichText::new(format!("• {r}")).size(11.0));
            }
            for n in &dom.notes {
                ui.label(egui::RichText::new(format!("ℹ {n}")).size(10.5).color(theme::TEXT_SECONDARY));
            }
            ui.add_space(6.0);
            ui.label(egui::RichText::new("Histórico de Operações neste Domínio").strong());
            let hist = engine.recent_domain_actions(Some(&dom.domain), 5);
            if hist.is_empty() {
                ui.label(egui::RichText::new("Nenhuma mutação aplicada ainda.").size(10.5).color(theme::TEXT_MUTED));
            } else {
                for h in hist {
                    ui.monospace(
                        egui::RichText::new(format!(
                            "[{}] {} ({} reg.) - {}",
                            h.status, h.action, h.records_affected, h.created_at.format("%H:%M:%S")
                        ))
                        .size(10.2),
                    );
                }
            }
        });
    });
}

fn render_quest_inspector(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    rep: &eg_static_data_engine::StaticDataAuditReport,
    state: &mut StaticDataViewState,
    _layman_mode: bool,
) {
    let Some(ref qa) = rep.quest_audit else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Auditoria individual de Quests indisponível. Execute 'Auditar 30 Domínios + Quests + Instances'.");
        });
        return;
    };

    // Quest KPI strip
    ui.columns(6, |cols| {
        kpi_box(&mut cols[0], "Quests Client", &qa.total_client_quests.to_string(), theme::ACCENT_CYAN);
        kpi_box(&mut cols[1], "Quests Server", &qa.total_server_quests.to_string(), theme::ACCENT_SKY);
        kpi_box(
            &mut cols[2],
            "Ausentes Server",
            &qa.missing_in_server_count.to_string(),
            if qa.missing_in_server_count == 0 { theme::STATUS_OK } else { theme::STATUS_WARN },
        );
        kpi_box(
            &mut cols[3],
            "Sem Handler",
            &qa.quests_missing_handler.to_string(),
            if qa.quests_missing_handler == 0 { theme::STATUS_OK } else { theme::STATUS_WARN },
        );
        kpi_box(
            &mut cols[4],
            "Dup./Incomp.",
            &format!("{}/{}", qa.quests_duplicate_handler, qa.quests_incomplete_handler),
            if qa.quests_duplicate_handler == 0 { theme::STATUS_OK } else { theme::STATUS_ERR },
        );
        kpi_box(&mut cols[5], "Evid. ScriptDLL64", &qa.quests_with_dll_evidence.to_string(), theme::STATUS_OK);
    });
    ui.add_space(6.0);

    // Filter bar
    theme::card_frame().show(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.quest_search)
                    .hint_text("Buscar Quest ID ou nome...")
                    .desired_width(210.0),
            );
            for (flt, lbl) in [
                (QuestFilter::All, "Todas"),
                (QuestFilter::MissingInServer, "Ausentes no Server"),
                (QuestFilter::NoHandler, "Sem Handler"),
                (QuestFilter::IncompleteOrDuplicate, "Incompl./Dup."),
                (QuestFilter::Divergent, "Divergentes"),
                (QuestFilter::SurplusInServer, "Excedentes"),
                (QuestFilter::WithDllEvidence, "Com ScriptDLL64"),
            ] {
                if ui.selectable_label(state.quest_filter == flt, lbl).clicked() {
                    state.quest_filter = flt;
                }
            }
        });
    });

    ui.add_space(6.0);
    let needle = state.quest_search.trim().to_ascii_lowercase();
    let filtered: Vec<&QuestAuditRecord> = qa
        .records
        .iter()
        .filter(|q| {
            let matches_filter = match state.quest_filter {
                QuestFilter::All => true,
                QuestFilter::MissingInServer => q.exists_in_client && !q.exists_in_static_data,
                QuestFilter::NoHandler => matches!(q.handler_kind, QuestHandlerKind::None),
                QuestFilter::IncompleteOrDuplicate => {
                    !q.handler_is_complete || matches!(q.handler_kind, QuestHandlerKind::BothDuplicate(_))
                }
                QuestFilter::Divergent => !q.property_diffs.is_empty(),
                QuestFilter::SurplusInServer => !q.exists_in_client && q.exists_in_static_data,
                QuestFilter::WithDllEvidence => !q.re_evidence.is_empty(),
            };
            if !matches_filter {
                return false;
            }
            if needle.is_empty() {
                return true;
            }
            q.quest_id.to_string().contains(&needle)
                || q.name_en.to_ascii_lowercase().contains(&needle)
                || q.name_pt.to_ascii_lowercase().contains(&needle)
                || q.quest_zone.to_ascii_lowercase().contains(&needle)
        })
        .collect();

    if state.selected_quest_id.is_none() {
        state.selected_quest_id = filtered.first().map(|q| q.quest_id);
    }

    ui.horizontal_top(|ui| {
        // Quest list (left 265px vertical column)
        ui.vertical(|ui| {
            ui.set_width(265.0);
            theme::card_frame().show(ui, |ui| {
                ui.set_width(245.0);
                ui.label(
                    egui::RichText::new(format!("Quests ({} exibidas / {} filtradas)", filtered.len().min(120), filtered.len()))
                        .size(11.0)
                        .strong(),
                );
                egui::ScrollArea::vertical()
                    .id_salt("quest_list_scroll")
                    .max_height(420.0)
                    .show(ui, |ui| {
                        for q in filtered.iter().take(120) {
                            let sel = state.selected_quest_id == Some(q.quest_id);
                            let status_tag = if !q.exists_in_static_data {
                                "AUSENTE"
                            } else if !q.exists_in_client {
                                "EXCED."
                            } else if matches!(q.handler_kind, QuestHandlerKind::BothDuplicate(_)) {
                                "DUP"
                            } else if matches!(q.handler_kind, QuestHandlerKind::None) {
                                "NO-HND"
                            } else if !q.property_diffs.is_empty() {
                                "DIFF"
                            } else {
                                "OK"
                            };
                            let display_name = latin_safe_quest_label(q);
                            let line = format!("[{}] {} - {}", status_tag, q.quest_id, truncate(&display_name, 22));
                            if ui.selectable_label(sel, line).clicked() {
                                state.selected_quest_id = Some(q.quest_id);
                            }
                        }
                    });
            });
        });

        ui.add_space(8.0);

        // Selected Quest 11-tab Inspector (right)
        ui.vertical(|ui| {
            ui.set_min_width(ui.available_width().max(380.0));
            let selected = state
                .selected_quest_id
                .and_then(|id| qa.records.iter().find(|q| q.quest_id == id));
            let Some(q) = selected else {
                theme::card_frame().show(ui, |ui| {
                    ui.label("Selecione uma quest na lista ao lado para inspecionar.");
                });
                return;
            };
            let title = latin_safe_quest_label(q);

            theme::card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Quest #{} — {}", q.quest_id, title))
                            .size(15.0)
                            .strong()
                            .color(theme::ACCENT_CYAN),
                    );
                    theme::badge(ui, q.epistemic_status.label_pt(), epistemic_color(q.epistemic_status));
                    theme::badge(ui, &q.handler_kind.label(), theme::ACCENT_SKY);
                    if !q.re_evidence.is_empty() {
                        theme::badge(ui, &format!("DLL: {}", q.re_evidence.len()), theme::STATUS_OK);
                    }
                });

                // Contextual Quest Action Buttons (Section 9.1)
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let qid = q.quest_id;
                    if !q.exists_in_static_data {
                        if theme::primary_button(ui, "Criar missão completa (XML + Java + javac)").clicked() {
                            engine.spawn_background(
                                "QUEST_RECON",
                                format!("Criar Quest {qid} em runtime/generated"),
                                move |eng, _| {
                                    let out = eng.apply_create_complete_quest(qid)?;
                                    Ok(format!("Quest {qid} criada | javac={}", out.compile_message))
                                },
                            );
                        }
                    } else if q.exists_in_client {
                        if theme::primary_button(ui, "Corrigir missão completa (runtime/generated)").clicked() {
                            engine.spawn_background(
                                "QUEST_RECON",
                                format!("Corrigir Quest {qid} em runtime/generated"),
                                move |eng, _| {
                                    let out = eng.apply_fix_existing_quest(qid)?;
                                    Ok(format!("Quest {qid} corrigida | javac={}", out.compile_message))
                                },
                            );
                        }
                    }
                    if !q.exists_in_client && q.exists_in_static_data {
                        let btn = ui.add(
                            egui::Button::new(
                                egui::RichText::new("Remover missão inexistente no client")
                                    .color(theme::STATUS_ERR),
                            )
                            .stroke(egui::Stroke::new(1.0, theme::STATUS_ERR)),
                        );
                        if btn.clicked() {
                            state.pending_confirm = Some(PendingDestructiveConfirm::RemoveSurplusQuest {
                                quest_id: qid,
                                title: title.clone(),
                            });
                        }
                    }
                });

                ui.add_space(6.0);
                // 11 Tabs (Section 9.1)
                ui.horizontal_wrapped(|ui| {
                    for tab in QuestInspectorTab::ALL {
                        if ui.selectable_label(state.quest_tab == tab, tab.label()).clicked() {
                            state.quest_tab = tab;
                        }
                    }
                });
                ui.separator();

                match state.quest_tab {
                    QuestInspectorTab::StaticData => {
                        ui.monospace(format!("Nome EN: {} | Nome PT: {} | Zona: {}", q.name_en, q.name_pt, q.quest_zone));
                        ui.monospace(format!(
                            "Client={} | StaticData={} | MinLevel: C={:?} S={:?} | Race={} | Category={}",
                            q.exists_in_client, q.exists_in_static_data, q.minlevel_client, q.minlevel_server, q.race_permitted, q.category
                        ));
                        ui.monospace(format!(
                            "MaxRepeat: Client={:?} Server={:?}",
                            q.max_repeat_client, q.max_repeat_server
                        ));
                    }
                    QuestInspectorTab::Npcs => {
                        ui.monospace(format!("Start NPCs        : {:?}", q.start_npc_ids));
                        ui.monospace(format!("Intermediate NPCs : {:?}", q.intermediate_npc_ids));
                        ui.monospace(format!("End NPCs          : {:?}", q.end_npc_ids));
                        ui.monospace(format!("Kill Targets      : {:?}", q.kill_targets));
                    }
                    QuestInspectorTab::Items => {
                        ui.monospace(format!("Collect Items: {:?}", q.collect_items));
                        ui.monospace(format!("Work Items   : {:?}", q.work_items));
                        ui.monospace(format!("Quest Drops  : {:?}", q.drop_entries));
                    }
                    QuestInspectorTab::Rewards => {
                        ui.monospace(format!("Reward Exp   : Client={} | Server={}", q.reward_exp_client, q.reward_exp_server));
                        ui.monospace(format!("Reward Gold  : Client={} | Server={}", q.reward_gold_client, q.reward_gold_server));
                        ui.monospace(format!("Reward Items : {:?}", q.reward_items));
                        ui.monospace(format!("Selectable   : {:?}", q.selectable_reward_items));
                    }
                    QuestInspectorTab::Conditions => {
                        ui.monospace(format!("Pré-requisitos (Finished Quests): {:?}", q.prereq_quest_ids));
                        ui.monospace(format!("Próximas Quests (Chain)         : {:?}", q.next_quest_ids));
                        ui.monospace(format!("Classes Permitidas              : {:?}", q.class_permitted));
                    }
                    QuestInspectorTab::Steps => {
                        ui.monospace(format!("Etapas setpro detectadas (HTML/Dialogs): {:?}", q.setpro_steps));
                        ui.monospace(format!("Páginas de Diálogo: {:?}", q.dialog_pages));
                        if q.setpro_steps.is_empty() {
                            ui.label(egui::RichText::new("Sem etapas explícitas em dialogs/setpro; reconstrução baseada nos campos de quest.xml + CSVs.").size(11.0).color(theme::TEXT_SECONDARY));
                        }
                    }
                    QuestInspectorTab::JavaHandler => {
                        ui.monospace(format!("Tipo Handler : {}", q.handler_kind.label()));
                        ui.monospace(format!("Caminho      : {}", q.handler_path.as_deref().unwrap_or("(nenhum)")));
                        ui.monospace(format!("Completo     : {}", q.handler_is_complete));
                        for iss in &q.handler_issues {
                            ui.label(egui::RichText::new(format!("⚠ {iss}")).color(theme::STATUS_WARN));
                        }
                    }
                    QuestInspectorTab::GhidraEvidence => {
                        if q.re_evidence.is_empty() {
                            ui.label(egui::RichText::new("Nenhuma classe QNSQUEST_ID_<id> indexada para esta quest (execute 'Indexar ScriptDLL64 + RE' ou esta quest é puramente data-driven em XML).").color(theme::TEXT_SECONDARY));
                        } else {
                            for ev in &q.re_evidence {
                                ui.monospace(ev);
                            }
                        }
                    }
                    QuestInspectorTab::Dependencies => {
                        if q.missing_dependencies.is_empty() {
                            ui.label(egui::RichText::new("Todas as dependências de NPC/Item referenciadas existem no servidor.").color(theme::STATUS_OK));
                        } else {
                            for dep in &q.missing_dependencies {
                                ui.label(egui::RichText::new(format!("✗ {dep}")).color(theme::STATUS_ERR));
                            }
                        }
                    }
                    QuestInspectorTab::Diff => {
                        if q.property_diffs.is_empty() {
                            ui.label(egui::RichText::new("Sem divergências de atributos estáticos.").color(theme::STATUS_OK));
                        } else {
                            for d in &q.property_diffs {
                                ui.monospace(format!(
                                    "{}: Cliente='{}' vs Emulador='{}' [{}] ({})",
                                    d.property, d.client_value, d.emulator_value, d.severity, d.semantic_note
                                ));
                            }
                        }
                    }
                    QuestInspectorTab::History => {
                        let hist = engine.recent_domain_actions(Some("quests"), 10);
                        if hist.is_empty() {
                            ui.label(egui::RichText::new("Nenhuma reconstrução de quest registrada ainda.").color(theme::TEXT_MUTED));
                        } else {
                            for h in hist {
                                ui.monospace(format!(
                                    "[{}] {} ({}) - {}",
                                    h.status, h.action, h.records_affected, h.created_at.format("%Y-%m-%d %H:%M:%S")
                                ));
                            }
                        }
                    }
                }
            });
        });
    });
}

fn render_instance_inspector(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    rep: &eg_static_data_engine::StaticDataAuditReport,
    state: &mut StaticDataViewState,
    _layman_mode: bool,
) {
    let Some(ref ia) = rep.instance_audit else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Auditoria de Instances indisponível. Execute 'Auditar 30 Domínios + Quests + Instances'.");
        });
        return;
    };

    ui.columns(5, |cols| {
        kpi_box(&mut cols[0], "Instances", &ia.total_instances_found.to_string(), theme::ACCENT_CYAN);
        kpi_box(&mut cols[1], "Com Handler", &ia.instances_with_handler.to_string(), theme::STATUS_OK);
        kpi_box(
            &mut cols[2],
            "Sem Handler",
            &ia.instances_missing_handler.to_string(),
            if ia.instances_missing_handler == 0 { theme::STATUS_OK } else { theme::STATUS_WARN },
        );
        kpi_box(
            &mut cols[3],
            "Incompletos",
            &ia.instances_incomplete_handler.to_string(),
            if ia.instances_incomplete_handler == 0 { theme::STATUS_OK } else { theme::STATUS_ERR },
        );
        kpi_box(&mut cols[4], "ScriptDLL64", &ia.instances_with_dll_evidence.to_string(), theme::STATUS_OK);
    });
    ui.add_space(6.0);

    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut state.instance_search)
                    .hint_text("Buscar Map ID ou nome de instance...")
                    .desired_width(240.0),
            );
            ui.checkbox(&mut state.instance_only_issues, "Somente sem handler / com divergências");
        });
    });
    ui.add_space(6.0);

    let needle = state.instance_search.trim().to_ascii_lowercase();
    let filtered: Vec<&InstanceAuditRecord> = ia
        .records
        .iter()
        .filter(|i| {
            if state.instance_only_issues
                && i.handler_exists
                && i.handler_is_complete
                && i.property_diffs.is_empty()
            {
                return false;
            }
            if needle.is_empty() {
                return true;
            }
            i.map_id.to_string().contains(&needle)
                || i.name_en.to_ascii_lowercase().contains(&needle)
                || i.cname.to_ascii_lowercase().contains(&needle)
        })
        .collect();

    if state.selected_instance_id.is_none() {
        state.selected_instance_id = filtered.first().map(|i| i.map_id);
    }

    ui.horizontal_top(|ui| {
        ui.vertical(|ui| {
            ui.set_width(265.0);
            theme::card_frame().show(ui, |ui| {
                ui.set_width(245.0);
                ui.label(egui::RichText::new(format!("Instances ({})", filtered.len())).strong().size(11.0));
                egui::ScrollArea::vertical()
                    .id_salt("inst_list_scroll")
                    .max_height(420.0)
                    .show(ui, |ui| {
                        for inst in &filtered {
                            let sel = state.selected_instance_id == Some(inst.map_id);
                            let tag = if !inst.handler_exists {
                                "NO-HND"
                            } else if !inst.handler_is_complete {
                                "INCOMP"
                            } else if !inst.property_diffs.is_empty() {
                                "DIFF"
                            } else {
                                "OK"
                            };
                            let label = format!("[{}] {} - {}", tag, inst.map_id, truncate(&inst.name_en, 20));
                            if ui.selectable_label(sel, label).clicked() {
                                state.selected_instance_id = Some(inst.map_id);
                            }
                        }
                    });
            });
        });

        ui.add_space(8.0);

        ui.vertical(|ui| {
            ui.set_min_width(ui.available_width().max(380.0));
            let selected = state
                .selected_instance_id
                .and_then(|id| ia.records.iter().find(|i| i.map_id == id));
            let Some(inst) = selected else {
                theme::card_frame().show(ui, |ui| {
                    ui.label("Selecione uma instance para inspecionar.");
                });
                return;
            };

            theme::card_frame().show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(format!("Instance #{} — {} ({})", inst.map_id, inst.name_en, inst.cname))
                            .size(15.0)
                            .strong()
                            .color(theme::ACCENT_CYAN),
                    );
                    theme::badge(ui, inst.epistemic_status.label_pt(), epistemic_color(inst.epistemic_status));
                    if !inst.re_dll_classes.is_empty() {
                        theme::badge(ui, &format!("ScriptDLL64: {}", inst.re_dll_classes.len()), theme::STATUS_OK);
                    }
                });

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    let mid = inst.map_id;
                    let btn_label = if inst.handler_exists {
                        "Corrigir comportamento da instance (runtime/generated)"
                    } else {
                        "Criar handler de instance (@InstanceID + javac)"
                    };
                    if theme::primary_button(ui, btn_label).clicked() {
                        engine.spawn_background(
                            "INSTANCE_RECON",
                            format!("Reconstruir Instance {mid} em runtime/generated"),
                            move |eng, _| {
                                let out = eng.apply_create_or_fix_instance(mid)?;
                                Ok(format!(
                                    "Instance {mid}: {} | javac={}",
                                    out.handler_written.as_deref().unwrap_or("-"),
                                    out.compile_message
                                ))
                            },
                        );
                    }
                });

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for tab in InstanceInspectorTab::ALL {
                        if ui.selectable_label(state.instance_tab == tab, tab.label()).clicked() {
                            state.instance_tab = tab;
                        }
                    }
                });
                ui.separator();

                match state.instance_tab {
                    InstanceInspectorTab::StaticData => {
                        ui.monospace(format!("Map ID={} | CName={} | WorldSize={} | CooltimeID={:?} | SyncID={:?}", inst.map_id, inst.cname, inst.world_size, inst.cooltime_id, inst.sync_id));
                        ui.monospace(format!(
                            "Spawns={} | Bosses={} | Baús={} | Portas Estáticas={:?}",
                            inst.spawn_npc_count, inst.boss_npc_ids.len(), inst.chest_npc_ids.len(), inst.door_static_ids
                        ));
                    }
                    InstanceInspectorTab::SpawnsAndBosses => {
                        ui.monospace(format!("Total NPC Spawns: {}", inst.spawn_npc_count));
                        ui.monospace(format!("Boss NPC IDs    : {:?}", inst.boss_npc_ids));
                        ui.monospace(format!("Baús/Chests IDs : {:?}", inst.chest_npc_ids));
                    }
                    InstanceInspectorTab::PortalsAndExits => {
                        ui.monospace(format!("Portal Entry NPCs: {:?}", inst.entry_portal_npcs));
                        ui.monospace(format!("Exit Maps        : {:?}", inst.exit_maps));
                    }
                    InstanceInspectorTab::CooltimeAndConditions => {
                        ui.monospace(format!(
                            "Tipo={} | Cooldown (min): Client={:?} | Server={:?} | Entradas: C={:?} S={:?}",
                            inst.cooltime_type, inst.cooldown_minutes_client, inst.cooldown_minutes_server, inst.max_entries_client, inst.max_entries_server
                        ));
                        ui.monospace(format!(
                            "Max Jogadores (E/A): {:?}/{:?} | Min Level (E/A): {:?}/{:?}",
                            inst.max_players_elyos, inst.max_players_asmo, inst.min_level_elyos, inst.min_level_asmo
                        ));
                    }
                    InstanceInspectorTab::JavaHandler => {
                        ui.monospace(format!("Handler Existe: {}", inst.handler_exists));
                        ui.monospace(format!("Classe        : {}", inst.handler_class_name.as_deref().unwrap_or("(nenhuma)")));
                        ui.monospace(format!("Caminho       : {}", inst.handler_path.as_deref().unwrap_or("-")));
                        ui.monospace(format!("Construtor (WorldMapInstance) válido: {}", inst.handler_has_valid_ctor));
                        ui.monospace(format!("Hooks: {:?}", inst.handler_hooks));
                        for iss in &inst.handler_issues {
                            ui.label(egui::RichText::new(format!("⚠ {iss}")).color(theme::STATUS_WARN));
                        }
                    }
                    InstanceInspectorTab::GhidraEvidence => {
                        ui.monospace(format!("Comportamentos detectados: {:?}", inst.re_behaviors_detected));
                        if inst.re_dll_classes.is_empty() {
                            ui.label(egui::RichText::new("Nenhuma classe ScriptDLL64 indexada para este cname.").color(theme::TEXT_SECONDARY));
                        } else {
                            egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                                for c in inst.re_dll_classes.iter().take(60) {
                                    ui.monospace(c);
                                }
                            });
                        }
                    }
                    InstanceInspectorTab::Diff => {
                        if inst.property_diffs.is_empty() {
                            ui.label(egui::RichText::new("Sem divergências de cooltime/atributos.").color(theme::STATUS_OK));
                        } else {
                            for d in &inst.property_diffs {
                                ui.monospace(format!(
                                    "{}: Cliente='{}' vs Emulador='{}' ({})",
                                    d.property, d.client_value, d.emulator_value, d.semantic_note
                                ));
                            }
                        }
                    }
                }
            });
        });
    });
}

fn render_dependency_graph(
    ui: &mut egui::Ui,
    engine: &PlatformEngine,
    rep: &eg_static_data_engine::StaticDataAuditReport,
) {
    let Some(ref dg) = rep.dependency_graph else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Grafo de Dependências ainda não gerado.");
        });
        return;
    };

    theme::card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new("Grafo Centralizado de Dependências Entre Domínios").size(15.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::primary_button(ui, "Revalidar Dependências").clicked() {
                    engine.spawn_background(
                        "STATIC_DATA",
                        "Revalidar Grafo de Dependências".into(),
                        |eng, h| {
                            let r = eng.run_static_data_audit(Some(&h))?;
                            let br = r.dependency_graph.as_ref().map(|g| g.broken_references.len()).unwrap_or(0);
                            Ok(format!("Dependências revalidadas: {br} referências quebradas"))
                        },
                    );
                }
            });
        });
        ui.add_space(6.0);
        ui.columns(4, |cols| {
            kpi_box(&mut cols[0], "Nós Indexados", &dg.total_nodes.to_string(), theme::ACCENT_CYAN);
            kpi_box(&mut cols[1], "Arestas (Rel.)", &dg.total_edges.to_string(), theme::ACCENT_SKY);
            kpi_box(
                &mut cols[2],
                "Refs Quebradas",
                &dg.broken_references.len().to_string(),
                if dg.broken_references.is_empty() { theme::STATUS_OK } else { theme::STATUS_ERR },
            );
            kpi_box(
                &mut cols[3],
                "IDs Duplicados",
                &dg.duplicate_ids.len().to_string(),
                if dg.duplicate_ids.is_empty() { theme::STATUS_OK } else { theme::STATUS_WARN },
            );
        });
    });

    ui.add_space(8.0);

    theme::card_frame().show(ui, |ui| {
        ui.label(
            egui::RichText::new(format!(
                "Referências Cruzadas Quebradas ({} — exibindo até 100)",
                dg.broken_references.len()
            ))
            .strong(),
        );
        if dg.broken_references.is_empty() {
            ui.label(egui::RichText::new("Nenhuma referência quebrada detectada!").color(theme::STATUS_OK));
        } else {
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for br in dg.broken_references.iter().take(100) {
                    ui.monospace(
                        egui::RichText::new(format!(
                            "[{}] {:?}:{} --({:?})--> {:?}:{} ausente (origem: {})",
                            br.severity, br.from.kind, br.from.id, br.edge_kind, br.missing_target.kind, br.missing_target.id, br.source_file
                        ))
                        .size(10.6),
                    );
                }
            });
        }
    });
}

fn render_confirmation_modal(
    ctx: &egui::Context,
    engine: &PlatformEngine,
    state: &mut StaticDataViewState,
) {
    let Some(pending) = state.pending_confirm.clone() else {
        return;
    };
    let mut open = true;
    egui::Window::new("Confirmação de Remoção Controlada (runtime/generated)")
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .open(&mut open)
        .show(ctx, |ui| {
            match &pending {
                PendingDestructiveConfirm::RemoveSurplusDomain {
                    domain,
                    display_name,
                    ids,
                } => {
                    ui.label(format!(
                        "Confirma a remoção controlada de até {} registro(s) excedente(s) do domínio '{}' exclusivamente em Produto Compilado/runtime/generated?",
                        ids.len(),
                        display_name
                    ));
                    ui.monospace(format!(
                        "IDs (amostra): {}",
                        ids.iter().take(15).map(|i| i.to_string()).collect::<Vec<_>>().join(", ")
                    ));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Confirmar Remoção").clicked() {
                            let d = domain.clone();
                            let ids_c = ids.clone();
                            engine.spawn_background(
                                "STATIC_DATA",
                                format!("Remover excedentes de '{d}'"),
                                move |eng, _| {
                                    let res = eng.apply_domain_remove_surplus(&d, &ids_c)?;
                                    Ok(format!("{} registros removidos em runtime/generated", res.records_removed))
                                },
                            );
                            state.pending_confirm = None;
                        }
                        if ui.button("Cancelar").clicked() {
                            state.pending_confirm = None;
                        }
                    });
                }
                PendingDestructiveConfirm::RemoveSurplusQuest { quest_id, title } => {
                    ui.label(format!(
                        "Confirma a remoção da Quest #{quest_id} ({title}) exclusivamente de Produto Compilado/runtime/generated (quest_data.xml + quest_script_data + handler Java + poda de pré-requisitos órfãos)?"
                    ));
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Confirmar Remoção da Quest").clicked() {
                            let qid = *quest_id;
                            engine.spawn_background(
                                "QUEST_RECON",
                                format!("Remover Quest excedente {qid}"),
                                move |eng, _| {
                                    let r = eng.apply_remove_surplus_quests(&[qid])?;
                                    Ok(format!(
                                        "Quest {qid} removida ({} xml, {} prereqs podados)",
                                        r.quest_data_removed, r.dangling_prereqs_pruned
                                    ))
                                },
                            );
                            state.pending_confirm = None;
                        }
                        if ui.button("Cancelar").clicked() {
                            state.pending_confirm = None;
                        }
                    });
                }
            }
        });
    if !open {
        state.pending_confirm = None;
    }
}

fn kpi_box(ui: &mut egui::Ui, title: &str, value: &str, color: egui::Color32) {
    theme::card_frame().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(egui::RichText::new(title).size(10.0).color(theme::TEXT_MUTED));
        ui.label(egui::RichText::new(value).size(14.5).strong().color(color));
    });
}

fn epistemic_color(e: EpistemicClassification) -> egui::Color32 {
    match e {
        EpistemicClassification::DirectEvidence => theme::STATUS_OK,
        EpistemicClassification::MultipleIndirectEvidences => theme::ACCENT_CYAN,
        EpistemicClassification::PartiallyReconstructed => theme::STATUS_WARN,
        EpistemicClassification::Inferred => theme::ACCENT_SKY,
        EpistemicClassification::Unidentified => theme::STATUS_ERR,
    }
}

fn latin_safe_quest_label(q: &QuestAuditRecord) -> String {
    let is_latin = |s: &str| {
        !s.trim().is_empty()
            && s.chars()
                .all(|c| c.is_ascii() || ('\u{00C0}'..='\u{017F}').contains(&c))
    };
    if is_latin(&q.name_en) {
        q.name_en.clone()
    } else if is_latin(&q.name_pt) {
        q.name_pt.clone()
    } else if !q.quest_zone.trim().is_empty() {
        format!("Quest {} ({})", q.quest_id, q.quest_zone)
    } else {
        format!("Quest {}", q.quest_id)
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max.saturating_sub(1)).collect::<String>())
    }
}
