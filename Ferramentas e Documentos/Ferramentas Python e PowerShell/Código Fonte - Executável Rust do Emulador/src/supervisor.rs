use crate::config::{resolve_and_load_config_in_dir, RootConfig, ServerConfig};
use crate::db_manager::{DatabaseSummary, DbManagerMulti, OnlinePlayerInfo};
use crate::logs::LogCenter;
use parking_lot::{Mutex, RwLock};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::net::UdpSocket;
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};
use sysinfo::{
    MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System, UpdateKind,
};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, Command};

const CREATE_NO_WINDOW: u32 = 0x08000000;
const MAX_HISTORY_POINTS: usize = 120;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ServerStatus {
    Online,
    Offline,
    Starting,
    Stopping,
    Crashed,
}

#[derive(Debug, Clone, Serialize)]
pub struct ServerMetrics {
    pub name: String,
    pub label: String,
    pub tag: String,
    pub gsid: Option<u32>,
    pub is_gameserver: bool,
    pub db_name: String,
    pub port: Option<u16>,
    pub jvm_heap: String,
    pub color: String,
    pub status: ServerStatus,
    pub pid: Option<u32>,
    pub uptime_secs: u64,
    pub cpu_percent: f32,
    pub memory_mb: f32,
    pub min_cpu: f32,
    pub max_cpu: f32,
    pub avg_cpu: f32,
    pub trend: String,
    pub countdown_secs: Option<u64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SubsystemMetric {
    pub id: String,
    pub name: String,
    pub category: String,
    pub file_source: String,
    pub color: String,
    pub cpu_percent: f32,
    pub memory_mb: f32,
    pub count_metric: String,
    pub status: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct HistoryPoint {
    pub timestamp: String,
    pub total_cpu: f32,
    pub total_mem_mb: f32,
    pub login_cpu: f32,
    pub game_cpu: f32,
    pub chat_cpu: f32,
    pub launcher_cpu: f32,
    pub login_mem_mb: f32,
    pub game_mem_mb: f32,
    pub chat_mem_mb: f32,
    pub launcher_mem_mb: f32,
    pub players_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseMetrics {
    pub is_connected: bool,
    pub engine: String,
    pub host: String,
    pub port: u16,
    pub db_name: String,
    pub user: String,
    pub total_tables: usize,
    pub total_rows: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct DashboardState {
    pub launcher_pid: u32,
    pub launcher_cpu: f32,
    pub launcher_memory_mb: f32,
    pub total_cpu: f32,
    pub total_memory_mb: f32,
    pub uptime_secs: u64,
    pub local_ip: String,
    pub http_port: u16,
    pub servers: Vec<ServerMetrics>,
    pub history: Vec<HistoryPoint>,
    pub online_players_count: usize,
    /// Legacy single-database (kept for backward compat)
    pub database: DatabaseMetrics,
    /// Multi-database list
    pub databases: Vec<DatabaseSummary>,
    pub os_total_memory_mb: f32,
    pub os_used_memory_mb: f32,
    pub subsystems: Vec<SubsystemMetric>,
}

pub struct ManagedServer {
    pub name: String,
    pub label: String,
    pub tag: String,
    pub gsid: Option<u32>,
    pub is_gameserver: bool,
    pub db_name: String,
    pub jvm_heap: String,
    pub color: String,
    pub working_dir: PathBuf,
    pub java_exe: String,
    pub jvm_args: Vec<String>,
    pub classpath: String,
    pub main_class: String,
    pub management_port: Option<u16>,
    #[allow(dead_code)]
    pub shutdown_delay_seconds: u64,
    pub child: Option<Child>,
    pub pid: Option<u32>,
    pub status: ServerStatus,
    pub start_time: Option<Instant>,
    pub user_stopped: bool,
    pub cpu_history: VecDeque<f32>,
    pub stopping_deadline: Option<Instant>,
    pub cpu_percent: f32,
    pub memory_mb: f32,
}

#[derive(Clone)]
pub struct Supervisor {
    servers: Arc<Mutex<HashMap<String, ManagedServer>>>,
    log_center: LogCenter,
    config: Arc<RwLock<RootConfig>>,
    config_base_dir: PathBuf,
    config_path: PathBuf,
    config_mtime: Arc<Mutex<Option<SystemTime>>>,
    config_json_exists: Arc<AtomicBool>,
    system: Arc<Mutex<System>>,
    start_time: Instant,
    history: Arc<Mutex<VecDeque<HistoryPoint>>>,
    db_manager: DbManagerMulti,
    launcher_pid: u32,
    cached_local_ip: String,
    num_cpus: f32,
    orphans_purged: Arc<AtomicBool>,
}

pub fn get_local_lan_ip() -> String {
    if let Ok(socket) = UdpSocket::bind("0.0.0.0:0") {
        if socket.connect("8.8.8.8:80").is_ok() {
            if let Ok(addr) = socket.local_addr() {
                return addr.ip().to_string();
            }
        }
    }
    "127.0.0.1".to_string()
}

fn resolve_java_binary(candidate: &str, java_dir: &str) -> String {
    if let Ok(cwd) = std::env::current_dir() {
        if candidate != "java" && !candidate.trim().is_empty() {
            let rel_cand = cwd.join(candidate);
            if rel_cand.exists() {
                return rel_cand.to_string_lossy().to_string();
            }
        }
        if !java_dir.trim().is_empty() {
            let bundled = cwd.join(java_dir).join("bin").join("java.exe");
            if bundled.exists() {
                return bundled.to_string_lossy().to_string();
            }
        }
        let config_bundled = cwd
            .join("Config")
            .join("java-deployment")
            .join("bin")
            .join("java.exe");
        if config_bundled.exists() {
            return config_bundled.to_string_lossy().to_string();
        }
        let default_bundled = cwd.join("java-deployment").join("bin").join("java.exe");
        if default_bundled.exists() {
            return default_bundled.to_string_lossy().to_string();
        }
    }

    if candidate != "java" && std::path::Path::new(candidate).exists() {
        return candidate.to_string();
    }

    if let Ok(java_home) = std::env::var("JAVA_HOME") {
        let p = PathBuf::from(java_home).join("bin").join("java.exe");
        if p.exists() {
            return p.to_string_lossy().to_string();
        }
    }

    "java".to_string()
}

fn is_port_in_use(port: u16) -> bool {
    let addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));
    if std::net::TcpStream::connect_timeout(&addr, Duration::from_millis(120)).is_ok() {
        return true;
    }
    std::net::TcpListener::bind(("0.0.0.0", port)).is_err()
}

pub fn decode_process_output(slice: &[u8]) -> String {
    let mut bytes = slice;
    while bytes.ends_with(b"\n") || bytes.ends_with(b"\r") {
        bytes = &bytes[..bytes.len() - 1];
    }
    if bytes.is_empty() {
        return String::new();
    }
    if let Ok(valid_str) = std::str::from_utf8(bytes) {
        return valid_str.to_string();
    }
    let mut s = String::with_capacity(bytes.len());
    for &b in bytes {
        if b < 0x80 {
            s.push(b as char);
        } else {
            let ch = match b {
                0x80 => 'Ç', 0x81 => 'ü', 0x82 => 'é', 0x83 => 'â', 0x84 => 'ä', 0x85 => 'à',
                0x86 => 'å', 0x87 => 'ç', 0x88 => 'ê', 0x89 => 'ë', 0x8a => 'è', 0x8b => 'ï',
                0x8c => 'î', 0x8d => 'ì', 0x8e => 'Ä', 0x8f => 'Å', 0x90 => 'É', 0x91 => 'æ',
                0x92 => 'Æ', 0x93 => 'ô', 0x94 => 'ö', 0x95 => 'ò', 0x96 => 'û', 0x97 => 'ù',
                0x98 => 'ÿ', 0x99 => 'Ö', 0x9a => 'Ü', 0xa0 => 'á', 0xa1 => 'í', 0xa2 => 'ó',
                0xa3 => 'ú', 0xa4 => 'ñ', 0xa5 => 'Ñ', 0xa6 => 'ª', 0xa7 => 'º', 0xa8 => '¿',
                0xad => '¡', 0xc6 => 'ã', 0xc7 => 'Ã', 0xe4 => 'õ', 0xe5 => 'Õ',
                0xc1 => 'Á', 0xc9 => 'É', 0xcd => 'Í', 0xd3 => 'Ó', 0xda => 'Ú',
                0xe1 => 'á', 0xe9 => 'é', 0xed => 'í', 0xf3 => 'ó', 0xfa => 'ú',
                0xe3 => 'ã', 0xe7 => 'ç', 0xf5 => 'õ', 0xea => 'ê', 0xf4 => 'ô',
                _ => char::from(b),
            };
            s.push(ch);
        }
    }
    s
}

fn build_managed_server(id: &str, sc: &ServerConfig, config: &RootConfig) -> ManagedServer {
    let working_dir = PathBuf::from(&sc.working_dir);
    let db_name = config.resolve_server_db_name(id);
    let port = config.resolve_server_port(id);

    ManagedServer {
        name: id.to_string(),
        label: sc.label.clone(),
        tag: sc.tag.clone(),
        gsid: sc.gsid,
        is_gameserver: sc.is_gameserver(id),
        db_name,
        jvm_heap: sc.jvm_heap_summary(),
        color: sc.color.clone(),
        working_dir,
        java_exe: resolve_java_binary(&sc.java_exe, &config.paths.java_dir),
        jvm_args: sc.jvm_args.clone(),
        classpath: sc.classpath.clone(),
        main_class: sc.main_class.clone(),
        management_port: port,
        shutdown_delay_seconds: sc.shutdown_delay_seconds,
        child: None,
        pid: None,
        status: ServerStatus::Offline,
        start_time: None,
        user_stopped: false,
        cpu_history: VecDeque::with_capacity(MAX_HISTORY_POINTS),
        stopping_deadline: None,
        cpu_percent: 0.0,
        memory_mb: 0.0,
    }
}

fn register_all_log_dirs(config: &RootConfig, log_center: &LogCenter) {
    for (id, sc) in &config.servers {
        if !sc.working_dir.trim().is_empty() {
            let log_dir = PathBuf::from(&sc.working_dir).join("log");
            log_center.register_server_dir(id, log_dir);
        }
    }
}

impl Supervisor {
    /// Minimal-overhead orphaned Java process scanner (runs in background after window opens,
    /// NEVER blocking window creation!).
    pub fn purge_orphaned_java_processes(log_center: &LogCenter) {
        let sys = match System::new_with_specifics(RefreshKind::nothing().with_processes(
            ProcessRefreshKind::nothing().with_cmd(UpdateKind::OnlyIfNotSet),
        )) {
            Ok(s) => s,
            Err(e) => {
                log_center.push(
                    "launcher",
                    &format!("[Supervisor] Aviso: falha ao consultar processos do sistema: {}", e),
                );
                return;
            }
        };

        let my_pid = std::process::id();
        let targets = [
            "chatserver-classicemu-brasil.jar",
            "loginserver-classicemu-brasil.jar",
            "gameserver-classicemu-brasil.jar",
            "al-chat.jar",
            "encom-login",
            "encom-game",
            "com.aionemu.gameserver.gameserver",
            "com.aionemu.loginserver.loginserver",
            "com.aionemu.chatserver.chatserver",
        ];

        for (pid, proc) in sys.processes() {
            if pid.as_u32() == my_pid {
                continue;
            }
            let name = proc.name().to_string_lossy().to_lowercase();
            let is_java = name == "java.exe" || name == "javaw.exe" || name == "java";
            if !is_java {
                continue;
            }

            let cmdline = proc
                .cmd()
                .iter()
                .map(|arg| arg.to_string_lossy())
                .collect::<Vec<_>>()
                .join(" ")
                .to_lowercase();
            if targets.iter().any(|t| cmdline.contains(t)) {
                log_center.push(
                    "launcher",
                    &format!(
                        "[Supervisor] Processo Java órfão detectado (PID: {}) de execução anterior. Finalizando para liberar portas...",
                        pid.as_u32()
                    ),
                );
                let _ = proc.kill();
            }
        }
    }

    /// Runs the orphan purge once (safe to call from background startup task).
    pub fn ensure_orphans_purged_once(&self) {
        if !self.orphans_purged.swap(true, Ordering::SeqCst) {
            Self::purge_orphaned_java_processes(&self.log_center);
        }
    }

    pub fn new(
        config: RootConfig,
        log_center: LogCenter,
        db_manager: DbManagerMulti,
        config_path: PathBuf,
        config_json_exists: bool,
    ) -> Self {
        register_all_log_dirs(&config, &log_center);

        let mut servers = HashMap::new();
        for (id, sc) in &config.servers {
            servers.insert(id.clone(), build_managed_server(id, sc, &config));
        }

        let mut system = System::new().expect("Failed to initialize sysinfo::System");
        system.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());

        let mtime = std::fs::metadata(&config_path)
            .ok()
            .and_then(|m| m.modified().ok());
        let config_base_dir = config_path
            .parent()
            .and_then(|p| {
                if p.file_name().and_then(|n| n.to_str()) == Some("Config") {
                    p.parent()
                } else {
                    Some(p)
                }
            })
            .filter(|p| !p.as_os_str().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));

        let num_cpus = std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1) as f32;

