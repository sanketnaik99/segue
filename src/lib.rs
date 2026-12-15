#[cfg(windows)]
mod platform;

#[cfg(any(windows, test))]
mod receiver_report;

#[cfg(windows)]
pub use platform::read_xbox_receiver_connection;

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
pub use platform::read_playback;
pub use routing::*;
