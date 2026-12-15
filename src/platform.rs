use std::{
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::Sender,
    },
    time::{Duration, Instant, SystemTime},
};

use windows::{
    Win32::{
        Devices::{
            DeviceAndDriverInstallation::{
                CM_GET_DEVICE_INTERFACE_LIST_PRESENT, CM_Get_Device_Interface_List_SizeW,
                CM_Get_Device_Interface_ListW, CR_BUFFER_SMALL, CR_SUCCESS,
            },
            HumanInterfaceDevice::{
                HIDP_CAPS, HIDP_STATUS_SUCCESS, HidD_FlushQueue, HidD_FreePreparsedData,
                HidD_GetHidGuid, HidD_GetPreparsedData, HidP_GetCaps, PHIDP_PREPARSED_DATA,
            },
            Usb::GUID_DEVINTERFACE_USB_DEVICE,
        },
        Foundation::{
            CloseHandle, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE, WAIT_TIMEOUT,
        },
        Storage::FileSystem::{
            CreateFileW, FILE_FLAG_OVERLAPPED, FILE_SHARE_MODE, FILE_SHARE_READ, FILE_SHARE_WRITE,
            OPEN_EXISTING, ReadFile, WriteFile,
        },
        System::{
            IO::{CancelIoEx, GetOverlappedResult, GetOverlappedResultEx, OVERLAPPED},
            Threading::CreateEventW,
        },
    },
    core::{GUID, HRESULT, PCWSTR},
};

use crate::{
    ConnectionState,
    receiver_report::{
        BALANCE_QUERY, BATTERY_QUERY, HeadsetControlEvent, MUTE_QUERY, REPORT_LEN,
        decode_battery_reply, decode_control_event, decode_headset_reply, headset_query,
    },
};

const RECEIVER_USB: &str = r"\\?\usb#vid_1532&pid_0a55#";
const RECEIVER_HID: &str = r"\\?\hid#vid_1532&pid_0a55&mi_05&";
const REPLY_WINDOW: Duration = Duration::from_secs(2);
static PROBE_IN_PROGRESS: Mutex<()> = Mutex::new(());

/// Takes a single read-only status sample for the BlackShark V3 Pro for Xbox receiver.
/// Call on a background thread. This probe is for occasional diagnostics. A
/// monitoring loop needs a verified query cadence and a way to observe link changes.
pub fn read_xbox_receiver_connection() -> ConnectionState {
    probe().unwrap_or(ConnectionState::Unknown)
}

fn probe() -> Option<ConnectionState> {
    let _probe = PROBE_IN_PROGRESS.try_lock().ok()?;
    let receivers = interface_paths(&GUID_DEVINTERFACE_USB_DEVICE, RECEIVER_USB)?;
    match receivers.len() {
        0 => return Some(ConnectionState::Disconnected),
        1 => {}
        _ => return None,
    }

    let handle = open_control()?;
    query(&handle, BATTERY_QUERY, decode_battery_reply)
}

/// Reads native balance and physical mute once. Each absent value is unknown.
pub fn read_xbox_receiver_controls() -> (Option<u8>, Option<bool>) {
    let Ok(_probe) = PROBE_IN_PROGRESS.try_lock() else {
        return (None, None);
    };
    if !interface_paths(&GUID_DEVINTERFACE_USB_DEVICE, RECEIVER_USB)
        .is_some_and(|receivers| receivers.len() == 1)
    {
        return (None, None);
    }
    let read = |command, maximum| {
        let handle = open_control()?;
        query(&handle, command, |reply| {
            decode_headset_reply(reply, command)
        })
        .filter(|value| *value <= maximum)
    };
    (
        read(BALANCE_QUERY, 20),
        read(MUTE_QUERY, 1).map(|value| value == 1),
    )
}

fn open_control() -> Option<OwnedHandle> {
    let control = control_path()?;
    OwnedHandle::open_hid(
        &control,
        (GENERIC_READ | GENERIC_WRITE).0,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
    )
}