        Self {
            servers: Arc::new(Mutex::new(servers)),
            log_center,
            config: Arc::new(RwLock::new(config)),
            config_base_dir,
            config_path,
            config_mtime: Arc::new(Mutex::new(mtime)),
            config_json_exists: Arc::new(AtomicBool::new(config_json_exists)),
            system: Arc::new(Mutex::new(system)),
            start_time: Instant::now(),
            history: Arc::new(Mutex::new(VecDeque::with_capacity(MAX_HISTORY_POINTS))),
            db_manager,
            launcher_pid: std::process::id(),
            cached_local_ip: get_local_lan_ip(),
            num_cpus,
            orphans_purged: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn get_config(&self) -> RootConfig {
        self.config.read().clone()
    }

    /// Hot-reloads `RootConfig` in memory (called on `POST /api/config` AND when `Config/config.json`
    /// is edited externally in a text editor). Preserves running server processes while immediately
    /// reflecting `enabled: true/false` changes across Dashboard, Mini HUD, Tray, and Orchestrator.
    pub fn reload_config(&self, mut new_cfg: RootConfig, config_json_exists: bool) {
        new_cfg.sync_databases_from_urls();

        // Keep actual bound HTTP port unchanged while running
        let bound_http_port = self.config.read().gui.http_port;
        new_cfg.gui.http_port = bound_http_port;

        register_all_log_dirs(&new_cfg, &self.log_center);

        // Update ManagedServer definitions without disturbing already-running children
        {
            let mut srvs = self.servers.lock();
            for (id, sc) in &new_cfg.servers {
                let db_name = new_cfg.resolve_server_db_name(id);
                let port = new_cfg.resolve_server_port(id);
                let java_exe = resolve_java_binary(&sc.java_exe, &new_cfg.paths.java_dir);

                if let Some(existing) = srvs.get_mut(id) {
                    existing.label = sc.label.clone();
                    existing.tag = sc.tag.clone();
                    existing.gsid = sc.gsid;
                    existing.is_gameserver = sc.is_gameserver(id);
                    existing.db_name = db_name;
                    existing.jvm_heap = sc.jvm_heap_summary();
                    existing.color = sc.color.clone();
                    existing.working_dir = PathBuf::from(&sc.working_dir);
                    existing.java_exe = java_exe;
                    existing.jvm_args = sc.jvm_args.clone();
                    existing.classpath = sc.classpath.clone();
                    existing.main_class = sc.main_class.clone();
                    existing.management_port = port;
                    existing.shutdown_delay_seconds = sc.shutdown_delay_seconds;
                } else {
                    srvs.insert(id.clone(), build_managed_server(id, sc, &new_cfg));
                }
            }
        }

        self.db_manager.reload_from_config(
            &new_cfg.databases,
            Some(&new_cfg.database),
            config_json_exists,
        );

        self.config_json_exists
            .store(config_json_exists, Ordering::SeqCst);
        *self.config.write() = new_cfg;

        if let Ok(meta) = std::fs::metadata(&self.config_path) {
            if let Ok(mod_time) = meta.modified() {
                *self.config_mtime.lock() = Some(mod_time);
            }
        }
    }

    /// Detects external edits to `Config/config.json` via file `mtime` (single cheap `stat` call)
    /// and hot-reloads immediately so toggling `"enabled": true/false` requires ZERO restart.
    pub fn sync_config_from_disk_if_changed(&self) -> bool {
        let current_mtime = std::fs::metadata(&self.config_path)
            .ok()
            .and_then(|m| m.modified().ok());

        let changed = {
            let last = self.config_mtime.lock();
            match (*last, current_mtime) {
                (Some(prev), Some(curr)) => curr != prev,
                (None, Some(_)) => true,
                _ => false,
            }
        };

        if !changed {
            return false;
        }

        let loaded = resolve_and_load_config_in_dir(&self.config_base_dir);
        if loaded.config_json_exists {
            let enabled_gs = loaded.config.enabled_gameserver_keys();
            self.reload_config(loaded.config, true);
            self.log_center.push(
                "launcher",
                &format!(
                    "[Config] Alteração detectada em Config/config.json! GameServers ativos: [{}]",
                    enabled_gs.join(", ")
                ),
            );
            return true;
        }
        false
    }

    pub async fn start_server(&self, name: &str) -> Result<(), String> {
        // Ensure latest Config/config.json edits are loaded before booting any server
        self.sync_config_from_disk_if_changed();
        let cfg_snapshot = self.get_config();

        // Phase 1: Fast in-memory validation & status check under short lock (NO network/DB I/O!)
        let (java_exe, jvm_args, classpath, main_class, working_dir, expected_port, is_gs) = {
            let srvs = self.servers.lock();

            let chat_enabled = cfg_snapshot
                .servers
                .get("chat")
                .map(|s| s.enabled)
                .unwrap_or(false);
            let login_enabled = cfg_snapshot
                .servers
                .get("login")
                .map(|s| s.enabled)
                .unwrap_or(false);

            if name == "login" && chat_enabled {
                let chat_online = srvs
                    .get("chat")
                    .map(|s| s.status == ServerStatus::Online)
                    .unwrap_or(false);
                if !chat_online {
                    let err = "Inicialização Segura Bloqueada: O LoginServer requer que o ChatServer esteja 100% ONLINE.".to_string();
                    self.log_center.push(name, &format!("[Launcher] BLOQUEIO DE SEGURANÇA: {}", err));
                    return Err(err);
                }
            }

            let srv = srvs
                .get(name)
                .ok_or_else(|| format!("Servidor desconhecido: {}", name))?;

            if srv.is_gameserver {
                if login_enabled {
                    let login_online = srvs
                        .get("login")
                        .map(|s| s.status == ServerStatus::Online)
                        .unwrap_or(false);
                    if !login_online {
                        let err = "Inicialização Segura Bloqueada: Os GameServers requerem que o LoginServer esteja 100% ONLINE.".to_string();
                        self.log_center.push(name, &format!("[Launcher] BLOQUEIO DE SEGURANÇA: {}", err));
                        return Err(err);
                    }
                }
                if chat_enabled {
                    let chat_online = srvs
                        .get("chat")
                        .map(|s| s.status == ServerStatus::Online)
                        .unwrap_or(false);
                    if !chat_online {
                        let err = "Inicialização Segura Bloqueada: Os GameServers requerem que o ChatServer esteja 100% ONLINE.".to_string();
                        self.log_center.push(name, &format!("[Launcher] BLOQUEIO DE SEGURANÇA: {}", err));
                        return Err(err);
                    }
                }
            }

            if srv.status == ServerStatus::Online || srv.status == ServerStatus::Starting {
                return Err(format!(
                    "O servidor {} já está em execução ou inicializando.",
                    name
                ));
            }

            let expected_port = srv
                .management_port
                .or_else(|| cfg_snapshot.resolve_server_port(name));

            (
                srv.java_exe.clone(),
                srv.jvm_args.clone(),
                srv.classpath.clone(),
                srv.main_class.clone(),
                srv.working_dir.clone(),
                expected_port,
                srv.is_gameserver,
            )
        };

        // Phase 2: Network port & Database checks executed OUTSIDE mutexes in blocking pool
        if let Some(port) = expected_port {
            let port_busy = tokio::task::spawn_blocking(move || is_port_in_use(port))
                .await
                .unwrap_or(false);
            if port_busy {
                let err = format!(
                    "A porta de rede {} do {} já está em uso por outro processo!",
                    port, name
                );
                self.log_center.push(name, &format!("[Launcher] ERRO: {}", err));
                return Err(err);
            }
        }

        // Automatically verify/create database & register GSID in LoginServer (zero manual setup!)
        let db_mgr = self.db_manager.clone();
        let lc_db = self.log_center.clone();
        let srv_name_owned = name.to_string();
        let cfg_for_db = cfg_snapshot.clone();
        let db_prep_res = tokio::task::spawn_blocking(move || {
            db_mgr.ensure_server_db_ready(&srv_name_owned, &cfg_for_db, &lc_db)
        })
        .await
        .map_err(|e| format!("Falha interna ao preparar banco: {}", e))?;

        if let Err(err) = db_prep_res {
            self.log_center
                .push(name, &format!("[Launcher] ERRO DE BANCO: {}", err));
            return Err(err);
        }

        // Phase 3: Mark Starting and spawn Java child process
        {
            let mut srvs = self.servers.lock();
            if let Some(srv) = srvs.get_mut(name) {
                if srv.status == ServerStatus::Online || srv.status == ServerStatus::Starting {
                    return Err(format!(
                        "O servidor {} já está em execução ou inicializando.",
                        name
                    ));
                }
                srv.status = ServerStatus::Starting;
                srv.user_stopped = false;
                srv.stopping_deadline = None;
            }
        }

        let mut cmd = Command::new(&java_exe);
        for arg in &jvm_args {
            cmd.arg(arg);
        }
        cmd.arg("-cp").arg(&classpath);
        cmd.arg(&main_class);
        cmd.current_dir(&working_dir);
        cmd.stdout(Stdio::piped());
        cmd.stderr(Stdio::piped());
        cmd.creation_flags(CREATE_NO_WINDOW);

        self.log_center.push(
            name,
            &format!(
                "[Launcher] Iniciando {} com Java [{}] e JVM: {:?}...",
                name, java_exe, jvm_args
            ),
        );

        match cmd.spawn() {
            Ok(mut child) => {
                let pid = child.id().unwrap_or(0);
                let stdout = child.stdout.take();
                let stderr = child.stderr.take();

                {
                    let mut srvs = self.servers.lock();
                    if let Some(srv) = srvs.get_mut(name) {
                        srv.child = Some(child);
                        srv.pid = Some(pid);
                        srv.status = ServerStatus::Starting;
                        srv.start_time = Some(Instant::now());
                        srv.cpu_percent = 0.0;
                        srv.memory_mb = 0.0;
                    }
                }

                self.log_center.push(
                    name,
                    &format!("[Launcher] {} inicializado com sucesso (PID: {})", name, pid),
                );

                let lc_out = self.log_center.clone();
                let name_out = name.to_string();
                if let Some(out) = stdout {
                    tokio::spawn(async move {
                        let mut reader = BufReader::new(out);
                        let mut buf = Vec::with_capacity(1024);
                        loop {
                            buf.clear();
                            match reader.read_until(b'\n', &mut buf).await {
                                Ok(0) => break,
                                Ok(_) => {
                                    let line = decode_process_output(&buf);
                                    if !line.trim().is_empty() {
                                        lc_out.push(&name_out, &line);
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                    });
                }

                let lc_err = self.log_center.clone();
                let name_err = name.to_string();
                if let Some(err) = stderr {
                    tokio::spawn(async move {
                        let mut reader = BufReader::new(err);
                        let mut buf = Vec::with_capacity(1024);
                        loop {
                            buf.clear();
                            match reader.read_until(b'\n', &mut buf).await {
                                Ok(0) => break,
                                Ok(_) => {
                                    let line = decode_process_output(&buf);
                                    if !line.trim().is_empty() {
                                        lc_err.push(&name_err, &line);
                                    }
                                }
                                Err(_) => break,
                            }
                        }
                    });
                }

                if let Some(port) = expected_port {
                    let readiness_timeout = if is_gs { 120 } else { 60 };
                    self.wait_for_readiness(name, port, readiness_timeout).await?;
                } else {
                    let mut srvs = self.servers.lock();
                    if let Some(srv) = srvs.get_mut(name) {
                        srv.status = ServerStatus::Online;
                    }
                }

                Ok(())
            }
            Err(e) => {
                {
                    let mut srvs = self.servers.lock();
                    if let Some(srv) = srvs.get_mut(name) {
                        srv.status = ServerStatus::Crashed;
                    }
                }
                let err_msg = format!("Falha ao iniciar {}: {}", name, e);
                self.log_center.push(name, &err_msg);
                Err(err_msg)
            }
        }
    }

    pub async fn stop_server(&self, name: &str) -> Result<(), String> {
        let child_to_kill = {
            let mut srvs = self.servers.lock();
            let srv = srvs
                .get_mut(name)
                .ok_or_else(|| format!("Servidor desconhecido: {}", name))?;

            if srv.status == ServerStatus::Offline && srv.child.is_none() {
                return Ok(());
            }

            srv.user_stopped = true;
            srv.status = ServerStatus::Stopping;
            srv.child.take()
        };

        if let Some(mut child) = child_to_kill {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }

        {
            let mut srvs = self.servers.lock();
            if let Some(s) = srvs.get_mut(name) {
                s.status = ServerStatus::Offline;
                s.pid = None;
                s.stopping_deadline = None;
                s.cpu_percent = 0.0;
                s.memory_mb = 0.0;
            }
        }

        self.log_center
            .push(name, &format!("[Launcher] {} finalizado com sucesso.", name));
        Ok(())
    }

    pub async fn restart_server(&self, name: &str) -> Result<(), String> {
        self.stop_server(name).await?;

        let self_clone = self.clone();
        let name_str = name.to_string();

        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(400)).await;
                let status = {
                    let srvs = self_clone.servers.lock();
                    srvs.get(&name_str)
                        .map(|s| s.status.clone())
                        .unwrap_or(ServerStatus::Offline)
                };
                if status == ServerStatus::Offline {
                    break;
                }
            }

            tokio::time::sleep(Duration::from_secs(1)).await;
            let _ = self_clone.start_server(&name_str).await;
        });

        Ok(())
    }

    /// Gracefully stops ALL active GameServers dynamically (regardless of how many are active),
    /// then stops LoginServer, then stops ChatServer.
    pub async fn graceful_shutdown(&self) {
        self.log_center.push(
            "launcher",
            "[Launcher] Encerrando todos os servidores graciosamente com segurança...",
        );

        let running_gameservers: Vec<String> = {
            let srvs = self.servers.lock();
            let mut list: Vec<(u32, String)> = srvs
                .iter()
                .filter(|(_, s)| {
                    s.is_gameserver && (s.status != ServerStatus::Offline || s.child.is_some())
                })
                .map(|(k, s)| (s.gsid.unwrap_or(u32::MAX), k.clone()))
                .collect();
            list.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
            list.into_iter().map(|(_, k)| k).collect()
        };

        if !running_gameservers.is_empty() {
            self.log_center.push(
                "launcher",
                &format!(
                    "[Launcher] [1/3] Finalizando GameServers ativos ({})...",
                    running_gameservers.join(", ")
                ),
            );
            for gs_key in &running_gameservers {
                let _ = self.stop_server(gs_key).await;
            }
        }

        self.log_center
            .push("launcher", "[Launcher] [2/3] Finalizando LoginServer...");
        let _ = self.stop_server("login").await;

        self.log_center
            .push("launcher", "[Launcher] [3/3] Finalizando ChatServer...");
        let _ = self.stop_server("chat").await;

        // Safety sweep for any remaining child handles
        let mut children_to_kill = Vec::new();
        {
            let mut srvs = self.servers.lock();
            for srv in srvs.values_mut() {
                if let Some(child) = srv.child.take() {
                    children_to_kill.push(child);
                }
                srv.status = ServerStatus::Offline;
                srv.pid = None;
                srv.stopping_deadline = None;
                srv.cpu_percent = 0.0;
                srv.memory_mb = 0.0;
            }
        }

        for mut child in children_to_kill {
            let _ = child.kill().await;
            let _ = child.wait().await;
        }

        self.log_center.push(
            "launcher",
            "[Launcher] Todos os servidores foram encerrados com sucesso.",
        );
    }

    /// Non-blocking async TCP readiness poll until listener port responds or process exits.
    pub async fn wait_for_readiness(
        &self,
        name: &str,
        port: u16,
        timeout_secs: u64,
    ) -> Result<(), String> {
        let deadline = Instant::now() + Duration::from_secs(timeout_secs);
        let check_addr = std::net::SocketAddr::from(([127, 0, 0, 1], port));

        while Instant::now() < deadline {
            {
                let mut srvs = self.servers.lock();
                if let Some(srv) = srvs.get_mut(name) {
                    if srv.user_stopped || srv.status == ServerStatus::Stopping {
                        return Err(format!("Inicialização de {} cancelada pelo usuário.", name));
                    }
                    if let Some(child) = srv.child.as_mut() {
                        if let Ok(Some(status)) = child.try_wait() {
                            srv.child = None;
                            srv.pid = None;
                            srv.status = ServerStatus::Crashed;
                            let msg = format!(
                                "O processo {} encerrou abruptamente com status {:?}",
                                name, status
                            );
                            self.log_center
                                .push(name, &format!("[Launcher] ERRO: {}", msg));
                            return Err(msg);
                        }
                    }
                }
            }

            if tokio::time::timeout(
                Duration::from_millis(250),
                tokio::net::TcpStream::connect(check_addr),
            )
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false)
            {
                {
                    let mut srvs = self.servers.lock();
                    if let Some(srv) = srvs.get_mut(name) {
                        srv.status = ServerStatus::Online;
                    }
                }
                self.log_center.push(
                    name,
                    &format!(
                        "[Launcher] {} confirmado 100% ONLINE e respondendo na porta {}.",
                        name, port
                    ),
                );
                return Ok(());
            }

            tokio::time::sleep(Duration::from_millis(500)).await;
        }

        {
            let mut srvs = self.servers.lock();
            if let Some(srv) = srvs.get_mut(name) {
                srv.status = ServerStatus::Crashed;
            }
        }
        let msg = format!(
            "Timeout de prontidão: {} não respondeu na porta {} após {}s",
            name, port, timeout_secs
        );
        self.log_center
            .push(name, &format!("[Launcher] ERRO: {}", msg));
        Err(msg)
    }

