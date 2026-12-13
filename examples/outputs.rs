//! Read-only snapshot of Windows playback devices and their default roles.

#[cfg(not(windows))]
fn main() {
    eprintln!("This example requires Windows.");
}

#[cfg(windows)]
fn main() -> windows::core::Result<()> {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

    // SAFETY: This thread owns the apartment. All interfaces are dropped in
    // snapshot before balancing the successful initialization on this thread.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
    let result = playback::snapshot();
    unsafe { CoUninitialize() };
    result
}

#[cfg(windows)]
mod playback {
    use windows::{
        Win32::{
            Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
            Foundation::ERROR_NOT_FOUND,
            Media::Audio::{
                DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_DISABLED, DEVICE_STATE_NOTPRESENT,
                DEVICE_STATE_UNPLUGGED, DEVICE_STATEMASK_ALL, IMMDevice, IMMDeviceEnumerator,
                MMDeviceEnumerator, eCommunications, eConsole, eMultimedia, eRender,
            },
            System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, STGM_READ},
        },
        core::Result,
    };

    fn id(device: &IMMDevice) -> Result<String> {
        // SAFETY: GetId returns a COM-allocated, null-terminated string. Copy
        // it before freeing the allocation, including on a decoding error.
        unsafe {
            let ptr = device.GetId()?;
            let value = ptr.to_string();
            CoTaskMemFree(Some(ptr.as_ptr().cast()));
            Ok(value?)
        }
    }

    fn name(device: &IMMDevice) -> String {
        // SAFETY: Read a known property from a live device on the COM thread.
        unsafe {
            device
                .OpenPropertyStore(STGM_READ)
                .and_then(|store| store.GetValue(&PKEY_Device_FriendlyName))
                .map(|value| value.to_string())
                .unwrap_or_else(|_| "(name unavailable)".into())
        }
    }

    pub fn snapshot() -> Result<()> {
        let include_inactive = std::env::args_os().any(|arg| arg == "--all");
        // SAFETY: main initialized COM on this thread. All calls use live
        // interfaces and collection indices are bounded by GetCount.
        unsafe {
            let audio: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
            for (label, role) in [
                ("Console", eConsole),
                ("Multimedia", eMultimedia),
                ("Communications", eCommunications),
            ] {
                let default = match audio.GetDefaultAudioEndpoint(eRender, role) {
                    Ok(device) => name(&device),
                    Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => "(none)".into(),
                    Err(e) => return Err(e),
                };
                println!("{label}: {default}");
            }

            let mask = if include_inactive {
                DEVICE_STATE(DEVICE_STATEMASK_ALL)
            } else {
                DEVICE_STATE_ACTIVE
            };
            let devices = audio.EnumAudioEndpoints(eRender, mask)?;
            for index in 0..devices.GetCount()? {
                let device = devices.Item(index)?;
                let state = match device.GetState()? {
                    DEVICE_STATE_ACTIVE => "active",
                    DEVICE_STATE_DISABLED => "disabled",
                    DEVICE_STATE_NOTPRESENT => "not present",
                    DEVICE_STATE_UNPLUGGED => "unplugged",
                    _ => "unknown",
                };
                println!("\n[{state}] {}\n  {}", name(&device), id(&device)?);
            }
        }
        Ok(())
    }
}
