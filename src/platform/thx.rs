use std::{fs, os::windows::process::CommandExt, path::PathBuf, process::Command};

use winreg::{RegKey, enums::HKEY_LOCAL_MACHINE};

use crate::thx::{ThxStatus, parse_thx_mic_properties};

const THX_SERVICE_NAME: &str = "thx_razer_blacksharkv3pro_xbox_service";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn mic_properties_path() -> Option<PathBuf> {
    let base = std::env::var_os("ProgramData")?;
    Some(
        PathBuf::from(base)
            .join("THX")
            .join("razer_blacksharkv3pro_xbox")
            .join("endpoints")
            .join("microphone")
            .join("properties.json"),
    )
}

fn service_installed() -> bool {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    hklm.open_subkey(format!(
        r"SYSTEM\CurrentControlSet\Services\{THX_SERVICE_NAME}"
    ))
    .is_ok()
}

fn service_running() -> bool {
    let Ok(output) = Command::new("sc.exe")
        .args(["query", THX_SERVICE_NAME])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    stdout.contains("RUNNING")
}

/// Reads the optional standalone THX Spatial Audio service state and mic DSP
/// properties. Never modifies files, services, or Windows defaults.
pub fn read_thx_status() -> ThxStatus {
    let installed = service_installed();
    let running = installed && service_running();
    let mic = mic_properties_path()
        .and_then(|path| fs::read_to_string(path).ok())
        .and_then(|json| parse_thx_mic_properties(&json));
    ThxStatus {
        service_installed: installed,
        service_running: running,
        mic,
    }
}