fn control_path() -> Option<Vec<u16>> {
    // SAFETY: This call obtains a GUID by value and has no thread or allocation requirements.
    let hid_class = unsafe { HidD_GetHidGuid() };
    let mut control = None;
    for path in interface_paths(&hid_class, RECEIVER_HID)? {
        let handle = OwnedHandle::open_hid(&path, 0, FILE_SHARE_READ | FILE_SHARE_WRITE)?;
        if !has_control_caps(&handle)? {
            continue;
        }
        if control.replace(path).is_some() {
            return None;
        }
    }
    control
}

/// Observes input reports on the Xbox receiver's vendor control collection.
pub fn listen_xbox_receiver(
    duration: Duration,
    ready: impl FnMut(),
    report: impl FnMut(Duration, &[u8]),
) -> Result<usize, String> {
    listen(Some(duration), None, ready, report)
}

/// Runs on a worker thread until stopped, sending validated physical control events.
pub fn watch_xbox_receiver_controls(stop: &AtomicBool, events: Sender<HeadsetControlEvent>) {
    while !stop.load(Ordering::Relaxed) {
        let _ = listen(
            None,
            Some(stop),
            || {},
            |_, report| {
                if let Some(event) = decode_control_event(report) {
                    let _ = events.send(event);
                }
            },
        );
        if !stop.load(Ordering::Relaxed) {
            std::thread::park_timeout(Duration::from_secs(1));
        }
    }
}

fn listen(
    duration: Option<Duration>,
    stop: Option<&AtomicBool>,
    mut ready: impl FnMut(),
    mut report: impl FnMut(Duration, &[u8]),
) -> Result<usize, String> {
    let receivers = interface_paths(&GUID_DEVINTERFACE_USB_DEVICE, RECEIVER_USB)
        .ok_or("Could not enumerate USB receivers")?;
    match receivers.len() {
        0 => return Err("No matching Xbox receiver is present".into()),
        1 => {}
        _ => return Err("Multiple matching Xbox receivers are present".into()),
    }
    let path = control_path().ok_or("Could not identify a unique vendor HID collection")?;
    let handle = OwnedHandle::open_hid(&path, GENERIC_READ.0, FILE_SHARE_READ | FILE_SHARE_WRITE)
        .ok_or("Could not open the vendor HID collection for reading")?;
    let event = OwnedHandle::io_event().ok_or("Could not create a HID read event")?;
    let mut reports = 0;
    let started = Instant::now();
    ready();
    while !stop.is_some_and(|stop| stop.load(Ordering::Relaxed)) {
        let timeout = if let Some(duration) = duration {
            let Some(remaining) = duration.checked_sub(started.elapsed()) else {
                break;
            };
            remaining.as_millis().clamp(1, u128::from(u32::MAX - 1)) as u32
        } else {
            200
        };
        let mut buffer = [0; REPORT_LEN];
        let mut read = OVERLAPPED {
            hEvent: event.0,
            ..Default::default()
        };
        let mut count = 0;
        // SAFETY: The handle and event are live, and the buffer and OVERLAPPED
        // stay in place until completion or cancellation has been drained.
        let result = unsafe {
            match ReadFile(handle.0, Some(&mut buffer), None, Some(&mut read)) {
                Ok(()) => {}
                Err(error) if error.code() == ERROR_IO_PENDING.to_hresult() => {}
                Err(error) => return Err(format!("Could not start HID read: {error}")),
            }
            let result = loop {
                let result =
                    GetOverlappedResultEx(handle.0, &raw const read, &mut count, timeout, false);
                let timed_out = result
                    .as_ref()
                    .is_err_and(|error| error.code() == HRESULT::from_win32(WAIT_TIMEOUT.0));
                // Keep the same read pending during idle periods.
                if !timed_out || !stop.is_some_and(|stop| !stop.load(Ordering::Relaxed)) {
                    break result;
                }
            };
            if result.is_err() {
                cancel_and_drain(handle.0, &raw const read);
            }
            result
        };
        match result {
            Ok(()) => {
                let bytes = buffer
                    .get(..count as usize)
                    .ok_or("Invalid HID report length")?;
                reports += 1;
                report(started.elapsed(), bytes);
            }
            Err(error) if error.code() == HRESULT::from_win32(WAIT_TIMEOUT.0) => continue,
            Err(error) => return Err(format!("HID read failed: {error}")),
        }
    }
    Ok(reports)
}

