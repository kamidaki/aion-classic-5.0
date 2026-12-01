use eg_core::{
    EgError, EgResult, TaskCancellation, find_in_path, hidden_command, kill_process_tree,
};
use serde::{Deserialize, Serialize};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct JavaToolchainStatus {
    pub jdk25_home: Option<String>,
    pub javac_path: Option<String>,
    pub maven_path: Option<String>,
    pub git_path: Option<String>,
    pub rea_path: Option<String>,
    pub ready_for_java25_maven: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildResult {
    pub success: bool,
    pub exit_code: i32,
    pub command_summary: String,
    pub jdk_used: String,
    pub duration_ms: u64,
    pub stdout: String,
    pub stderr: String,
    pub compiler_errors: Vec<String>,
}

/// Discovers JDK 25 (prioritizing `jdk-25*` even when host `JAVA_HOME` points to JDK 21),
/// Apache Maven, Git, and REA CLI using pure-Rust PATH/filesystem lookup (ZERO subprocesses,
/// ZERO CMD windows).
pub fn detect_toolchain() -> JavaToolchainStatus {
    let jdk25_home = find_jdk25_home();
    let javac_path = jdk25_home
        .as_ref()
        .map(|h| h.join("bin").join("javac.exe"))
        .filter(|p| p.is_file());
    let maven_path = find_maven_executable();
    let git_path = find_in_path("git").map(|p| p.display().to_string());
    let rea_path = find_in_path("rea").map(|p| p.display().to_string());

    let ready = jdk25_home.is_some() && maven_path.is_some();
    JavaToolchainStatus {
        jdk25_home: jdk25_home.map(|p| p.display().to_string()),
        javac_path: javac_path.map(|p| p.display().to_string()),
        maven_path: maven_path.map(|p| p.display().to_string()),
        git_path,
        rea_path,
        ready_for_java25_maven: ready,
    }
}

pub fn find_jdk25_home() -> Option<PathBuf> {
    if let Ok(entries) = std::fs::read_dir(r"C:\Program Files\Java") {
        let mut candidates: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| {
                p.is_dir()
                    && p.file_name()
                        .and_then(|n| n.to_str())
                        .map(|n| n.to_ascii_lowercase().starts_with("jdk-25"))
                        .unwrap_or(false)
                    && p.join("bin").join("javac.exe").is_file()
            })
            .collect();
        candidates.sort();
        if let Some(best) = candidates.pop() {
            return Some(best);
        }
    }
    if let Ok(jh) = std::env::var("JAVA_HOME") {
        let p = PathBuf::from(jh);
        if p.join("bin").join("javac.exe").is_file() {
            return Some(p);
        }
    }
    None
}

pub fn find_maven_executable() -> Option<PathBuf> {
    let known = [
        PathBuf::from(r"C:\apache-maven-3.9.9\bin\mvn.cmd"),
        PathBuf::from(r"C:\Program Files\Apache\maven\bin\mvn.cmd"),
    ];
    for k in known {
        if k.is_file() {
            return Some(k);
        }
    }
    find_in_path("mvn.cmd").or_else(|| find_in_path("mvn"))
}

/// Runs a Maven goal (e.g., `compile`, `test-compile`, `test`, `package -DskipTests`)
/// invisibly in the background (`CREATE_NO_WINDOW`) forcing `JAVA_HOME` to JDK 25.
pub fn run_maven_goal(project_dir: &Path, goals: &[&str]) -> EgResult<BuildResult> {
    run_maven_goal_cancellable(project_dir, goals, None)
}

