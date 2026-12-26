#[cfg(windows)]
mod platform;

mod receiver_report;
mod thx;

#[cfg(windows)]
pub use platform::thx::read_thx_status;
#[cfg(windows)]
pub use platform::{
    HeadsetSettingWrite, listen_xbox_receiver, read_xbox_receiver_charging,
    read_xbox_receiver_connection, read_xbox_receiver_controls, read_xbox_receiver_headset_info,
    read_xbox_receiver_status, watch_xbox_receiver_controls, write_xbox_receiver_setting,
};
pub use receiver_report::{
    AncMode, AncState, BtCallAction, EQ_BAND_COUNT, EQ_FREQUENCIES, HeadsetControlEvent,
    HeadsetInfo, HyperSpeedMode, MicPresetEq, RollerFunction, SpeakerEqSlot,
};
pub use thx::{ThxMicSettings, ThxStatus, parse_thx_mic_properties};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CaptureMicStatus {
    pub name: String,
    pub volume: u8,
    pub muted: bool,
}

/// Picks the unique active wireless BlackShark capture microphone, ignoring
/// wired USB endpoints and returning `None` if multiple candidates match.
pub fn select_wireless_capture_mic<I>(endpoints: I) -> Option<CaptureMicStatus>
where
    I: IntoIterator<Item = CaptureMicStatus>,
{
    let mut matches = endpoints.into_iter().filter(|ep| {
        let lower = ep.name.to_ascii_lowercase();
        lower.contains("blackshark v3 pro xbox") && !lower.contains("usb -")
    });
    let first = matches.next()?;
    matches.next().is_none().then_some(first)
}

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
pub use platform::{
    EndpointControls, EndpointReading, read_endpoint_controls, read_playback, set_capture_mic_mute,
    set_capture_mic_volume,
};
pub use routing::*;

#[cfg(test)]
mod capture_tests {
    use super::*;

    fn mic(name: &str) -> CaptureMicStatus {
        CaptureMicStatus {
            name: name.into(),
            volume: 80,
            muted: false,
        }
    }

    #[test]
    fn selects_only_unique_wireless_blackshark_mic() {
        assert_eq!(
            select_wireless_capture_mic([
                mic("Microphone (BlackShark V3 Pro XBOX USB - Chat)"),
                mic("Microphone (BlackShark V3 Pro XBOX - Chat)"),
                mic("Line In (Realtek)"),
            ]),
            Some(mic("Microphone (BlackShark V3 Pro XBOX - Chat)"))
        );
        assert_eq!(
            select_wireless_capture_mic([
                mic("Microphone (BlackShark V3 Pro XBOX - Chat)"),
                mic("Microphone (BlackShark V3 Pro XBOX - Alt)"),
            ]),
            None
        );
        assert_eq!(
            select_wireless_capture_mic([mic("Microphone (BlackShark V3 Pro XBOX USB - Chat)")]),
            None
        );
    }
}