    /// Dynamic Multi-GameServer Sequential Orchestrator driven 100% by `Config/config.json`.
    /// Order: CS -> LS -> ALL enabled GameServers sorted by GSID (1, 2, 3, ...).
    pub async fn start_all_servers_sequentially(&self) {
        // Ensure orphans are cleaned up before checking ports
        let sup_orphan = self.clone();
        let _ = tokio::task::spawn_blocking(move || sup_orphan.ensure_orphans_purged_once()).await;

        // Reload any edits made directly to Config/config.json
        self.sync_config_from_disk_if_changed();
        let cfg = self.get_config();

        self.log_center.push(
            "launcher",
            "================================================================================",
        );
        self.log_center.push(
            "launcher",
            "[ORQUESTRADOR] Iniciando orquestração inteligente de inicialização...",
        );
        self.log_center.push(
            "launcher",
            "[ORQUESTRADOR] Etapa 1: Preparação e migração automática do banco de dados...",
        );

        let db_mgr = self.db_manager.clone();
        let cfg_for_db = cfg.clone();
        let lc_for_db = self.log_center.clone();
        let db_res = tokio::task::spawn_blocking(move || {
            db_mgr.prepare_databases_orchestration(&cfg_for_db, &lc_for_db)
        })
        .await
        .map_err(|e| format!("Erro interno na task de banco: {}", e))
        .and_then(|r| r);

        if let Err(e) = db_res {
            self.log_center.push(
                "launcher",
                &format!(
                    "[ORQUESTRADOR] ABORTANDO: Falha na preparação do banco de dados: {}",
                    e
                ),
            );
            return;
        }

        let active_keys = cfg.ordered_server_keys(true);
        let total_steps = active_keys.len();
        let step_delay_ms = (cfg.launcher.start_sequence_delay_seconds.clamp(1, 30)) * 200;

        self.log_center.push(
            "launcher",
            &format!(
                "[ORQUESTRADOR] Etapa 2: Inicialização sequencial ({} serviços habilitados: [{}])...",
                total_steps,
                active_keys.join(", ")
            ),
        );

        for (idx, srv_id) in active_keys.iter().enumerate() {
            let step_num = idx + 1;
            let sc = match cfg.servers.get(srv_id) {
                Some(s) => s,
                None => continue,
            };
            let port = cfg.resolve_server_port(srv_id).unwrap_or(0);
            let label = match sc.gsid {
                Some(id) => format!("{} (GSID {})", sc.label, id),
                None => sc.label.clone(),
            };

            self.log_center.push(
                "launcher",
                &format!(
                    "[ORQUESTRADOR] [{}/{}] Iniciando e validando {} (porta {})...",
                    step_num, total_steps, label, port
                ),
            );

            if let Err(e) = self.start_server(srv_id).await {
                self.log_center.push(
                    "launcher",
                    &format!(
                        "[ORQUESTRADOR] ERRO FATAL: {} não pôde ser iniciado: {}",
                        label, e
                    ),
                );
                self.log_center.push(
                    "launcher",
                    "[ORQUESTRADOR] ABORTANDO ORQUESTRAÇÃO: Os serviços subsequentes NÃO serão iniciados por segurança.",
                );
                return;
            }

            self.log_center.push(
                "launcher",
                &format!(
                    "[ORQUESTRADOR] [OK] {} 100% operacional na porta {}!",
                    label, port
                ),
            );
            if step_num < total_steps {
                tokio::time::sleep(Duration::from_millis(step_delay_ms)).await;
            }
        }

        self.log_center.push(
            "launcher",
            "[ORQUESTRADOR] Todos os servidores habilitados inicializados com sucesso!",
        );
        self.log_center.push(
            "launcher",
            "================================================================================",
        );
    }