/// Cancellable, hidden-window Maven runner. Drains stdout/stderr on dedicated reader threads
/// so large Maven outputs never deadlock pipe buffers, and kills the entire process tree on cancel.
pub fn run_maven_goal_cancellable(
    project_dir: &Path,
    goals: &[&str],
    cancel: Option<&TaskCancellation>,
) -> EgResult<BuildResult> {
    let jdk = find_jdk25_home().ok_or_else(|| EgError::Integration {
        tool: "JDK 25".into(),
        message: "JDK 25 não encontrado em C:\\Program Files\\Java".into(),
    })?;
    let mvn = find_maven_executable().ok_or_else(|| EgError::Integration {
        tool: "Maven".into(),
        message: "Executável mvn.cmd não encontrado".into(),
    })?;

    let started = Instant::now();
    let mut cmd = hidden_command("cmd");
    cmd.arg("/C").arg(&mvn).args(goals);
    cmd.current_dir(project_dir)
        .env("JAVA_HOME", &jdk)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| EgError::Integration {
        tool: "Maven".into(),
        message: format!("Falha ao executar Maven: {e}"),
    })?;

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();

    let stdout_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut r) = stdout_pipe {
            let _ = r.read_to_end(&mut buf);
        }
        buf
    });
    let stderr_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut r) = stderr_pipe {
            let _ = r.read_to_end(&mut buf);
        }
        buf
    });

    let status = loop {
        if cancel.map(|c| c.is_cancelled()).unwrap_or(false) {
            let pid = child.id();
            kill_process_tree(pid);
            let _ = child.kill();
            let _ = child.wait();
            let _ = stdout_handle.join();
            let _ = stderr_handle.join();
            return Err(EgError::Cancelled);
        }
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
            Err(e) => {
                return Err(EgError::Integration {
                    tool: "Maven".into(),
                    message: format!("Erro aguardando Maven: {e}"),
                });
            }
        }
    };

    let stdout_bytes = stdout_handle.join().unwrap_or_default();
    let stderr_bytes = stderr_handle.join().unwrap_or_default();
    let stdout = String::from_utf8_lossy(&stdout_bytes).to_string();
    let stderr = String::from_utf8_lossy(&stderr_bytes).to_string();
    let compiler_errors: Vec<String> = stdout
        .lines()
        .chain(stderr.lines())
        .filter(|l| l.contains("[ERROR]") || l.contains("error:"))
        .take(50)
        .map(|s| s.trim().to_string())
        .collect();

    Ok(BuildResult {
        success: status.success(),
        exit_code: status.code().unwrap_or(-1),
        command_summary: format!("mvn {} (dir={})", goals.join(" "), project_dir.display()),
        jdk_used: jdk.display().to_string(),
        duration_ms: started.elapsed().as_millis() as u64,
        stdout,
        stderr,
        compiler_errors,
    })
}

/// Runs an isolated external tool process invisibly in the background (`CREATE_NO_WINDOW`)
/// with explicit JSON stdin/stdout contract and strict timeout.
pub fn run_isolated_json_tool(
    executable: &Path,
    args: &[String],
    input_json: &serde_json::Value,
    timeout: Duration,
) -> EgResult<serde_json::Value> {
    if !executable.is_file() {
        return Err(EgError::Integration {
            tool: executable.display().to_string(),
            message: "Executável externo não encontrado".into(),
        });
    }
    let mut cmd = hidden_command(executable);
    cmd.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let mut child = cmd.spawn().map_err(|e| EgError::Integration {
        tool: executable.display().to_string(),
        message: format!("Falha ao iniciar processo isolado: {e}"),
    })?;

    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let payload = serde_json::to_vec(input_json)?;
        let _ = stdin.write_all(&payload);
    }

    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let stdout_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut r) = stdout_pipe {
            let _ = r.read_to_end(&mut buf);
        }
        buf
    });
    let stderr_handle = std::thread::spawn(move || {
        let mut buf = Vec::new();
        if let Some(mut r) = stderr_pipe {
            let _ = r.read_to_end(&mut buf);
        }
        buf
    });

    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) => {
                if Instant::now() > deadline {
                    kill_process_tree(child.id());
                    let _ = child.kill();
                    let _ = child.wait();
                    let _ = stdout_handle.join();
                    let _ = stderr_handle.join();
                    return Err(EgError::Integration {
                        tool: executable.display().to_string(),
                        message: "Timeout do processo externo isolado".into(),
                    });
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                return Err(EgError::Integration {
                    tool: executable.display().to_string(),
                    message: format!("Erro aguardando processo: {e}"),
                });
            }
        }
    };

    let stdout = stdout_handle.join().unwrap_or_default();
    let stderr = stderr_handle.join().unwrap_or_default();
    if !status.success() {
        return Err(EgError::Integration {
            tool: executable.display().to_string(),
            message: String::from_utf8_lossy(&stderr).to_string(),
        });
    }
    let parsed: serde_json::Value = serde_json::from_slice(&stdout)?;
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_local_java25_and_maven() {
        let tc = detect_toolchain();
        assert!(tc.jdk25_home.is_some());
        assert!(tc.maven_path.is_some());
        assert!(tc.ready_for_java25_maven);
    }
}
