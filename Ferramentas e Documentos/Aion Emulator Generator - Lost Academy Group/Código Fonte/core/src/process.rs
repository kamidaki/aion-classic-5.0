use std::ffi::OsStr;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// Win32 process creation flag `CREATE_NO_WINDOW` (0x08000000).
/// Prevents console child processes (`cmd.exe`, `java.exe`, `mvn.cmd`, `analyzeHeadless.bat`,
/// `taskkill.exe`, etc.) from spawning visible CMD windows when launched from a GUI app.
#[cfg(target_os = "windows")]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Configures an existing `std::process::Command` so it executes invisibly in the background
/// with no foreground console window on Windows.
pub fn configure_hidden_command(cmd: &mut Command) -> &mut Command {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Creates a `std::process::Command` pre-configured to run invisibly in the background
/// with `CREATE_NO_WINDOW` on Windows and `Stdio::null()` on stdin by default.
pub fn hidden_command(program: impl AsRef<OsStr>) -> Command {
    let mut cmd = Command::new(program);
    configure_hidden_command(&mut cmd);
    cmd.stdin(Stdio::null());
    cmd
}

/// Terminates a process and its entire child process tree invisibly in the background.
/// Essential on Windows when cancelling `cmd /C mvn.cmd` or `cmd /C analyzeHeadless.bat`
/// so nested `java.exe` processes do not remain orphaned.
pub fn kill_process_tree(pid: u32) {
    #[cfg(target_os = "windows")]
    {
        let _ = hidden_command("taskkill")
            .args(["/F", "/T", "/PID", &pid.to_string()])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = pid;
    }
}

/// Pure-Rust `PATH` executable resolver (replaces spawning `where.exe` on Windows).
/// Instant (<50µs), thread-safe, and spawns ZERO subprocesses or console windows.
pub fn find_in_path(name: &str) -> Option<PathBuf> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return None;
    }
    let direct = PathBuf::from(trimmed);
    if direct.components().count() > 1 && direct.is_file() {
        return Some(direct);
    }

    let path_var = std::env::var_os("PATH")?;
    let has_ext = direct.extension().is_some();

    #[cfg(target_os = "windows")]
    let extensions: Vec<String> = if has_ext {
        vec![String::new()]
    } else {
        std::env::var("PATHEXT")
            .ok()
            .map(|v| {
                v.split(';')
                    .filter(|s| !s.trim().is_empty())
                    .map(|s| s.trim().to_ascii_lowercase())
                    .collect()
            })
            .filter(|v: &Vec<String>| !v.is_empty())
            .unwrap_or_else(|| {
                vec![
                    ".exe".into(),
                    ".cmd".into(),
                    ".bat".into(),
                    ".com".into(),
                ]
            })
    };

    #[cfg(not(target_os = "windows"))]
    let extensions: Vec<String> = vec![String::new()];

    for dir in std::env::split_paths(&path_var) {
        if dir.as_os_str().is_empty() {
            continue;
        }
        if has_ext {
            let cand = dir.join(trimmed);
            if cand.is_file() {
                return Some(cand);
            }
        } else {
            let exact = dir.join(trimmed);
            if exact.is_file() {
                return Some(exact);
            }
            for ext in &extensions {
                let cand = dir.join(format!("{trimmed}{ext}"));
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_in_path_locates_cmd_without_spawning() {
        #[cfg(target_os = "windows")]
        {
            let found = find_in_path("cmd");
            assert!(found.is_some(), "cmd.exe deve ser localizado via PATH puro em Rust");
        }
        assert!(find_in_path("definitely_nonexistent_tool_xyz_99999").is_none());
    }

    #[test]
    fn hidden_command_executes_silently() {
        #[cfg(target_os = "windows")]
        {
            let out = hidden_command("cmd")
                .args(["/C", "echo", "ok"])
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .output()
                .expect("cmd hidden output");
            assert!(out.status.success());
            assert!(String::from_utf8_lossy(&out.stdout).contains("ok"));
        }
    }
}
