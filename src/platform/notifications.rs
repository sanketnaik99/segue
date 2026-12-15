use std::{
    ffi::c_void,
    io, ptr,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU8, Ordering::Relaxed},
        mpsc::{self, Sender},
    },
    thread::{self, JoinHandle},
};
use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Foundation::{ERROR_SUCCESS, HANDLE, PROPERTYKEY},
        Media::Audio::{
            DEVICE_STATE, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
            IMMNotificationClient_Impl, MMDeviceEnumerator, eRender,
        },
        System::{
            Com::{
                CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
                CoUninitialize,
            },
            Power::{
                DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, HPOWERNOTIFY,
                PowerRegisterSuspendResumeNotification, PowerUnregisterSuspendResumeNotification,
            },
        },
        UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC},
    },
    core::{PCWSTR, Result, implement},
};

const PLAYBACK: u8 = 1;
const TOPOLOGY: u8 = 2;

// There is one subscription in the live process. Use static storage so an
// in-flight power callback can never outlive its context.
static RESUMED: AtomicBool = AtomicBool::new(false);

#[derive(Default)]
pub struct Changes {
    pub playback: bool,
    pub topology: bool,
    pub resumed: bool,
}

pub struct Watcher {
    events: Arc<AtomicU8>,
    stop: Sender<()>,
    worker: JoinHandle<()>,
}

impl Watcher {
    pub fn start() -> io::Result<Self> {
        let events = Arc::new(AtomicU8::new(0));
        let pending = events.clone();
        let (stop, stopped) = mpsc::channel();
        let worker = thread::Builder::new()
            .name("windows-notifications".into())
            .spawn(move || {
                let power = register_power();
                // SAFETY: This worker owns its MTA initialization. The enumerator
                // and callback are dropped here before this thread uninitializes COM.
                let com = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED).is_ok() };
                let audio = if com {
                    EndpointRegistration::new(pending).ok()
                } else {
                    None
                };
                let _ = stopped.recv();
                drop(audio);
                if com {
                    // SAFETY: Balance the successful initialization on this worker.
                    unsafe { CoUninitialize() };
                }
                if let Some(power) = power {
                    // SAFETY: The handle belongs to this registration. The callback
                    // only touches static storage, which remains valid during teardown.
                    let _ = unsafe { PowerUnregisterSuspendResumeNotification(power) };
                }
            })?;
        Ok(Self {
            events,
            stop,
            worker,
        })
    }

    pub fn take(&self) -> Changes {
        let events = self.events.swap(0, Relaxed);
        Changes {
            playback: events != 0,
            topology: events & TOPOLOGY != 0,
            resumed: RESUMED.swap(false, Relaxed),
        }
    }

    pub fn stop(self) {
        drop(self.stop);
        let _ = self.worker.join();
    }
}

#[implement(IMMNotificationClient)]
struct EndpointCallback(Arc<AtomicU8>);

#[allow(non_snake_case)]
impl IMMNotificationClient_Impl for EndpointCallback_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        self.0.fetch_or(TOPOLOGY, Relaxed);
        Ok(())
    }

    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        self.0.fetch_or(TOPOLOGY, Relaxed);
        Ok(())
    }

    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        self.0.fetch_or(TOPOLOGY, Relaxed);
        Ok(())
    }

    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        if flow == eRender {
            self.0.fetch_or(PLAYBACK, Relaxed);
        }
        Ok(())
    }

    fn OnPropertyValueChanged(&self, _: &PCWSTR, key: &PROPERTYKEY) -> Result<()> {
        if *key == PKEY_Device_FriendlyName {
            self.0.fetch_or(PLAYBACK, Relaxed);
        }
        Ok(())
    }
}

struct EndpointRegistration {
    enumerator: IMMDeviceEnumerator,
    callback: IMMNotificationClient,
}

impl EndpointRegistration {
    fn new(events: Arc<AtomicU8>) -> Result<Self> {
        let callback = EndpointCallback(events.clone()).into();
        // SAFETY: The worker initialized COM. Keep both interfaces alive on this
        // worker until unregistering. Registration borrows the callback reference.
        unsafe {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER)?;
            enumerator.RegisterEndpointNotificationCallback(&callback)?;
            // Refresh once to cover changes between launch and registration.
            events.fetch_or(PLAYBACK, Relaxed);
            Ok(Self {
                enumerator,
                callback,
            })
        }
    }
}

impl Drop for EndpointRegistration {
    fn drop(&mut self) {
        // SAFETY: Both interfaces are live on the owning COM worker. Never
        // unregister from inside the callback. If unregistering fails, retain
        // the callback reference in case Windows still holds its borrowed pointer.
        if unsafe {
            self.enumerator
                .UnregisterEndpointNotificationCallback(&self.callback)
        }
        .is_err()
        {
            std::mem::forget(self.callback.clone());
        }
    }
}

fn register_power() -> Option<HPOWERNOTIFY> {
    let mut parameters = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
        Callback: Some(on_power_event),
        Context: ptr::null_mut(),
    };
    let mut registration = ptr::null_mut();
    // SAFETY: The parameter and output storage live through registration. The
    // callback needs no context allocation and only updates a static atomic.
    let status = unsafe {
        PowerRegisterSuspendResumeNotification(
            DEVICE_NOTIFY_CALLBACK,
            HANDLE(ptr::from_mut(&mut parameters).cast()),
            &mut registration,
        )
    };
    (status == ERROR_SUCCESS).then_some(HPOWERNOTIFY(registration as isize))
}

unsafe extern "system" fn on_power_event(_: *const c_void, event: u32, _: *const c_void) -> u32 {
    // Windows sends automatic resume on every wake, followed by a second
    // interactive event on some wakes. Only the first needs a refresh.
    if event == PBT_APMRESUMEAUTOMATIC {
        RESUMED.store(true, Relaxed);
    }
    ERROR_SUCCESS.0
}
