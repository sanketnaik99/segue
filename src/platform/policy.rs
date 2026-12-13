//! Undocumented Windows PolicyConfig ABI. See LizardByte/Sunshine
//! src/platform/windows/PolicyConfig.h. Do not substitute another IID.
use crate::{Playback, ROLES, Selection, read_playback};
use windows::{
    Win32::{
        Media::Audio::{ERole, eCommunications, eConsole, eMultimedia},
        System::Com::{
            CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
        },
    },
    core::{GUID, HRESULT, IUnknown_Vtbl, Interface, PCWSTR},
};

const CLIENT: GUID = GUID::from_u128(0x870af99c_171d_4f9e_af0d_e63df40c2bc9);
// SAFETY: This IID has ten methods between IUnknown and SetDefaultEndpoint.
// The unused pointer-sized slots are never invoked.
windows_core::imp::define_interface!(Policy, PolicyVtbl, 0xf8679f50_850a_41cf_9c72_430f290290c8);
#[repr(C)]
pub struct PolicyVtbl {
    base: IUnknown_Vtbl,
    unused: [usize; 10],
    set_default: unsafe extern "system" fn(*mut std::ffi::c_void, PCWSTR, ERole) -> HRESULT,
}

fn set(id: &str, role: ERole) -> windows::core::Result<()> {
    let wide: Vec<_> = id.encode_utf16().chain([0]).collect();
    // SAFETY: Balance successful MTA initialization on this worker thread.
    // The interface dies before uninitialization. The terminated UTF-16 ID
    // stays live through the synchronous call and remains owned by Rust.
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let result = CoCreateInstance::<_, Policy>(&CLIENT, None, CLSCTX_ALL).and_then(|policy| {
            (policy.vtable().set_default)(policy.as_raw(), PCWSTR(wide.as_ptr()), role).ok()
        });
        CoUninitialize();
        result
    }
}

/// Recheck the preview before writing. Verify every role after each call,
/// including the roles that should have stayed untouched.
pub fn apply_changes(before: &Playback, changes: &Selection) -> Result<Playback, String> {
    let mut actual = read_playback(false).map_err(|e| e.to_string())?;
    if actual.defaults != before.defaults {
        return Err("Windows defaults changed during preview".into());
    }
    let target = |i: usize| changes[i].as_ref().or(actual.defaults[i].as_ref());
    if (changes[0].is_some() || changes[1].is_some()) && target(0) != target(1) {
        return Err("Windows may couple Console and Multimedia. Split targets are unsafe.".into());
    }
    for id in changes.iter().flatten() {
        if !actual.available(id) {
            return Err("Playback target unavailable".into());
        }
    }
    for (index, role) in [eConsole, eMultimedia, eCommunications]
        .into_iter()
        .enumerate()
    {
        let Some(id) = &changes[index] else { continue };
        if actual.defaults[index] == changes[index] {
            continue;
        }
        if !actual.available(id) {
            return Err("Playback target disappeared".into());
        }
        let mut expected = actual.defaults.clone();
        expected[index] = Some(id.clone());
        let result = set(id, role);
        actual = read_playback(false).map_err(|e| format!("Readback failed: {e}"))?;
        result.map_err(|e| format!("{} failed: {e}", ROLES[index]))?;
        // Windows can move both media roles with one call. Accept this only
        // when both match the plan and Communications remained unchanged.
        if index == 0 && actual.defaults[1] == changes[0] {
            expected[1] = changes[0].clone();
        }
        if actual.defaults != expected {
            std::thread::sleep(std::time::Duration::from_millis(300));
            actual = read_playback(false).map_err(|e| e.to_string())?;
        }
        if actual.defaults != expected {
            return Err(format!(
                "Unexpected defaults after setting {}: {:?}",
                ROLES[index],
                actual.defaults.each_ref().map(|id| actual.label(id))
            ));
        }
    }
    Ok(actual)
}
