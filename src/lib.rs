#[cfg(windows)]
mod platform;

#[cfg(any(windows, test))]
mod receiver_report;

#[cfg(windows)]
pub use platform::{
    listen_xbox_receiver, read_xbox_receiver_connection, read_xbox_receiver_controls,
    watch_xbox_receiver_controls,
};
#[cfg(windows)]
pub use receiver_report::HeadsetControlEvent;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConnectionState {
    Connected,
    Disconnected,
    Unknown,
}
mod routing;
#[cfg(windows)]
pub use platform::apply_changes;
#[cfg(windows)]
pub use platform::desktop;
#[cfg(windows)]
pub use platform::notifications;
#[cfg(windows)]
pub use platform::{EndpointControls, EndpointReading, read_endpoint_controls, read_playback};
pub use routing::*;