fn interface_paths(class: &GUID, prefix: &str) -> Option<Vec<Vec<u16>>> {
    for _ in 0..3 {
        let mut len = 0;
        let flags = CM_GET_DEVICE_INTERFACE_LIST_PRESENT;
        // SAFETY: Both pointers refer to live values and the call returns the length in UTF-16 units.
        let status =
            unsafe { CM_Get_Device_Interface_List_SizeW(&mut len, class, PCWSTR::null(), flags) };
        if status != CR_SUCCESS || len == 0 {
            return None;
        }
        let mut buffer = vec![0; len as usize];
        // SAFETY: The initialized buffer has capacity for all units passed to the API.
        match unsafe { CM_Get_Device_Interface_ListW(class, PCWSTR::null(), &mut buffer, flags) } {
            CR_SUCCESS => {
                return Some(
                    buffer
                        .split_inclusive(|unit| *unit == 0)
                        .take_while(|path| path.len() > 1)
                        .filter(|path| path.last() == Some(&0))
                        .filter(|path| {
                            String::from_utf16_lossy(path)
                                .to_ascii_lowercase()
                                .starts_with(prefix)
                        })
                        .map(<[u16]>::to_vec)
                        .collect(),
                );
            }
            CR_BUFFER_SMALL => continue,
            _ => return None,
        }
    }
    None
}

fn has_control_caps(handle: &OwnedHandle) -> Option<bool> {
    let mut data = PHIDP_PREPARSED_DATA::default();
    let mut caps = HIDP_CAPS::default();
    // SAFETY: The HID handle stays open, both output buffers are initialized, and
    // preparsed data is freed with HidD_FreePreparsedData after HidP_GetCaps returns.
    let status = unsafe {
        if !HidD_GetPreparsedData(handle.0, &mut data) {
            return None;
        }
        let status = HidP_GetCaps(data, &mut caps);
        HidD_FreePreparsedData(data);
        status
    };
    (status == HIDP_STATUS_SUCCESS).then_some(
        caps.UsagePage == 0xff14
            && caps.Usage == 1
            && usize::from(caps.InputReportByteLength) == REPORT_LEN
            && usize::from(caps.OutputReportByteLength) == REPORT_LEN,
    )
}

fn query<T>(handle: &OwnedHandle, command: u8, decode: impl Fn(&[u8]) -> Option<T>) -> Option<T> {
    let wall_started = SystemTime::now();
    let started = Instant::now();
    let request = headset_query(command);
    let input_event = OwnedHandle::io_event()?;
    let output_event = OwnedHandle::io_event()?;
    // The receiver uses a fixed transaction byte in replies. Clear queued input
    // on this new handle and accept only a matching reply within this query's window.
    // SAFETY: The handle is open and belongs to the vendor HID collection.
    if !unsafe { HidD_FlushQueue(handle.0) } {
        return None;
    }

    let mut send_request = true;
    while started.elapsed() < REPLY_WINDOW {
        let mut reply = [0; REPORT_LEN];
        let mut read = OVERLAPPED {
            hEvent: input_event.0,
            ..Default::default()
        };
        // SAFETY: The buffer, event, handle and OVERLAPPED stay live and in place
        // until the read completes or is canceled and drained on this thread.
        let count = unsafe {
            io_started(ReadFile(handle.0, Some(&mut reply), None, Some(&mut read)))?;
            if send_request {
                let mut write = OVERLAPPED {
                    hEvent: output_event.0,
                    ..Default::default()
                };
                // The read is pending before sending the one status request.
                let sent = io_started(WriteFile(handle.0, Some(&request), None, Some(&mut write)))
                    .and_then(|()| complete(handle.0, &raw const write, started));
                if sent != Some(REPORT_LEN) {
                    cancel_and_drain(handle.0, &raw const read);
                    return None;
                }
                send_request = false;
            }
            complete(handle.0, &raw const read, started)?
        };
        // Windows waits can exclude time spent suspended. Reject replies that
        // crossed the freshness window in wall time, including on resume.
        check_reply_age(started.elapsed(), wall_started.elapsed().ok()?)?;
        if let Some(state) = decode(reply.get(..count)?) {
            return Some(state);
        }
    }
    None
}

