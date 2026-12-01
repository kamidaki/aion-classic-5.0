#![recursion_limit = "512"]
#![windows_subsystem = "windows"]

mod config;
mod db_manager;
mod job_object;
mod logs;
mod properties_manager;
mod single_instance;
mod sqlite_fallback;
mod supervisor;
mod tray;
mod ui;
mod webview;

use config::{load_config, resolve_and_load_config, resolve_config_save_path};
use db_manager::DbManagerMulti;
use job_object::JobObjectGuard;
use logs::LogCenter;
use properties_manager::PropertiesManager;
use single_instance::SingleInstanceGuard;
use std::collections::HashMap;
use std::convert::Infallible;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use supervisor::Supervisor;
use tray::{TrayAction, TrayManager};
use warp::{Filter, Reply};
use webview::{UserEvent, WebViewApp};

fn is_port_available(port: u16) -> bool {
    let l_local = match std::net::TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(_) => return false,
    };
    let l_all = match std::net::TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(_) => {
            drop(l_local);
            return false;
        }
    };
    drop(l_local);
    drop(l_all);
    true
}

fn find_available_http_port(preferred: u16, max_attempts: u16) -> u16 {
    for offset in 0..max_attempts {
        let candidate = preferred.saturating_add(offset);
        if is_port_available(candidate) {
            return candidate;
        }
    }
    preferred
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = std::fs::create_dir_all("logs");
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("[PANIC] {:?}\n", info);
        let _ = std::fs::write("logs/panic.log", &msg);
    }));

    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(parent) = exe_path.parent() {
            let _ = std::env::set_current_dir(parent);
        }
    }

    // 1. Windows Job Object: guarantees all child Java processes terminate with the launcher
    let _job_guard = JobObjectGuard::init();

    // 2. Strict Single Instance Protection (leak-free Named Mutex guard)
    let _instance_guard = match SingleInstanceGuard::acquire("Aion Classic - EMULADOR") {
        Some(g) => g,
        None => {
            std::process::exit(0);
        }
    };

    let loaded_cfg = resolve_and_load_config();
    if loaded_cfg.config_json_exists {
        println!(
            "[OK] Configuração carregada de: {}",
            loaded_cfg.active_path.display()
        );
    } else if loaded_cfg.loaded_from_example {
        eprintln!(
            "[AVISO] Config/config.json não encontrado. Usando Config/config-example.json como referência somente leitura. \
             Renomeie Config/config-example.json para Config/config.json e configure suas credenciais MySQL."
        );
    } else {
        eprintln!(
            "[AVISO] Config/config.json não encontrado. Usando padrões genéricos em memória. \
             Renomeie Config/config-example.json para Config/config.json para configurar credenciais locais de fallback."
        );
    }

    let mut cfg = loaded_cfg.config;
    let preferred_http_port = cfg.gui.http_port;
    let actual_http_port = find_available_http_port(preferred_http_port, 100);
    if actual_http_port != preferred_http_port {
        eprintln!(
            "[AVISO] Porta padrao {} ocupada por outro processo. Alocando painel web na proxima porta livre: {}",
            preferred_http_port, actual_http_port
        );
    } else {
        println!("[OK] Painel web alocado na porta: {}", actual_http_port);
    }
    cfg.gui.http_port = actual_http_port;

    let win_width = cfg.gui.window_width;
    let win_height = cfg.gui.window_height;

    let log_center = LogCenter::new(
        cfg.launcher.clean_archived_logs_days,
        &cfg.paths.login_server_log_dir,
        &cfg.paths.game_server_log_dir,
        &cfg.paths.chat_server_log_dir,
    );

    // Zero-blocking lazy DB manager & Supervisor (window opens immediately without waiting on MySQL/process scan!)
    let db_manager =
        DbManagerMulti::new_lazy(&cfg.databases, Some(&cfg.database), loaded_cfg.config_json_exists);
    let supervisor = Supervisor::new(
        cfg.clone(),
        log_center.clone(),
        db_manager.clone(),
        loaded_cfg.active_path,
        loaded_cfg.config_json_exists,
    );

    // Compact Tokio multi-thread runtime (4 worker threads is ample for local launcher IPC/UI)
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()?;
    let rt_handle = rt.handle().clone();
    let _rt_guard = rt.enter();

    // Initialize WebView App on main thread
    let webview_app = WebViewApp::new();
    let proxy = webview_app.get_proxy();
    let is_shutting_down = Arc::new(AtomicBool::new(false));

    // Initialize Windows System Tray
    let proxy_for_tray = proxy.clone();
    let sup_for_tray = supervisor.clone();
    let tray_manager_arc = Arc::new(parking_lot::Mutex::new(
        TrayManager::init(Arc::new(move |action| match action {
            TrayAction::OpenDashboard => {
                let _ = proxy_for_tray.send_event(UserEvent::ShowDashboard);
            }
            TrayAction::ToggleCompact => {
                let _ = proxy_for_tray.send_event(UserEvent::ToggleCompactMode);
            }
            TrayAction::RequestShutdown => {
                let s = sup_for_tray.clone();
                let prx = proxy_for_tray.clone();
                tokio::spawn(async move {
                    s.graceful_shutdown().await;
                    tokio::time::sleep(Duration::from_millis(400)).await;
                    let _ = prx.send_event(UserEvent::ExitProcess);
                });
            }
        }))
        .expect("Failed to initialize Windows System Tray"),
    ));

    let (ready_tx, ready_rx) = std::sync::mpsc::sync_channel::<u16>(1);

    let sup_clone = supervisor.clone();
    let cfg_clone = cfg.clone();
    let log_center_clone = log_center.clone();
    let tray_manager_for_tooltip = tray_manager_arc.clone();
    let is_shutting_down_bg = is_shutting_down.clone();
    let proxy_for_web = proxy.clone();
    let db_for_routes = db_manager.clone();

    rt.spawn(async move {
        // Background startup pipeline (runs concurrently AFTER window is already open!)
        {
            let sup_boot = sup_clone.clone();
            let lc_boot = log_center_clone.clone();
            let db_boot = db_for_routes.clone();
            let auto_start = cfg_clone.launcher.auto_start_servers_on_launch;
            tokio::spawn(async move {
                // 1. Clean expired log files in background
                let lc_clean = lc_boot.clone();
                tokio::task::spawn_blocking(move || lc_clean.cleanup_old_logs());

                // 2. Purge orphaned Java processes in background (fast, non-blocking)
                let sup_orphan = sup_boot.clone();
                let _ = tokio::task::spawn_blocking(move || sup_orphan.ensure_orphans_purged_once())
                    .await;

                // 3. Warm enabled MySQL pools in parallel + populate initial summary cache
                let db_warm = db_boot.clone();
                let cfg_live = sup_boot.get_config();
                tokio::task::spawn_blocking(move || {
                    db_warm.warm_enabled_databases(&cfg_live);
                    let _ = db_warm.get_all_summaries();
                });

                // 4. Auto-start enabled servers sequentially if configured
                if auto_start {
                    tokio::time::sleep(Duration::from_millis(800)).await;
                    sup_boot.start_all_servers_sequentially().await;
                }
            });
        }

        sup_clone.spawn_crash_monitor();
        sup_clone.spawn_metrics_sampler();

        // Deduplicated tray tooltip updater (only calls Shell_NotifyIconW when text changes)
        let sup_for_tip = sup_clone.clone();
        let is_shutting_down_tip = is_shutting_down_bg.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(1000)).await;
                if is_shutting_down_tip.load(Ordering::SeqCst) {
                    break;
                }
                let tip_text = sup_for_tip.get_tray_tooltip_text();
                tray_manager_for_tooltip.lock().update_tooltip(&tip_text);
            }
        });

        let sup_filter = {
            let s = sup_clone.clone();
            warp::any().map(move || s.clone())
        };
        let log_filter = {
            let lc = log_center_clone.clone();
            warp::any().map(move || lc.clone())
        };
        let db_filter = {
            let db = db_for_routes.clone();
            warp::any().map(move || db.clone())
        };

        // Route: GET / -> Dashboard HTML
        let index_route = warp::path::end().map(|| warp::reply::html(ui::HTML_DASHBOARD).into_response());

        // Route: GET /api/metrics -> Instant lock-free/in-memory JSON state (<0.1ms)
        let metrics_route = warp::path!("api" / "metrics")
            .and(warp::get())
            .and(sup_filter.clone())
            .map(|sup: Supervisor| warp::reply::json(&sup.get_dashboard_state()));

        // Route: GET /api/players -> Online players across active GameServers (offloaded)
        let players_route = warp::path!("api" / "players")
            .and(warp::get())
            .and(sup_filter.clone())
            .and_then(|sup: Supervisor| async move {
                let players = tokio::task::spawn_blocking(move || sup.get_online_players())
                    .await
                    .unwrap_or_default();
                Ok::<_, Infallible>(warp::reply::json(&players))
            });

        // Route: GET /api/logs?server=all&since_id=0 -> Supports incremental fetch!
        let logs_route = warp::path!("api" / "logs")
            .and(warp::get())
            .and(warp::query::<HashMap<String, String>>())
            .and(log_filter)
            .map(|params: HashMap<String, String>, lc: LogCenter| {
                let srv = params.get("server").map(|s| s.as_str());
                let since_id = params
                    .get("since_id")
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(0);
                let entries = if since_id > 0 {
                    lc.get_entries_since(since_id, 250, srv, None)
                } else {
                    lc.get_recent_entries(250, srv, None)
                };
                warp::reply::json(&entries)
            });

        // Route: POST /api/control/:server/:action
        let control_route = warp::path!("api" / "control" / String / String)
            .and(warp::post())
            .and(sup_filter.clone())
            .and_then(|server: String, action: String, sup: Supervisor| async move {
                let res = match (server.as_str(), action.as_str()) {
                    ("all", "start") => {
                        let s = sup.clone();
                        tokio::spawn(async move {
                            s.start_all_servers_sequentially().await;
                        });
                        Ok(())
                    }
                    ("all", "stop") => {
                        let s = sup.clone();
                        tokio::spawn(async move {
                            s.graceful_shutdown().await;
                        });
                        Ok(())
                    }
                    ("all", "restart") => {
                        let s = sup.clone();
                        tokio::spawn(async move {
                            s.graceful_shutdown().await;
                            tokio::time::sleep(Duration::from_secs(3)).await;
                            s.start_all_servers_sequentially().await;
                        });
                        Ok(())
                    }
                    (srv, "start") => sup.start_server(srv).await,
                    (srv, "stop") => sup.stop_server(srv).await,
                    (srv, "restart") => sup.restart_server(srv).await,
                    _ => Err("Invalid action".to_string()),
                };
                match res {
                    Ok(_) => Ok::<_, Infallible>(warp::reply::json(&serde_json::json!({ "status": "ok" }))),
                    Err(e) => Ok::<_, Infallible>(warp::reply::json(&serde_json::json!({ "status": "error", "message": e }))),
                }
            });

        // Route: POST /api/shutdown
        let is_shutting_down_api = is_shutting_down_bg.clone();
        let sup_shutdown_api = sup_clone.clone();
        let proxy_api = proxy_for_web.clone();
        let shutdown_route = warp::path!("api" / "shutdown")
            .and(warp::post())
            .and_then(move || {
                let flag = is_shutting_down_api.clone();
                let sup = sup_shutdown_api.clone();
                let prx = proxy_api.clone();
                async move {
                    if !flag.swap(true, Ordering::SeqCst) {
                        sup.graceful_shutdown().await;
                        tokio::spawn(async move {
                            tokio::time::sleep(Duration::from_millis(500)).await;
                            let _ = prx.send_event(UserEvent::ExitProcess);
                        });
                    }
                    Ok::<_, Infallible>(warp::reply::json(&serde_json::json!({
                        "status": "ok",
                        "message": "Servidores finalizados com sucesso."
                    })))
                }
            });

        let proxy_fs = proxy_for_web.clone();
        let fullscreen_route = warp::path!("api" / "window" / "fullscreen")
            .and(warp::post())
            .map(move || {
                let _ = proxy_fs.send_event(UserEvent::ToggleFullscreen);
                warp::reply::json(&serde_json::json!({ "status": "ok" }))
            });

        let proxy_compact = proxy_for_web.clone();
        let compact_route = warp::path!("api" / "ui" / "compact")
            .and(warp::post())
            .map(move || {
                let _ = proxy_compact.send_event(UserEvent::ToggleCompactMode);
                warp::reply::json(&serde_json::json!({ "status": "ok" }))
            });

        let proxy_hide = proxy_for_web.clone();
        let hide_route = warp::path!("api" / "window" / "hide")
            .and(warp::post())
            .map(move || {
                let _ = proxy_hide.send_event(UserEvent::HideDashboard);
                warp::reply::json(&serde_json::json!({ "status": "ok" }))
            });

        let proxy_drag = proxy_for_web.clone();
        let drag_route = warp::path!("api" / "window" / "drag")
            .and(warp::post())
            .map(move || {
                let _ = proxy_drag.send_event(UserEvent::DragWindow);
                warp::reply::json(&serde_json::json!({ "status": "ok" }))
            });

        // Route: GET /api/config -> Syncs external disk edits first and returns live config
        let config_get_route = warp::path!("api" / "config")
            .and(warp::get())
            .and(sup_filter.clone())
            .map(|sup: Supervisor| {
                sup.sync_config_from_disk_if_changed();
                let save_path = resolve_config_save_path();
                let current_cfg = load_config(&save_path.to_string_lossy());
                warp::reply::json(&current_cfg)
            });

        // Route: POST /api/config -> Persists Config/config.json AND hot-reloads Supervisor & DB pools immediately!
        let config_post_route = warp::path!("api" / "config")
            .and(warp::post())
            .and(warp::body::json::<crate::config::RootConfig>())
            .and(sup_filter.clone())
            .map(|new_cfg: crate::config::RootConfig, sup: Supervisor| {
                let save_path = resolve_config_save_path();
                match crate::config::save_config(&save_path.to_string_lossy(), &new_cfg) {
                    Ok(_) => {
                        sup.reload_config(new_cfg, true);
                        warp::reply::json(&serde_json::json!({
                            "status": "ok",
                            "message": "Configurações salvas e aplicadas em tempo real em Config/config.json!"
                        }))
                    }
                    Err(e) => warp::reply::json(&serde_json::json!({
                        "status": "error",
                        "message": format!("Erro ao salvar Config/config.json: {}", e)
                    })),
                }
            });

        // --- Database Studio Endpoints (offloaded via spawn_blocking to never stall Warp async workers) ---
        let db_schema_route = warp::path!("api" / "db" / "schema")
            .and(warp::get())
            .and(db_filter.clone())
            .and_then(|db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || db.get_all_databases_schema())
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()));
                let reply = match res {
                    Ok(databases) => {
                        let total_tables: usize = databases.iter().map(|d| d.table_count).sum();
                        warp::reply::json(&serde_json::json!({
                            "status": "ok",
                            "databases": databases,
                            "total_tables": total_tables
                        }))
                    }
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        let db_rows_route = warp::path!("api" / "db" / "table" / String / "rows")
            .and(warp::get())
            .and(warp::query::<HashMap<String, String>>())
            .and(db_filter.clone())
            .and_then(|table: String, params: HashMap<String, String>, db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || {
                    let db_id = params.get("db").map(|s| s.as_str());
                    let page = params.get("page").and_then(|p| p.parse::<usize>().ok()).unwrap_or(1);
                    let limit = params.get("limit").and_then(|l| l.parse::<usize>().ok()).unwrap_or(50);
                    let search = params.get("search").map(|s| s.as_str());
                    let sort_col = params.get("sort").map(|s| s.as_str());
                    let sort_order = params.get("order").map(|s| s.as_str());
                    db.get_table_data(db_id, &table, page, limit, search, sort_col, sort_order)
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));

                let reply = match res {
                    Ok(data) => warp::reply::json(&serde_json::json!({ "status": "ok", "data": data })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        let db_insert_route = warp::path!("api" / "db" / "table" / String / "row")
            .and(warp::post())
            .and(warp::query::<HashMap<String, String>>())
            .and(warp::body::json::<HashMap<String, serde_json::Value>>())
            .and(db_filter.clone())
            .and_then(|table: String, params: HashMap<String, String>, body: HashMap<String, serde_json::Value>, db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || {
                    let db_id = params.get("db").map(|s| s.as_str());
                    db.insert_row(db_id, &table, &body)
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
                let reply = match res {
                    Ok(id) => warp::reply::json(&serde_json::json!({ "status": "ok", "inserted_id": id })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        #[derive(serde::Deserialize)]
        struct UpdateRowPayload {
            db: Option<String>,
            pk: HashMap<String, serde_json::Value>,
            updates: HashMap<String, serde_json::Value>,
        }
        let db_update_route = warp::path!("api" / "db" / "table" / String / "row")
            .and(warp::put())
            .and(warp::body::json::<UpdateRowPayload>())
            .and(db_filter.clone())
            .and_then(|table: String, payload: UpdateRowPayload, db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || {
                    db.update_row(payload.db.as_deref(), &table, &payload.pk, &payload.updates)
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
                let reply = match res {
                    Ok(count) => warp::reply::json(&serde_json::json!({ "status": "ok", "rows_affected": count })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        #[derive(serde::Deserialize)]
        struct DeleteRowPayload {
            db: Option<String>,
            pk: HashMap<String, serde_json::Value>,
        }
        let db_delete_route = warp::path!("api" / "db" / "table" / String / "row")
            .and(warp::delete())
            .and(warp::body::json::<DeleteRowPayload>())
            .and(db_filter.clone())
            .and_then(|table: String, payload: DeleteRowPayload, db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || {
                    db.delete_row(payload.db.as_deref(), &table, &payload.pk)
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
                let reply = match res {
                    Ok(count) => warp::reply::json(&serde_json::json!({ "status": "ok", "rows_affected": count })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        let db_truncate_table_route = warp::path!("api" / "db" / "table" / String / "truncate")
            .and(warp::post())
            .and(warp::query::<HashMap<String, String>>())
            .and(db_filter.clone())
            .and_then(|table: String, params: HashMap<String, String>, db: DbManagerMulti| async move {
                let tbl_name = table.clone();
                let res = tokio::task::spawn_blocking(move || {
                    let db_id = params.get("db").map(|s| s.as_str());
                    db.truncate_table(db_id, &table)
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
                let reply = match res {
                    Ok(_) => warp::reply::json(&serde_json::json!({ "status": "ok", "message": format!("Tabela '{}' limpa.", tbl_name) })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        let db_clean_all_route = warp::path!("api" / "db" / "clean_all")
            .and(warp::post())
            .and(warp::query::<HashMap<String, String>>())
            .and(db_filter.clone())
            .and_then(|params: HashMap<String, String>, db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || {
                    let db_id = params.get("db").map(|s| s.as_str());
                    db.clean_all_tables(db_id)
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
                let reply = match res {
                    Ok(tables) => warp::reply::json(&serde_json::json!({ "status": "ok", "cleaned_tables": tables })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        #[derive(serde::Deserialize)]
        struct RawSqlPayload {
            db: Option<String>,
            sql: String,
        }
        let db_query_route = warp::path!("api" / "db" / "query")
            .and(warp::post())
            .and(warp::body::json::<RawSqlPayload>())
            .and(db_filter.clone())
            .and_then(|payload: RawSqlPayload, db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || {
                    db.execute_query(payload.db.as_deref(), &payload.sql)
                })
                .await
                .unwrap_or_else(|e| Err(e.to_string()));
                let reply = match res {
                    Ok(result) => warp::reply::json(&serde_json::json!({ "status": "ok", "result": result })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        let db_check_route = warp::path!("api" / "db" / "check")
            .and(warp::get())
            .and(warp::query::<HashMap<String, String>>())
            .and(db_filter.clone())
            .and_then(|params: HashMap<String, String>, db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || {
                    let db_id = params.get("db").map(|s| s.as_str()).unwrap_or("cs");
                    db.check_database(db_id)
                })
                .await
                .unwrap();
                Ok::<_, Infallible>(warp::reply::json(&serde_json::json!({ "status": "ok", "data": res })))
            });

        let db_check_all_route = warp::path!("api" / "db" / "check_all")
            .and(warp::get())
            .and(db_filter.clone())
            .and_then(|db: DbManagerMulti| async move {
                let list = tokio::task::spawn_blocking(move || db.check_all_databases())
                    .await
                    .unwrap_or_default();
                Ok::<_, Infallible>(warp::reply::json(&serde_json::json!({ "status": "ok", "databases": list })))
            });

        #[derive(serde::Deserialize)]
        struct CreateDbPayload {
            db: String,
        }
        let db_create_route = warp::path!("api" / "db" / "create")
            .and(warp::post())
            .and(warp::body::json::<CreateDbPayload>())
            .and(db_filter.clone())
            .and_then(|payload: CreateDbPayload, db: DbManagerMulti| async move {
                let res = tokio::task::spawn_blocking(move || db.create_database(&payload.db))
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()));
                let reply = match res {
                    Ok(count) => warp::reply::json(&serde_json::json!({
                        "status": "ok",
                        "tables_created": count,
                        "message": format!("Banco de dados e {} tabelas criados com sucesso!", count)
                    })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                };
                Ok::<_, Infallible>(reply)
            });

        // --- Properties Manager Endpoints (reads live Supervisor config!) ---
        let prop_list_route = warp::path!("api" / "properties" / "list")
            .and(warp::get())
            .and(sup_filter.clone())
            .map(|sup: Supervisor| {
                let live_cfg = sup.get_config();
                let files = PropertiesManager::list_files(&live_cfg.servers);
                warp::reply::json(&serde_json::json!({ "status": "ok", "files": files }))
            });

        let prop_file_route = warp::path!("api" / "properties" / "file")
            .and(warp::get())
            .and(warp::query::<HashMap<String, String>>())
            .map(|params: HashMap<String, String>| {
                let path = params.get("path").map(|s| s.as_str()).unwrap_or("");
                let server_id = params.get("server").map(|s| s.as_str());
                match PropertiesManager::read_file(path, server_id) {
                    Ok(content) => warp::reply::json(&serde_json::json!({ "status": "ok", "file": content })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                }
            });

        #[derive(serde::Deserialize)]
        struct SavePropertyPayload {
            path: String,
            updates: HashMap<String, String>,
        }
        let prop_save_route = warp::path!("api" / "properties" / "save")
            .and(warp::post())
            .and(warp::body::json::<SavePropertyPayload>())
            .map(|payload: SavePropertyPayload| {
                match PropertiesManager::save_file(&payload.path, &payload.updates) {
                    Ok(res) => warp::reply::json(&serde_json::json!({
                        "status": "ok",
                        "backup_path": res.backup_path,
                        "saved_count": res.saved_keys_count,
                        "message": res.message
                    })),
                    Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                }
            });

        // POST /api/db/orchestrate (reads live Supervisor config & runs offloaded)
        let log_db_orch = log_center_clone.clone();
        let db_orchestrate_route = warp::path!("api" / "db" / "orchestrate")
            .and(warp::post())
            .and(sup_filter.clone())
            .and_then(move |sup: Supervisor| {
                let log = log_db_orch.clone();
                async move {
                    sup.sync_config_from_disk_if_changed();
                    let cfg = sup.get_config();
                    let db = sup.db_manager().clone();
                    let res = tokio::task::spawn_blocking(move || {
                        db.prepare_databases_orchestration(&cfg, &log)
                    })
                    .await
                    .unwrap_or_else(|e| Err(e.to_string()));
                    let reply = match res {
                        Ok(_) => warp::reply::json(&serde_json::json!({
                            "status": "ok",
                            "message": "Preparação e migração automática de todos os bancos concluída com sucesso!"
                        })),
                        Err(e) => warp::reply::json(&serde_json::json!({ "status": "error", "message": e })),
                    };
                    Ok::<_, Infallible>(reply)
                }
            });

        let core_routes = index_route
            .or(compact_route)
            .or(hide_route)
            .or(drag_route)
            .or(fullscreen_route)
            .or(metrics_route)
            .or(players_route)
            .or(logs_route)
            .or(control_route)
            .or(shutdown_route)
            .boxed();

        let prop_routes = prop_list_route
            .or(prop_file_route)
            .or(prop_save_route)
            .boxed();

        let db_routes = db_schema_route
            .or(db_rows_route)
            .or(db_insert_route)
            .or(db_update_route)
            .or(db_delete_route)
            .or(db_truncate_table_route)
            .or(db_clean_all_route)
            .or(db_query_route)
            .or(db_check_route)
            .or(db_check_all_route)
            .or(db_create_route)
            .or(db_orchestrate_route)
            .boxed();

        let cfg_routes = config_get_route.or(config_post_route).boxed();

        let routes = core_routes.or(prop_routes).or(db_routes).or(cfg_routes);

        let port = cfg_clone.gui.http_port;
        let listener =
            match tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, port)).await {
                Ok(l) => l,
                Err(_) => tokio::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
                    .await
                    .expect("failed to bind Warp HTTP listener"),
            };
        let actual_bound_port = listener.local_addr().map(|a| a.port()).unwrap_or(port);
        println!(
            "[OK] Servidor web Warp ativo em http://127.0.0.1:{}/",
            actual_bound_port
        );
        let _ = ready_tx.send(actual_bound_port);
        warp::serve(routes).incoming(listener).run().await;
    });

    // Zero-sleep instant readiness signal from Warp bind
    let bound_port = ready_rx
        .recv_timeout(Duration::from_secs(3))
        .unwrap_or(cfg.gui.http_port);
    let dashboard_url = format!("http://127.0.0.1:{}/", bound_port);

    let sup_for_cleanup = supervisor.clone();
    let rt_handle_cleanup = rt_handle.clone();
    webview_app.run(dashboard_url, win_width, win_height, move || {
        let s = sup_for_cleanup.clone();
        rt_handle_cleanup.block_on(async {
            s.graceful_shutdown().await;
        });
    });

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dynamic_port_allocation() {
        let initial_port = find_available_http_port(18080, 50);
        let dummy = std::net::TcpListener::bind(("127.0.0.1", initial_port))
            .expect("Should bind free port");
        let next_port = find_available_http_port(initial_port, 50);
        assert_ne!(
            next_port, initial_port,
            "Must find the next free port when preferred is in use"
        );
        assert!(
            next_port > initial_port,
            "Allocated port must be greater than or equal to preferred + 1"
        );
        drop(dummy);
    }
}