    pub fn spawn_crash_monitor(&self) {
        let self_clone = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_millis(1000)).await;
                let mut crashed_servers = Vec::new();

                {
                    let mut srvs = self_clone.servers.lock();
                    for (name, srv) in srvs.iter_mut() {
                        if let Some(child) = srv.child.as_mut() {
                            if let Ok(Some(status)) = child.try_wait() {
                                srv.child = None;
                                srv.pid = None;
                                srv.stopping_deadline = None;
                                srv.cpu_percent = 0.0;
                                srv.memory_mb = 0.0;

                                if srv.user_stopped {
                                    srv.status = ServerStatus::Offline;
                                    self_clone.log_center.push(
                                        name,
                                        "[Launcher] Servidor finalizado voluntariamente.",
                                    );
                                } else {
                                    srv.status = ServerStatus::Crashed;
                                    self_clone.log_center.push(
                                        name,
                                        &format!(
                                            "[Launcher] CRASH DETECTADO: Processo encerrou com status {:?}",
                                            status
                                        ),
                                    );
                                    crashed_servers.push(name.clone());
                                }
                            }
                        }
                    }
                }

                for name in crashed_servers {
                    let sup = self_clone.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(2000)).await;
                        // Only auto-restart if still enabled in config.json
                        let still_enabled = sup
                            .config
                            .read()
                            .servers
                            .get(&name)
                            .map(|s| s.enabled)
                            .unwrap_or(false);
                        if still_enabled {
                            let _ = sup.start_server(&name).await;
                        }
                    });
                }
            }
        });
    }

    /// Spawns lightweight background refresh tasks for:
    /// - Metrics sampling (1s, targeted PIDs only, ZERO MySQL I/O)
    /// - External `Config/config.json` mtime auto-reload (2s, cheap `stat`)
    /// - Online player count refresh (5s, ONLY when at least one GameServer is `Online`)
    /// - DB summaries refresh (30s, offloaded to blocking pool)
    pub fn spawn_metrics_sampler(&self) {
        let sup_metrics = self.clone();
        tokio::spawn(async move {
            let mut tick: u64 = 0;
            loop {
                tokio::time::sleep(Duration::from_millis(1000)).await;
                tick = tick.wrapping_add(1);

                sup_metrics.sample_metrics();

                // Check for external edits to Config/config.json every 2 seconds
                if tick % 2 == 0 {
                    sup_metrics.sync_config_from_disk_if_changed();
                }

                // Refresh online player count every 5s ONLY when at least 1 GameServer is Online
                if tick % 5 == 0 {
                    let online_gs_db_keys = sup_metrics.online_gameserver_db_keys();
                    if !online_gs_db_keys.is_empty() {
                        let db = sup_metrics.db_manager.clone();
                        let _ = tokio::task::spawn_blocking(move || {
                            db.refresh_online_players_for_servers(&online_gs_db_keys);
                        })
                        .await;
                    } else {
                        sup_metrics
                            .db_manager
                            .refresh_online_players_for_servers(&[]);
                    }
                }

                // Refresh DB summaries every 30s asynchronously (never blocking /api/metrics)
                if tick % 30 == 0 {
                    let db = sup_metrics.db_manager.clone();
                    let _ = tokio::task::spawn_blocking(move || {
                        let _ = db.get_all_summaries();
                    })
                    .await;
                }
            }
        });
    }

    fn online_gameserver_db_keys(&self) -> Vec<String> {
        let cfg = self.config.read();
        let srvs = self.servers.lock();
        srvs.iter()
            .filter(|(_, s)| s.is_gameserver && s.status == ServerStatus::Online)
            .map(|(k, _)| cfg.resolve_server_db_key(k))
            .collect()
    }

    fn sample_metrics(&self) {
        let num_cpus = self.num_cpus;

        let pids_to_refresh: Vec<u32> = {
            let srvs = self.servers.lock();
            let mut list = Vec::with_capacity(srvs.len() + 1);
            for srv in srvs.values() {
                if let Some(pid) = srv.pid {
                    list.push(pid);
                }
            }
            list.push(self.launcher_pid);
            list
        };

        let (total_cpu, total_mem, login_cpu, login_mem, game_cpu, game_mem, chat_cpu, chat_mem, launcher_cpu, launcher_mem) = {
            let mut sys = self.system.lock();
            let proc_kind = ProcessRefreshKind::nothing().with_cpu().with_memory();
            let pids: Vec<Pid> = pids_to_refresh.iter().map(|&p| Pid::from_u32(p)).collect();
            sys.refresh_processes_specifics(ProcessesToUpdate::Some(&pids), true, proc_kind);
            sys.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());

            let mut srvs = self.servers.lock();
            let mut total_cpu = 0.0f32;
            let mut total_mem = 0.0f32;
            let mut login_cpu = 0.0f32;
            let mut login_mem = 0.0f32;
            let mut game_cpu = 0.0f32;
            let mut game_mem = 0.0f32;
            let mut chat_cpu = 0.0f32;
            let mut chat_mem = 0.0f32;

            for (name, srv) in srvs.iter_mut() {
                if srv.status != ServerStatus::Online && srv.status != ServerStatus::Starting {
                    srv.cpu_percent = 0.0;
                    srv.memory_mb = 0.0;
                    continue;
                }

                if let Some(pid_u32) = srv.pid {
                    if let Some(proc) = sys.process(Pid::from_u32(pid_u32)) {
                        let cpu = (proc.cpu_usage() / num_cpus).clamp(0.0, 100.0);
                        let mem = proc.memory() as f32 / (1024.0 * 1024.0);

                        srv.cpu_percent = cpu;
                        srv.memory_mb = mem;

                        srv.cpu_history.push_back(cpu);
                        if srv.cpu_history.len() > MAX_HISTORY_POINTS {
                            srv.cpu_history.pop_front();
                        }

                        total_cpu += cpu;
                        total_mem += mem;

                        if name == "login" {
                            login_cpu = cpu;
                            login_mem = mem;
                        } else if name == "chat" {
                            chat_cpu = cpu;
                            chat_mem = mem;
                        } else if srv.is_gameserver {
                            game_cpu += cpu;
                            game_mem += mem;
                        }
                    } else {
                        srv.cpu_percent = 0.0;
                        srv.memory_mb = 0.0;
                    }
                } else {
                    srv.cpu_percent = 0.0;
                    srv.memory_mb = 0.0;
                }
            }

            let (launcher_cpu, launcher_mem) =
                if let Some(proc) = sys.process(Pid::from_u32(self.launcher_pid)) {
                    (
                        (proc.cpu_usage() / num_cpus).clamp(0.0, 100.0),
                        proc.memory() as f32 / (1024.0 * 1024.0),
                    )
                } else {
                    (0.0, 0.0)
                };

            (
                total_cpu,
                total_mem,
                login_cpu,
                login_mem,
                game_cpu,
                game_mem,
                chat_cpu,
                chat_mem,
                launcher_cpu,
                launcher_mem,
            )
        };

        // Read cached player count with ZERO MySQL I/O
        let players_count = self.db_manager.get_cached_online_players().len();
        let now_str = chrono::Local::now().format("%H:%M:%S").to_string();

        let mut hist = self.history.lock();
        hist.push_back(HistoryPoint {
            timestamp: now_str,
            total_cpu: (total_cpu + launcher_cpu).clamp(0.0, 100.0),
            total_mem_mb: total_mem + launcher_mem,
            login_cpu,
            game_cpu,
            chat_cpu,
            launcher_cpu,
            login_mem_mb: login_mem,
            game_mem_mb: game_mem,
            chat_mem_mb: chat_mem,
            launcher_mem_mb: launcher_mem,
            players_count,
        });
        if hist.len() > MAX_HISTORY_POINTS {
            hist.pop_front();
        }
    }

    /// Ultra-fast lock-minimal snapshot for `GET /api/metrics` (<0.1ms, ZERO network/DB I/O!).
    pub fn get_dashboard_state(&self) -> DashboardState {
        let cfg = self.config.read();
        let enabled_keys = cfg.ordered_server_keys(true);
        let http_port = cfg.gui.http_port;
        drop(cfg);

        let mut server_metrics = Vec::with_capacity(enabled_keys.len());
        let mut total_cpu = 0.0f32;
        let mut total_mem = 0.0f32;

        {
            let srvs = self.servers.lock();
            let now = Instant::now();
            for id in &enabled_keys {
                if let Some(srv) = srvs.get(id) {
                    let cpu = srv.cpu_percent;
                    let mem = srv.memory_mb;
                    total_cpu += cpu;
                    total_mem += mem;

                    let uptime = srv.start_time.map(|t| t.elapsed().as_secs()).unwrap_or(0);
                    let avg_cpu = if srv.cpu_history.is_empty() {
                        0.0
                    } else {
                        srv.cpu_history.iter().sum::<f32>() / srv.cpu_history.len() as f32
                    };
                    let min_cpu = srv.cpu_history.iter().copied().fold(f32::INFINITY, f32::min);
                    let max_cpu = srv
                        .cpu_history
                        .iter()
                        .copied()
                        .fold(f32::NEG_INFINITY, f32::max);
                    let countdown = srv.stopping_deadline.map(|dl| {
                        if dl > now {
                            (dl - now).as_secs()
                        } else {
                            0
                        }
                    });

                    server_metrics.push(ServerMetrics {
                        name: srv.name.clone(),
                        label: srv.label.clone(),
                        tag: srv.tag.clone(),
                        gsid: srv.gsid,
                        is_gameserver: srv.is_gameserver,
                        db_name: srv.db_name.clone(),
                        port: srv.management_port,
                        jvm_heap: srv.jvm_heap.clone(),
                        color: srv.color.clone(),
                        status: srv.status.clone(),
                        pid: srv.pid,
                        uptime_secs: uptime,
                        cpu_percent: cpu,
                        memory_mb: mem,
                        min_cpu: if min_cpu.is_finite() { min_cpu } else { 0.0 },
                        max_cpu: if max_cpu.is_finite() { max_cpu } else { 0.0 },
                        avg_cpu,
                        trend: if cpu > avg_cpu {
                            "up".to_string()
                        } else {
                            "down".to_string()
                        },
                        countdown_secs: countdown,
                    });
                }
            }
        }

        let (launcher_cpu, launcher_mem, os_total_mem, os_used_mem) = {
            let sys = self.system.lock();
            let (lc, lm) = if let Some(proc) = sys.process(Pid::from_u32(self.launcher_pid)) {
                (
                    (proc.cpu_usage() / self.num_cpus).clamp(0.0, 100.0),
                    proc.memory() as f32 / (1024.0 * 1024.0),
                )
            } else {
                (0.0, 0.0)
            };
            (
                lc,
                lm,
                sys.total_memory() as f32 / (1024.0 * 1024.0),
                sys.used_memory() as f32 / (1024.0 * 1024.0),
            )
        };

        let history_vec: Vec<HistoryPoint> = self.history.lock().iter().cloned().collect();

        // Pure in-memory cached DB summaries & player counts (NEVER blocks HTTP thread!)
        let db_summaries = self.db_manager.get_cached_summaries();
        let gs_summary = db_summaries
            .iter()
            .find(|d| d.id == "gameforge" || d.id == "gs")
            .or_else(|| db_summaries.first());

        let legacy_database = if let Some(gs) = gs_summary {
            DatabaseMetrics {
                is_connected: gs.is_connected,
                engine: gs.engine.clone(),
                host: gs.host.clone(),
                port: gs.port,
                db_name: gs.db_name.clone(),
                user: gs.user.clone(),
                total_tables: gs.total_tables,
                total_rows: gs.total_rows,
            }
        } else {
            DatabaseMetrics {
                is_connected: false,
                engine: "MySQL".to_string(),
                host: "N/A".to_string(),
                port: 3306,
                db_name: "N/A".to_string(),
                user: "N/A".to_string(),
                total_tables: 0,
                total_rows: 0,
            }
        };

        let online_players_count = self.db_manager.get_cached_online_players().len();

        DashboardState {
            launcher_pid: self.launcher_pid,
            launcher_cpu,
            launcher_memory_mb: launcher_mem,
            total_cpu: (total_cpu + launcher_cpu).clamp(0.0, 100.0),
            total_memory_mb: total_mem + launcher_mem,
            uptime_secs: self.start_time.elapsed().as_secs(),
            local_ip: self.cached_local_ip.clone(),
            http_port,
            servers: server_metrics,
            history: history_vec,
            online_players_count,
            database: legacy_database,
            databases: db_summaries,
            os_total_memory_mb: os_total_mem,
            os_used_memory_mb: os_used_mem,
            subsystems: Vec::new(),
        }
    }

    pub fn db_manager(&self) -> &DbManagerMulti {
        &self.db_manager
    }

    pub fn get_online_players(&self) -> Vec<OnlinePlayerInfo> {
        let keys = self.online_gameserver_db_keys();
        if keys.is_empty() {
            return Vec::new();
        }
        self.db_manager.refresh_online_players_for_servers(&keys)
    }

    pub fn get_tray_tooltip_text(&self) -> String {
        let enabled_keys = self.config.read().ordered_server_keys(true);
        let total = enabled_keys.len();
        let srvs = self.servers.lock();
        let active = enabled_keys
            .iter()
            .filter(|k| {
                srvs.get(*k)
                    .map(|s| s.status == ServerStatus::Online)
                    .unwrap_or(false)
            })
            .count();
        format!(
            "Aion Classic - EMULADOR\nServidores Ativos: {}/{}",
            active, total
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{save_config, RootConfig};

    fn make_temp_supervisor(cfg: RootConfig, name: &str) -> (Supervisor, PathBuf) {
        let unique = SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("aion_sup_{}_{}", name, unique));
        let cfg_dir = dir.join("Config");
        std::fs::create_dir_all(&cfg_dir).unwrap();
        let cfg_path = cfg_dir.join("config.json");
        save_config(&cfg_path.to_string_lossy(), &cfg).unwrap();

        let log_dir = dir.join("logs");
        let log_str = log_dir.to_string_lossy().to_string();
        let lc = LogCenter::new(7, &log_str, &log_str, &log_str);
        let db = DbManagerMulti::new_lazy(&cfg.databases, Some(&cfg.database), true);
        let sup = Supervisor::new(cfg, lc, db, cfg_path, true);
        (sup, dir)
    }

    #[test]
    fn test_resolve_java_binary() {
        let bin = resolve_java_binary("java", "java-deployment");
        assert!(!bin.contains("1.8"), "Must NOT resolve to obsolete JDK 8: {}", bin);
        assert!(!bin.is_empty(), "Java binary must not be empty");
    }

    #[test]
    fn test_default_preset_gameforge_only() {
        let cfg = RootConfig::default();
        assert!(cfg.servers.get("gameforge").unwrap().enabled);
        assert!(!cfg.servers.get("remake").unwrap().enabled);
        assert!(!cfg.servers.get("battleroyale").unwrap().enabled);
        assert_eq!(cfg.servers.get("gameforge").unwrap().jvm_args[0], "-Xms1G");
        assert_eq!(cfg.servers.get("gameforge").unwrap().jvm_args[1], "-Xmx4G");
        assert_eq!(cfg.ordered_server_keys(true), vec!["chat", "login", "gameforge"]);
    }

    #[test]
    fn test_scenario_a_all_servers_enabled() {
        let mut cfg = RootConfig::default();
        cfg.servers.get_mut("gameforge").unwrap().enabled = true;
        cfg.servers.get_mut("remake").unwrap().enabled = true;
        cfg.servers.get_mut("battleroyale").unwrap().enabled = true;

        assert_eq!(
            cfg.ordered_server_keys(true),
            vec!["chat", "login", "gameforge", "remake", "battleroyale"]
        );
        assert_eq!(cfg.servers.get("gameforge").unwrap().gsid, Some(1));
        assert_eq!(cfg.servers.get("remake").unwrap().gsid, Some(2));
        assert_eq!(cfg.servers.get("battleroyale").unwrap().gsid, Some(3));
        assert_eq!(cfg.servers.get("gameforge").unwrap().management_port, Some(7777));
        assert_eq!(cfg.servers.get("remake").unwrap().management_port, Some(7778));
        assert_eq!(cfg.servers.get("battleroyale").unwrap().management_port, Some(7779));
    }

    #[test]
    fn test_scenario_b_gameforge_and_remake_only() {
        let mut cfg = RootConfig::default();
        cfg.servers.get_mut("gameforge").unwrap().enabled = true;
        cfg.servers.get_mut("remake").unwrap().enabled = true;
        cfg.servers.get_mut("battleroyale").unwrap().enabled = false;

        let order = cfg.ordered_server_keys(true);
        assert_eq!(order, vec!["chat", "login", "gameforge", "remake"]);
        assert!(!order.contains(&"battleroyale".to_string()));
    }

    #[test]
    fn test_scenario_c_gameforge_and_battleroyale_only() {
        let mut cfg = RootConfig::default();
        cfg.servers.get_mut("gameforge").unwrap().enabled = true;
        cfg.servers.get_mut("remake").unwrap().enabled = false;
        cfg.servers.get_mut("battleroyale").unwrap().enabled = true;

        let order = cfg.ordered_server_keys(true);
        assert_eq!(order, vec!["chat", "login", "gameforge", "battleroyale"]);
        assert!(!order.contains(&"remake".to_string()));
    }

    #[test]
    fn test_scenario_d_remake_and_battleroyale_only() {
        let mut cfg = RootConfig::default();
        cfg.servers.get_mut("gameforge").unwrap().enabled = false;
        cfg.servers.get_mut("remake").unwrap().enabled = true;
        cfg.servers.get_mut("battleroyale").unwrap().enabled = true;

        let order = cfg.ordered_server_keys(true);
        assert_eq!(order, vec!["chat", "login", "remake", "battleroyale"]);
        assert!(!order.contains(&"gameforge".to_string()));
    }

    #[test]
    fn test_hot_reload_config_json_toggles_multiple_gameservers_instantly() {
        let cfg = RootConfig::default();
        let (sup, dir) = make_temp_supervisor(cfg.clone(), "hot_reload");

        // Initially only CS + LS + GameForge (3 servers)
        let st1 = sup.get_dashboard_state();
        let names1: Vec<String> = st1.servers.iter().map(|s| s.name.clone()).collect();
        assert_eq!(names1, vec!["chat", "login", "gameforge"]);
        assert!(sup.get_tray_tooltip_text().contains("0/3"));

        // Toggle Remake & BattleRoyale to true in config.json (zero extra steps)
        let mut cfg2 = cfg;
        cfg2.servers.get_mut("remake").unwrap().enabled = true;
        cfg2.servers.get_mut("battleroyale").unwrap().enabled = true;
        sup.reload_config(cfg2.clone(), true);

        let st2 = sup.get_dashboard_state();
        let names2: Vec<String> = st2.servers.iter().map(|s| s.name.clone()).collect();
        assert_eq!(names2, vec!["chat", "login", "gameforge", "remake", "battleroyale"]);
        assert!(sup.get_tray_tooltip_text().contains("0/5"));

        // Disable GameForge, keep Remake + BattleRoyale active (4 servers)
        let mut cfg3 = cfg2;
        cfg3.servers.get_mut("gameforge").unwrap().enabled = false;
        sup.reload_config(cfg3, true);

        let st3 = sup.get_dashboard_state();
        let names3: Vec<String> = st3.servers.iter().map(|s| s.name.clone()).collect();
        assert_eq!(names3, vec!["chat", "login", "remake", "battleroyale"]);
        assert!(sup.get_tray_tooltip_text().contains("0/4"));

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn test_supervisor_startup_and_dashboard_snapshot_are_non_blocking() {
        let start = Instant::now();
        let (sup, dir) = make_temp_supervisor(RootConfig::default(), "fast_boot");
        let init_elapsed = start.elapsed();

        let snap_start = Instant::now();
        let state = sup.get_dashboard_state();
        let snap_elapsed = snap_start.elapsed();

        assert!(
            init_elapsed < Duration::from_millis(250),
            "Supervisor::new must not block startup (took {:?})",
            init_elapsed
        );
        assert!(
            snap_elapsed < Duration::from_millis(50),
            "get_dashboard_state must be instant with zero DB I/O (took {:?})",
            snap_elapsed
        );
        assert_eq!(state.servers.len(), 3);

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn test_external_config_json_disk_edit_auto_reloads_gameservers() {
        let cfg = RootConfig::default();
        let (sup, dir) = make_temp_supervisor(cfg.clone(), "disk_watch");
        assert_eq!(sup.get_dashboard_state().servers.len(), 3);

        // Simulate user editing Config/config.json in a text editor (false -> true)
        std::thread::sleep(Duration::from_millis(30));
        let mut updated = cfg;
        updated.servers.get_mut("remake").unwrap().enabled = true;
        let cfg_path = dir.join("Config").join("config.json");
        save_config(&cfg_path.to_string_lossy(), &updated).unwrap();

        // Force mtime difference in case filesystem timestamp granularity is coarse
        let reloaded = sup.sync_config_from_disk_if_changed();
        if !reloaded {
            // If OS mtime resolution matched the same millisecond, clear cached mtime and re-check
            *sup.config_mtime.lock() = None;
            assert!(sup.sync_config_from_disk_if_changed());
        }

        let names: Vec<String> = sup
            .get_dashboard_state()
            .servers
            .into_iter()
            .map(|s| s.name)
            .collect();
        assert_eq!(names, vec!["chat", "login", "gameforge", "remake"]);

        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn test_properties_manager_backup_creation() {
        use crate::properties_manager::PropertiesManager;

        let temp_dir = std::env::temp_dir().join(format!(
            "aion_test_pm_{}",
            SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let target_file = temp_dir.join("test.properties");
        std::fs::write(
            &target_file,
            "# Comment line\r\nserver.id = 1\r\nserver.name = Original\r\n",
        )
        .unwrap();

        let mut updates = HashMap::new();
        updates.insert("server.id".to_string(), "2".to_string());
        updates.insert("server.name".to_string(), "Updated".to_string());

        let res = PropertiesManager::save_file(&target_file.to_string_lossy(), &updates);
        assert!(res.is_ok(), "Failed to save properties file: {:?}", res.err());

        let save_result = res.unwrap();
        assert!(std::path::Path::new(&save_result.backup_path).exists());
        let bak_content = std::fs::read_to_string(&save_result.backup_path).unwrap();
        assert!(bak_content.contains("server.id = 1"));

        let read_back =
            PropertiesManager::read_file(&target_file.to_string_lossy(), Some("test")).unwrap();
        assert_eq!(
            read_back
                .items
                .iter()
                .find(|i| i.key == "server.id")
                .unwrap()
                .value,
            "2"
        );
        assert_eq!(
            read_back
                .items
                .iter()
                .find(|i| i.key == "server.name")
                .unwrap()
                .value,
            "Updated"
        );

        let _ = std::fs::remove_dir_all(&temp_dir);
    }
}
