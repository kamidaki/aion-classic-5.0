use eg_core::{EgError, EgResult};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Serialize, Deserialize)]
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
/// Apache Maven, Git, and REA CLI.
pub fn detect_toolchain() -> JavaToolchainStatus {
    let jdk25_home = find_jdk25_home();
    let javac_path = jdk25_home
        .as_ref()
        .map(|h| h.join("bin").join("javac.exe"))
        .filter(|p| p.is_file());
    let maven_path = find_maven_executable();
    let git_path = which_cmd("git");
    let rea_path = which_cmd("rea");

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
    which_cmd("mvn.cmd")
        .or_else(|| which_cmd("mvn"))
        .map(PathBuf::from)
}

fn which_cmd(name: &str) -> Option<String> {
    let out = Command::new("where").arg(name).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let first = String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()?
        .trim()
        .to_string();
    if first.is_empty() { None } else { Some(first) }
}

/// Runs a Maven goal (e.g., `compile`, `test-compile`, `test`, `package -DskipTests`)
/// forcing `JAVA_HOME` to the discovered JDK 25 installation without modifying global OS env.
pub fn run_maven_goal(project_dir: &Path, goals: &[&str]) -> EgResult<BuildResult> {
    let jdk = find_jdk25_home().ok_or_else(|| EgError::Integration {
        tool: "JDK 25".into(),
        message: "JDK 25 não encontrado em C:\\Program Files\\Java".into(),
    })?;
    let mvn = find_maven_executable().ok_or_else(|| EgError::Integration {
        tool: "Maven".into(),
        message: "Executável mvn.cmd não encontrado".into(),
    })?;

    let started = Instant::now();
    let mut cmd = Command::new("cmd");
    cmd.arg("/C").arg(&mvn).args(goals);
    cmd.current_dir(project_dir)
        .env("JAVA_HOME", &jdk)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let output = cmd.output().map_err(|e| EgError::Integration {
        tool: "Maven".into(),
        message: format!("Falha ao executar Maven: {e}"),
    })?;

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    let compiler_errors: Vec<String> = stdout
        .lines()
        .chain(stderr.lines())
        .filter(|l| l.contains("[ERROR]") || l.contains("error:"))
        .take(50)
        .map(|s| s.trim().to_string())
        .collect();

    Ok(BuildResult {
        success: output.status.success(),
        exit_code: output.status.code().unwrap_or(-1),
        command_summary: format!("mvn {} (dir={})", goals.join(" "), project_dir.display()),
        jdk_used: jdk.display().to_string(),
        duration_ms: started.elapsed().as_millis() as u64,
        stdout,
        stderr,
        compiler_errors,
    })
}

/// Runs an isolated external tool process with explicit JSON stdin/stdout contract and strict timeout.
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
    let mut child = Command::new(executable)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| EgError::Integration {
            tool: executable.display().to_string(),
            message: format!("Falha ao iniciar processo isolado: {e}"),
        })?;

    if let Some(mut stdin) = child.stdin.take() {
        use std::io::Write;
        let payload = serde_json::to_vec(input_json)?;
        let _ = stdin.write_all(&payload);
    }

    let deadline = Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() > deadline {
                    let _ = child.kill();
                    let _ = child.wait();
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
    }

    let out = child.wait_with_output().map_err(EgError::IoPlain)?;
    if !out.status.success() {
        return Err(EgError::Integration {
            tool: executable.display().to_string(),
            message: String::from_utf8_lossy(&out.stderr).to_string(),
        });
    }
    let parsed: serde_json::Value = serde_json::from_slice(&out.stdout)?;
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
