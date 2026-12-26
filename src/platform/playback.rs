use crate::{CaptureMicStatus, Device, Playback};
pub fn read_playback(include_inactive: bool) -> windows::core::Result<Playback> {
    with_com(|| snapshot(include_inactive))
}

/// Sets Windows capture volume (0..=100) for the unique active wireless
/// BlackShark microphone matching `expected_name`, then reads back the result.
pub fn set_capture_mic_volume(expected_name: &str, volume: u8) -> Result<CaptureMicStatus> {
    let target = f32::from(volume.min(100)) / 100.0;
    update_capture_mic(expected_name, |ctrl| {
        // SAFETY: `ctrl` is a live IAudioEndpointVolume on the initialized COM
        // thread; SetMasterVolumeLevelScalar borrows no caller buffers.
        unsafe { ctrl.SetMasterVolumeLevelScalar(target, std::ptr::null()) }
    })
}

/// Sets Windows capture mute for the unique active wireless BlackShark
/// microphone matching `expected_name`, then reads back the result.
pub fn set_capture_mic_mute(expected_name: &str, muted: bool) -> Result<CaptureMicStatus> {
    update_capture_mic(expected_name, |ctrl| {
        // SAFETY: `ctrl` is a live IAudioEndpointVolume on the initialized COM
        // thread; SetMute borrows no caller buffers.
        unsafe { ctrl.SetMute(muted, std::ptr::null()) }
    })
}

fn update_capture_mic(
    expected_name: &str,
    write: impl FnOnce(&IAudioEndpointVolume) -> Result<()>,
) -> Result<CaptureMicStatus> {
    use windows::Win32::Foundation::E_FAIL;
    with_com(|| {
        // SAFETY: with_com initialized this thread. All interfaces are local
        // to the call and collection indices are bounded by GetCount.
        unsafe {
            let audio: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
            let devices = audio.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
            let mut matched = None;
            for index in 0..devices.GetCount()? {
                let device = devices.Item(index)?;
                let device_name = name(&device);
                let lower = device_name.to_ascii_lowercase();
                if device_name == expected_name
                    && lower.contains("blackshark v3 pro xbox")
                    && !lower.contains("usb -")
                    && matched.replace((device, device_name)).is_some()
                {
                    return Err(windows::core::Error::new(
                        E_FAIL,
                        "Multiple matching microphones found",
                    ));
                }
            }
            let Some((device, device_name)) = matched else {
                return Err(windows::core::Error::new(
                    E_FAIL,
                    "Selected microphone is unavailable",
                ));
            };
            let volume: IAudioEndpointVolume = device.Activate(CLSCTX_INPROC_SERVER, None)?;
            write(&volume)?;
            Ok(CaptureMicStatus {
                name: device_name,
                volume: (volume.GetMasterVolumeLevelScalar()?.clamp(0.0, 1.0) * 100.0).round()
                    as u8,
                muted: volume.GetMute()?.as_bool(),
            })
        }
    })
}

fn with_com<T>(read: impl FnOnce() -> Result<T>) -> Result<T> {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};

    // SAFETY: This thread owns the apartment. All interfaces are dropped in
    // the read before balancing the successful initialization on this thread.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).ok()? };
    let result = read();
    unsafe { CoUninitialize() };
    result
}

use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Foundation::ERROR_NOT_FOUND,
        Media::Audio::{
            DEVICE_STATE, DEVICE_STATE_ACTIVE, DEVICE_STATE_DISABLED, DEVICE_STATE_NOTPRESENT,
            DEVICE_STATE_UNPLUGGED, DEVICE_STATEMASK_ALL, Endpoints::IAudioEndpointVolume,
            IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eCapture, eCommunications,
            eConsole, eMultimedia, eRender,
        },
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, CoTaskMemFree, STGM_READ},
    },
    core::Result,
};

pub struct EndpointReading {
    pub name: String,
    pub capture: bool,
    pub controls: Result<EndpointControls>,
}

pub struct EndpointControls {
    pub volume: f32,
    pub muted: bool,
    pub hardware_support: Result<u32>,
}

pub fn read_endpoint_controls() -> Result<Vec<EndpointReading>> {
    with_com(|| {
        let mut readings = Vec::new();
        // SAFETY: with_com initialized this thread. All interfaces are local
        // to the read, and collection indices are bounded by GetCount.
        unsafe {
            let audio: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
            for (flow, capture) in [(eRender, false), (eCapture, true)] {
                let devices = audio.EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)?;
                for index in 0..devices.GetCount()? {
                    let device = devices.Item(index)?;
                    readings.push(EndpointReading {
                        name: name(&device),
                        capture,
                        controls: endpoint_controls(&device),
                    });
                }
            }
        }
        Ok(readings)
    })
}

fn endpoint_controls(device: &IMMDevice) -> Result<EndpointControls> {
    // SAFETY: device is live on the initialized COM thread. Activate returns
    // an owned interface, and the getters return values without caller buffers.
    unsafe {
        let volume: IAudioEndpointVolume = device.Activate(CLSCTX_INPROC_SERVER, None)?;
        Ok(EndpointControls {
            volume: volume.GetMasterVolumeLevelScalar()?,
            muted: volume.GetMute()?.as_bool(),
            hardware_support: volume.QueryHardwareSupport(),
        })
    }
}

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

fn snapshot(include_inactive: bool) -> Result<Playback> {
    let mut result = Playback::default();
    // SAFETY: read_playback initialized COM on this thread. All calls use live
    // interfaces and collection indices are bounded by GetCount.
    unsafe {
        let audio: IMMDeviceEnumerator =
            CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
        for (slot, role) in result
            .defaults
            .iter_mut()
            .zip([eConsole, eMultimedia, eCommunications])
        {
            *slot = match audio.GetDefaultAudioEndpoint(eRender, role) {
                Ok(device) => Some(id(&device)?),
                Err(e) if e.code() == ERROR_NOT_FOUND.to_hresult() => None,
                Err(e) => return Err(e),
            };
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
            result.devices.push(Device {
                id: id(&device)?,
                name: name(&device),
                state,
            });
        }
    }
    Ok(result)
}
