use crate::theme;
use eg_engine::PlatformEngine;

pub fn render(ui: &mut egui::Ui, engine: &PlatformEngine, layman_mode: bool) {
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new("Dados Estáticos & Terreno Z-Height dos NPCs")
                    .size(18.0)
                    .strong(),
            );
            let sub = if layman_mode {
                "Compara os catálogos de itens, NPCs, skills e quests do cliente contra o servidor, e verifica NPCs possivelmente enterrados abaixo do terreno."
            } else {
                "Mapeamento semântico DATA/ (PAK/BXML) ↔ static_data/ + comparador CryEngine land_map.h32 (column-major 2-triângulos) vs spawns/Npcs/*.xml."
            };
            ui.label(egui::RichText::new(sub).size(11.5).color(theme::TEXT_SECONDARY));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::primary_button(ui, "Auditar Static Data & Z-Height").clicked() {
                engine.spawn_background(
                    "STATIC_DATA",
                    "Auditoria Static Data & Terreno Z-Height".into(),
                    |eng, h| {
                        let rep = eng.run_static_data_audit(Some(&h))?;
                        let z_cnt = rep
                            .spawn_terrain
                            .as_ref()
                            .map(|t| t.anomalies.len())
                            .unwrap_or(0);
                        Ok(format!(
                            "{}/{} domínios mapeados | {} IDs ausentes | {} anomalias Z prováveis",
                            rep.domains_mapped,
                            rep.total_domains,
                            rep.total_missing_in_server,
                            z_cnt
                        ))
                    },
                );
            }
        });
    });
    ui.add_space(8.0);

    let report_opt = engine.state.read().ok().and_then(|s| s.static_data_report.clone());
    let Some(rep) = report_opt else {
        theme::card_frame().show(ui, |ui| {
            ui.label("Aguardando etapa 6 do pipeline ou clique em 'Auditar Static Data & Z-Height'.");
        });
        return;
    };

    // Terrain Z-height summary card!
    if let Some(ref terrain) = rep.spawn_terrain {
        theme::accent_card_frame(theme::ACCENT_CYAN).show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new("Auditoria de Altura (Z-Height): Terreno Cliente (land_map.h32) ↔ Spawns NPCs")
                        .strong()
                        .size(13.5),
                );
                theme::badge(ui, &format!("Mapas: {}", terrain.maps_loaded), theme::ACCENT_CYAN);
                theme::badge(ui, &format!("Spots checados: {}", terrain.spots_checked), theme::STATUS_OK);
                theme::badge(
                    ui,
                    &format!("Anomalias PROVÁVEIS: {}", terrain.anomalies.len()),
                    if terrain.anomalies.is_empty() { theme::STATUS_OK } else { theme::STATUS_WARN },
                );
            });
            for n in &terrain.notes {
                ui.label(egui::RichText::new(n).size(11.0).color(theme::TEXT_SECONDARY));
            }
            if !terrain.anomalies.is_empty() {
                ui.add_space(4.0);
                theme::code_frame().show(ui, |ui| {
                    egui::ScrollArea::vertical().max_height(145.0).show(ui, |ui| {
                        for a in terrain.anomalies.iter().take(40) {
                            ui.horizontal_wrapped(|ui| {
                                theme::badge(ui, "PROVÁVEL", theme::STATUS_WARN);
                                ui.monospace(
                                    egui::RichText::new(format!(
                                        "{}:L{} | map={} ({}) npc={} | emuZ={:.2} vs terrainZ={:.2} (delta {:+.2}m)",
                                        a.xml_relative_path,
                                        a.line_number,
                                        a.map_id,
                                        a.map_name,
                                        a.npc_id,
                                        a.emulator_z,
                                        a.client_terrain_z,
                                        a.delta_z
                                    ))
                                    .size(10.8),
                                );
                            });
                        }
                    });
                });
            }
        });
        ui.add_space(8.0);
    }

    for dom in &rep.domains {
        theme::card_frame().show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(dom.domain.to_uppercase())
                        .strong()
                        .size(13.5)
                        .color(theme::ACCENT_CYAN),
                );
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
                ui.monospace(format!(
                    "Cliente={} | Servidor={} | Match={} | Ausentes={} | Custom={}",
                    dom.client_record_count,
                    dom.server_record_count,
                    dom.matched_ids,
                    dom.missing_in_server_count,
                    dom.server_only_custom_count
                ));
            });
            ui.label(
                egui::RichText::new(format!(
                    "Cliente: {}  ->  Servidor: {} ({})",
                    dom.client_source_found.as_deref().unwrap_or("não encontrado"),
                    dom.server_target_path,
                    dom.server_java_holder
                ))
                .monospace()
                .size(10.5)
                .color(theme::TEXT_MUTED),
            );
        });
        ui.add_space(5.0);
    }
}
