use serde::Serialize;

#[cfg(target_os = "windows")]
const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
#[cfg(target_os = "windows")]
const RUN_VALUE: &str = "Aside";
#[cfg(target_os = "macos")]
const LAUNCH_AGENT_LABEL: &str = "com.saketh-chandra.aside";

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AutostartStatus {
    pub supported: bool,
    pub enabled: bool,
    pub detail: String,
}

#[tauri::command]
pub fn get_autostart_status() -> AutostartStatus {
    current_status()
}

#[tauri::command]
pub fn set_autostart_enabled(enabled: bool) -> Result<AutostartStatus, String> {
    apply_enabled(enabled)?;
    Ok(current_status())
}

#[cfg(target_os = "windows")]
fn current_status() -> AutostartStatus {
    let enabled = query_windows_run_entry();
    AutostartStatus {
        supported: true,
        enabled,
        detail: if enabled {
            "Starts automatically when you sign in to Windows.".into()
        } else {
            "Start Aside automatically when you sign in to Windows.".into()
        },
    }
}

#[cfg(any(target_os = "windows", test))]
fn format_windows_run_entry(exe: &std::path::Path) -> String {
    format!("\"{}\" --autostart", exe.display())
}

#[cfg(target_os = "windows")]
fn apply_enabled(enabled: bool) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    if enabled {
        let exe = std::env::current_exe()
            .map_err(|error| format!("Could not find the Aside executable: {error}"))?;
        let data = format_windows_run_entry(&exe);
        let output = Command::new("reg")
            .args(["add", RUN_KEY, "/v", RUN_VALUE, "/t", "REG_SZ", "/d", &data, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
            .map_err(|error| format!("Could not update Windows startup entry: {error}"))?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(format!("Could not enable Launch on startup: {}", stderr.trim()));
        }
        return Ok(());
    }

    if !query_windows_run_entry() {
        return Ok(());
    }

    let output = Command::new("reg")
        .args(["delete", RUN_KEY, "/v", RUN_VALUE, "/f"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| format!("Could not remove Windows startup entry: {error}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!("Could not disable Launch on startup: {}", stderr.trim()));
    }
    Ok(())
}

#[cfg(target_os = "windows")]
fn query_windows_run_entry() -> bool {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    Command::new("reg")
        .args(["query", RUN_KEY, "/v", RUN_VALUE])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

#[cfg(target_os = "macos")]
fn launch_agent_path() -> Result<std::path::PathBuf, String> {
    let home = std::env::var_os("HOME")
        .ok_or_else(|| "Could not locate your home folder.".to_string())?;
    Ok(std::path::PathBuf::from(home)
        .join("Library")
        .join("LaunchAgents")
        .join(format!("{LAUNCH_AGENT_LABEL}.plist")))
}

#[cfg(target_os = "macos")]
fn current_status() -> AutostartStatus {
    let enabled = launch_agent_path()
        .map(|path| path.is_file())
        .unwrap_or(false);
    AutostartStatus {
        supported: true,
        enabled,
        detail: if enabled {
            "Starts automatically when you log in to macOS.".into()
        } else {
            "Start Aside automatically when you log in to macOS.".into()
        },
    }
}

#[cfg(target_os = "macos")]
fn apply_enabled(enabled: bool) -> Result<(), String> {
    let path = launch_agent_path()?;
    if !enabled {
        if path.exists() {
            std::fs::remove_file(&path)
                .map_err(|error| format!("Could not remove LaunchAgent: {error}"))?;
        }
        return Ok(());
    }

    let exe = std::env::current_exe()
        .map_err(|error| format!("Could not find the Aside executable: {error}"))?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("Could not create LaunchAgents folder: {error}"))?;
    }
    let plist = format_launch_agent_plist(LAUNCH_AGENT_LABEL, &exe.to_string_lossy());
    std::fs::write(&path, plist)
        .map_err(|error| format!("Could not write LaunchAgent: {error}"))?;
    Ok(())
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn current_status() -> AutostartStatus {
    AutostartStatus {
        supported: false,
        enabled: false,
        detail: "Launch on startup is not supported on this platform yet.".into(),
    }
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn apply_enabled(_enabled: bool) -> Result<(), String> {
    Err("Launch on startup is not supported on this platform yet.".into())
}

#[cfg(any(target_os = "macos", test))]
fn xml_escape(input: &str) -> String {
    input
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

#[cfg(any(target_os = "macos", test))]
fn format_launch_agent_plist(label: &str, exe_path: &str) -> String {
    let label = xml_escape(label);
    let exe = xml_escape(exe_path);
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>Label</key>
  <string>{label}</string>
  <key>ProgramArguments</key>
  <array>
    <string>{exe}</string>
    <string>--autostart</string>
  </array>
  <key>RunAtLoad</key>
  <true/>
</dict>
</plist>
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plist_escapes_xml_characters() {
        let plist = format_launch_agent_plist(
            "com.saketh-chandra.aside",
            "/Applications/A&B <Aside>.app/Contents/MacOS/aside",
        );
        assert!(plist.contains("<string>com.saketh-chandra.aside</string>"));
        assert!(plist.contains("A&amp;B &lt;Aside&gt;.app"));
        assert!(plist.contains("<string>--autostart</string>"));
        assert!(plist.contains("<key>RunAtLoad</key>"));
        assert!(plist.contains("<true/>"));
    }

    #[test]
    fn windows_run_entry_passes_autostart_flag() {
        let entry = format_windows_run_entry(std::path::Path::new(r"C:\Program Files\Aside\aside.exe"));
        assert_eq!(entry, r#""C:\Program Files\Aside\aside.exe" --autostart"#);
    }
}