fn check_reply_age(elapsed: Duration, wall_elapsed: Duration) -> Option<()> {
    (elapsed.max(wall_elapsed) < REPLY_WINDOW).then_some(())
}

#[test]
fn rejects_stale_replies_even_when_sleep_pauses_one_clock() {
    let fresh = REPLY_WINDOW - Duration::from_millis(1);
    assert_eq!(check_reply_age(fresh, fresh), Some(()));
    assert_eq!(check_reply_age(REPLY_WINDOW, fresh), None);
    assert_eq!(check_reply_age(fresh, REPLY_WINDOW), None);
    assert_eq!(check_reply_age(fresh, Duration::from_secs(30)), None);
}

fn io_started(result: windows::core::Result<()>) -> Option<()> {
    match result {
        Ok(()) => Some(()),
        Err(error) if error.code() == ERROR_IO_PENDING.to_hresult() => Some(()),
        Err(_) => None,
    }
}

// SAFETY: The caller must keep the handle, OVERLAPPED, event, and I/O buffer
// alive and at fixed addresses until this function returns.
unsafe fn complete(handle: HANDLE, io: *const OVERLAPPED, started: Instant) -> Option<usize> {
    let mut count = 0;
    let remaining = REPLY_WINDOW.saturating_sub(started.elapsed()).as_millis() as u32;
    // SAFETY: Caller guarantees the pending operation's lifetime. Any failed
    // wait is followed by cancellation and completion before releasing storage.
    unsafe {
        if GetOverlappedResultEx(handle, io, &mut count, remaining, false).is_ok() {
            return Some(count as usize);
        }
        cancel_and_drain(handle, io);
    }
    None
}

// SAFETY: The operation was started on this handle and all referenced storage
// is live. Cancellation can race completion, so always wait for the result.
unsafe fn cancel_and_drain(handle: HANDLE, io: *const OVERLAPPED) {
    // SAFETY: The caller guarantees the operation and its storage remain valid.
    unsafe {
        let _ = CancelIoEx(handle, Some(io));
        let _ = GetOverlappedResult(handle, io, &mut 0, true);
    }
}

struct OwnedHandle(HANDLE);

impl OwnedHandle {
    fn open_hid(path: &[u16], access: u32, sharing: FILE_SHARE_MODE) -> Option<Self> {
        if path.last() != Some(&0) {
            return None;
        }
        // SAFETY: The path is NUL-terminated and lives through CreateFileW.
        // The resulting overlapped handle is closed by this owner.
        unsafe {
            CreateFileW(
                PCWSTR(path.as_ptr()),
                access,
                sharing,
                None,
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                None,
            )
        }
        .ok()
        .map(Self)
    }

    fn io_event() -> Option<Self> {
        // SAFETY: The unnamed event borrows no data. OwnedHandle closes it after I/O completes.
        unsafe { CreateEventW(None, true, false, PCWSTR::null()) }
            .ok()
            .map(Self)
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // SAFETY: The live handle was acquired by this owner and has no pending I/O.
        let _ = unsafe { CloseHandle(self.0) };
    }
}
mod playback;
pub use playback::{EndpointControls, EndpointReading, read_endpoint_controls, read_playback};
mod policy;
pub use policy::apply_changes;
pub mod desktop;
pub mod notifications;
