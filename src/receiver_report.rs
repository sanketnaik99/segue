use crate::ConnectionState;

pub(crate) const REPORT_LEN: usize = 64;
const CHECKSUM_INDEX: usize = 62;
const REPORT_ID: u8 = 0x02;
const TRANSACTION: u8 = 0x60;
const HEADSET_DIRECTION: u8 = 0x80;
pub(crate) const CHARGING_QUERY: u8 = 0x2a;
pub(crate) const BATTERY_QUERY: u8 = 0x21;
pub(crate) const BALANCE_QUERY: u8 = 0x5c;
pub(crate) const MUTE_QUERY: u8 = 0x55;
pub(crate) const FIRMWARE_VERSION_QUERY: u8 = 0x02;
pub(crate) const ANC_QUERY: u8 = 0x12;
pub(crate) const SPEAKER_EQ_BAND_QUERY: u8 = 0x15;
pub(crate) const MIC_PRESET_EQ_QUERY: u8 = 0x16;
pub(crate) const MIC_CUSTOM_EQ_QUERY: u8 = 0x17;
pub(crate) const BT_CALL_ACTION_QUERY: u8 = 0x5d;
pub(crate) const SET_SIDETONE_ENABLE: u8 = 0x98;
pub(crate) const SET_SIDETONE_VOLUME: u8 = 0x99;
pub(crate) const SET_MIC_PRESET_EQ: u8 = 0x96;
pub(crate) const SET_MIC_CUSTOM_EQ: u8 = 0x97;
pub(crate) const SET_SPEAKER_EQ_BAND: u8 = 0x95;
pub(crate) const SET_SPEAKER_EQ_ORDER: u8 = 0xe0;
pub(crate) const SET_EQ_ORDER_UPDATE: u8 = 0xe1;
pub(crate) const SET_ANC: u8 = 0x92;
pub(crate) const SET_SILENCE_DETECTION: u8 = 0xac;
pub(crate) const SET_BT_CALL_ACTION: u8 = 0xdd;
pub(crate) const SET_HYPERSPEED_MODE: u8 = 0xdf;
pub(crate) const SET_LED_STATUS: u8 = 0xe6;
pub(crate) const SET_ROLLER_FUNCTION: u8 = 0xea;
pub(crate) const SIDETONE_QUERY: u8 = 0x19;
pub(crate) const SILENCE_DETECTION_QUERY: u8 = 0x2c;
pub(crate) const HYPERSPEED_MODE_QUERY: u8 = 0x5f;
pub(crate) const SPEAKER_EQ_ORDER_QUERY: u8 = 0x60;
pub(crate) const LED_STATUS_QUERY: u8 = 0x66;
pub(crate) const ROLLER_FUNCTION_QUERY: u8 = 0x6a;

pub const EQ_BAND_COUNT: usize = 10;
pub const EQ_FREQUENCIES: [&str; EQ_BAND_COUNT] = [
    "31", "63", "125", "250", "500", "1k", "2k", "4k", "8k", "16k",
];

// A GET has no setting payload.
pub(crate) const fn headset_query(command: u8) -> [u8; REPORT_LEN] {
    let mut report = [0; REPORT_LEN];
    report[0] = REPORT_ID;
    report[2] = TRANSACTION;
    report[6] = 5;
    report[9] = HEADSET_DIRECTION;
    report[10] = command;
    report[CHECKSUM_INDEX] = REPORT_ID ^ TRANSACTION ^ 5 ^ HEADSET_DIRECTION ^ command;
    report
}

// A parameterized GET sends one argument byte (such as an EQ slot index).
pub(crate) const fn headset_query_with_arg(command: u8, arg: u8) -> [u8; REPORT_LEN] {
    let mut report = [0; REPORT_LEN];
    report[0] = REPORT_ID;
    report[2] = TRANSACTION;
    report[6] = 6;
    report[9] = HEADSET_DIRECTION;
    report[10] = command;
    report[12] = 1;
    report[13] = arg;
    report[CHECKSUM_INDEX] = REPORT_ID ^ TRANSACTION ^ 6 ^ HEADSET_DIRECTION ^ command ^ 1 ^ arg;
    report
}

// A SET packet writes `payload` (at most 16 bytes for the supported settings).
pub(crate) fn headset_set_packet(command: u8, payload: &[u8]) -> Option<[u8; REPORT_LEN]> {
    if payload.is_empty() || 13 + payload.len() > CHECKSUM_INDEX {
        return None;
    }
    let mut report = [0; REPORT_LEN];
    let len = payload.len() as u8;
    report[0] = REPORT_ID;
    report[2] = TRANSACTION;
    report[6] = len + 4;
    report[9] = HEADSET_DIRECTION;
    report[10] = command;
    report[12] = len;
    report[13..13 + payload.len()].copy_from_slice(payload);
    report[CHECKSUM_INDEX] = report[..CHECKSUM_INDEX]
        .iter()
        .fold(0, |xor, byte| xor ^ byte);
    Some(report)
}

pub(crate) fn decode_set_ack(report: &[u8], command: u8) -> Option<()> {
    (decode_headset_reply(report, command)? == 0).then_some(())
}

pub(crate) fn decode_headset_reply(report: &[u8], command: u8) -> Option<u8> {
    decode_value(report, HEADSET_DIRECTION, command, 1)
}

pub(crate) fn decode_headset_payload(report: &[u8], command: u8) -> Option<&[u8]> {
    let report: &[u8; REPORT_LEN] = report.try_into().ok()?;
    if report[0] != REPORT_ID
        || report[1] != 0x02
        || report[2] != TRANSACTION
        || report[9..12] != [HEADSET_DIRECTION, command, 0x01]
        || report[..CHECKSUM_INDEX]
            .iter()
            .fold(0, |xor, byte| xor ^ byte)
            != report[CHECKSUM_INDEX]
    {
        return None;
    }
    let len = usize::from(report[12]);
    let end = 13usize.checked_add(len)?;
    if end > CHECKSUM_INDEX || usize::from(report[6]) != len + 4 {
        return None;
    }
    Some(&report[13..end])
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AncMode {
    Off,
    Anc,
    Ambient,
    Unknown(u8),
}

impl AncMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Anc => "ANC",
            Self::Ambient => "Ambient",
            Self::Unknown(_) => "Unknown",
        }
    }

    pub const fn code(self) -> Option<u8> {
        match self {
            Self::Off => Some(0),
            Self::Anc => Some(1),
            Self::Ambient => Some(0x50),
            Self::Unknown(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AncState {
    pub mode: AncMode,
    pub level: u8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MicPresetEq {
    Default,
    MicBoost,
    Broadcast,
    Conference,
    Unknown(u8),
}

impl MicPresetEq {
    pub fn label(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::MicBoost => "Mic boost",
            Self::Broadcast => "Broadcast",
            Self::Conference => "Conference",
            Self::Unknown(_) => "Custom / Other",
        }
    }

    pub const fn code(self) -> Option<u8> {
        match self {
            Self::Default => Some(32),
            Self::MicBoost => Some(33),
            Self::Broadcast => Some(34),
            Self::Conference => Some(35),
            Self::Unknown(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BtCallAction {
    DoNothing,
    LowerVolume,
    Mute,
    Unknown(u8),
}

impl BtCallAction {
    pub fn label(self) -> &'static str {
        match self {
            Self::DoNothing => "Do nothing",
            Self::LowerVolume => "Lower volume",
            Self::Mute => "Mute",
            Self::Unknown(_) => "Unknown",
        }
    }

    pub const fn code(self) -> Option<u8> {
        match self {
            Self::DoNothing => Some(0),
            Self::LowerVolume => Some(1),
            Self::Mute => Some(2),
            Self::Unknown(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RollerFunction {
    GameChatBalance,
    BluetoothVolume,
    Unknown(u8),
}

impl RollerFunction {
    pub fn label(self) -> &'static str {
        match self {
            Self::GameChatBalance => "Game/Chat balance",
            Self::BluetoothVolume => "Bluetooth volume",
            Self::Unknown(_) => "Unknown",
        }
    }

    pub const fn code(self) -> Option<u8> {
        match self {
            Self::GameChatBalance => Some(0),
            Self::BluetoothVolume => Some(3),
            Self::Unknown(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HyperSpeedMode {
    Range,
    UltraLowLatency,
    Unknown(u8),
}

impl HyperSpeedMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Range => "Range",
            Self::UltraLowLatency => "Ultra low latency",
            Self::Unknown(_) => "Unknown",
        }
    }

    pub const fn code(self) -> Option<u8> {
        match self {
            Self::Range => Some(0),
            Self::UltraLowLatency => Some(1),
            Self::Unknown(_) => None,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SpeakerEqSlot {
    pub index: u8,
    pub voice_prompt_index: u8,
    pub enabled: bool,
    pub active: bool,
    pub cloud_eq_id: u8,
    pub custom: bool,
    pub bands: Option<[i8; EQ_BAND_COUNT]>,
}

impl SpeakerEqSlot {
    pub fn label(&self) -> String {
        if self.custom {
            return "Custom".into();
        }
        match self.cloud_eq_id {
            0 => "Default".into(),
            1 => "Game".into(),
            2 => "Music".into(),
            3 => "Movie".into(),
            11 => "Counter-Strike 2".into(),
            12 => "Fortnite".into(),
            13 => "Call of Duty".into(),
            14 => "Apex Legends".into(),
            15 => "Halo Infinite".into(),
            _ => format!("Slot {}", self.index + 1),
        }
    }
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct HeadsetInfo {
    pub firmware_version: Option<String>,
    pub anc: Option<AncState>,
    pub sidetone: Option<u8>,
    pub auto_power_off_minutes: Option<u8>,
    pub hyperspeed_mode: Option<HyperSpeedMode>,
    pub mic_preset_eq: Option<MicPresetEq>,
    pub mic_custom_eq: Option<[i8; EQ_BAND_COUNT]>,
    pub speaker_eq_slots: Vec<SpeakerEqSlot>,
    pub led_status: Option<u8>,
    pub roller_function: Option<RollerFunction>,
    pub bt_call_action: Option<BtCallAction>,
}

impl HeadsetInfo {
    pub fn active_speaker_eq(&self) -> Option<&SpeakerEqSlot> {
        self.speaker_eq_slots
            .iter()
            .find(|slot| slot.active)
            .or_else(|| self.speaker_eq_slots.first())
    }
}

pub(crate) fn encode_signed_eq_band(gain: i8) -> Option<u8> {
    if !(-12..=12).contains(&gain) {
        return None;
    }
    if gain < 0 {
        Some(0x80 | gain.unsigned_abs())
    } else {
        Some(gain as u8)
    }
}

pub(crate) fn encode_eq_bands(bands: &[i8; EQ_BAND_COUNT]) -> Option<[u8; EQ_BAND_COUNT]> {
    let mut encoded = [0u8; EQ_BAND_COUNT];
    for (dst, &gain) in encoded.iter_mut().zip(bands) {
        *dst = encode_signed_eq_band(gain)?;
    }
    Some(encoded)
}

/// Decodes sign-magnitude EQ gain bytes (`0x80 | magnitude` for negative values).
pub(crate) fn decode_signed_eq_band(raw: u8) -> Option<i8> {
    let magnitude = i8::try_from(raw & 0x7f).ok()?;
    if magnitude > 12 {
        return None;
    }
    if raw & 0x80 != 0 {
        Some(-magnitude)
    } else {
        Some(magnitude)
    }
}

pub(crate) fn decode_firmware_version_reply(report: &[u8]) -> Option<String> {
    let payload = decode_headset_payload(report, FIRMWARE_VERSION_QUERY)?;
    if payload.len() < 4 {
        return None;
    }
    Some(format!(
        "{}.{}.{}.{}",
        payload[0], payload[1], payload[2], payload[3]
    ))
}

pub(crate) fn decode_anc_reply(report: &[u8]) -> Option<AncState> {
    let payload = decode_headset_payload(report, ANC_QUERY)?;
    if payload.len() != 2 {
        return None;
    }
    let mode = match payload[0] {
        0 => AncMode::Off,
        1 => AncMode::Anc,
        0x50 => AncMode::Ambient,
        other => AncMode::Unknown(other),
    };
    (payload[1] <= 4).then_some(AncState {
        mode,
        level: payload[1],
    })
}

pub(crate) fn decode_mic_preset_reply(report: &[u8]) -> Option<MicPresetEq> {
    let value = decode_headset_reply(report, MIC_PRESET_EQ_QUERY)?;
    if value == 0xff {
        return None;
    }
    Some(match value {
        32 => MicPresetEq::Default,
        33 => MicPresetEq::MicBoost,
        34 => MicPresetEq::Broadcast,
        35 => MicPresetEq::Conference,
        other => MicPresetEq::Unknown(other),
    })
}

pub(crate) fn decode_bt_call_action_reply(report: &[u8]) -> Option<BtCallAction> {
    let value = decode_headset_reply(report, BT_CALL_ACTION_QUERY)?;
    if value == 0xff {
        return None;
    }
    Some(match value {
        0 => BtCallAction::DoNothing,
        1 => BtCallAction::LowerVolume,
        2 => BtCallAction::Mute,
        other => BtCallAction::Unknown(other),
    })
}

pub(crate) fn decode_mic_custom_eq_reply(report: &[u8]) -> Option<[i8; EQ_BAND_COUNT]> {
    let payload = decode_headset_payload(report, MIC_CUSTOM_EQ_QUERY)?;
    if payload.len() != EQ_BAND_COUNT {
        return None;
    }
    let mut bands = [0i8; EQ_BAND_COUNT];
    for (dst, raw) in bands.iter_mut().zip(payload) {
        *dst = decode_signed_eq_band(*raw)?;
    }
    Some(bands)
}

pub(crate) fn decode_sidetone_reply(report: &[u8]) -> Option<u8> {
    let value = decode_headset_reply(report, SIDETONE_QUERY)?;
    (value <= 15).then_some(value)
}

pub(crate) fn decode_silence_detection_reply(report: &[u8]) -> Option<u8> {
    let value = decode_headset_reply(report, SILENCE_DETECTION_QUERY)?;
    (value != 0xff).then_some(value)
}

pub(crate) fn decode_hyperspeed_mode_reply(report: &[u8]) -> Option<HyperSpeedMode> {
    let value = decode_headset_reply(report, HYPERSPEED_MODE_QUERY)?;
    if value == 0xff {
        return None;
    }
    Some(match value {
        0 => HyperSpeedMode::Range,
        1 => HyperSpeedMode::UltraLowLatency,
        other => HyperSpeedMode::Unknown(other),
    })
}

pub(crate) fn decode_speaker_eq_order_reply(report: &[u8]) -> Option<SpeakerEqSlot> {
    let payload = decode_headset_payload(report, SPEAKER_EQ_ORDER_QUERY)?;
    if payload.len() != 6 || payload[2] > 1 || payload[3] > 1 || payload[5] > 1 {
        return None;
    }
    Some(SpeakerEqSlot {
        index: payload[0],
        voice_prompt_index: payload[1],
        enabled: payload[2] == 1,
        active: payload[3] == 1,
        cloud_eq_id: payload[4],
        custom: payload[5] == 1,
        bands: None,
    })
}

pub(crate) fn decode_speaker_eq_band_reply(
    report: &[u8],
    expected_slot: u8,
) -> Option<[i8; EQ_BAND_COUNT]> {
    let payload = decode_headset_payload(report, SPEAKER_EQ_BAND_QUERY)?;
    if payload.len() != EQ_BAND_COUNT + 1 || payload[0] != expected_slot {
        return None;
    }
    let mut bands = [0i8; EQ_BAND_COUNT];
    for (dst, raw) in bands.iter_mut().zip(&payload[1..]) {
        *dst = decode_signed_eq_band(*raw)?;
    }
    Some(bands)
}

pub(crate) fn decode_led_status_reply(report: &[u8]) -> Option<u8> {
    let value = decode_headset_reply(report, LED_STATUS_QUERY)?;
    (value <= 2).then_some(value)
}

pub(crate) fn decode_roller_function_reply(report: &[u8]) -> Option<RollerFunction> {
    let value = decode_headset_reply(report, ROLLER_FUNCTION_QUERY)?;
    if value == 0xff {
        return None;
    }
    Some(match value {
        0 => RollerFunction::GameChatBalance,
        3 => RollerFunction::BluetoothVolume,
        other => RollerFunction::Unknown(other),
    })
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HeadsetControlEvent {
    Balance(u8),
    MicMuted(bool),
}

pub(crate) fn decode_control_event(report: &[u8]) -> Option<HeadsetControlEvent> {
    let command = *report.get(10)?;
    let value = decode_value(report, 0, command, 2)?;
    match (command, value) {
        (BALANCE_QUERY, 0..=20) => Some(HeadsetControlEvent::Balance(value)),
        (MUTE_QUERY, 0..=1) => Some(HeadsetControlEvent::MicMuted(value == 1)),
        _ => None,
    }
}

fn decode_value(report: &[u8], target: u8, command: u8, kind: u8) -> Option<u8> {
    let report: &[u8; REPORT_LEN] = report.try_into().ok()?;
    if report[0] != REPORT_ID
        || report[1] != 0x02
        || report[2] != TRANSACTION
        || report[6] != 5
        || report[9..13] != [target, command, kind, 0x01]
        || report[..CHECKSUM_INDEX]
            .iter()
            .fold(0, |xor, byte| xor ^ byte)
            != report[CHECKSUM_INDEX]
    {
        return None;
    }

    Some(report[13])
}

pub(crate) fn decode_charging_reply(report: &[u8]) -> Option<bool> {
    match decode_headset_payload(report, CHARGING_QUERY)? {
        [0] => Some(false),
        [1] => Some(true),
        _ => None,
    }
}

pub(crate) fn decode_battery_reply(report: &[u8]) -> Option<(ConnectionState, Option<u8>)> {
    match decode_headset_reply(report, BATTERY_QUERY)? {
        level @ 0..=100 => Some((ConnectionState::Connected, Some(level))),
        0xff => Some((ConnectionState::Disconnected, None)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(value: u8) -> [u8; REPORT_LEN] {
        let mut report = headset_query(BATTERY_QUERY);
        report[1] = 0x02;
        report[11] = 0x01;
        report[12] = 0x01;
        report[13] = value;
        report[CHECKSUM_INDEX] ^= 0x02 ^ 0x01 ^ 0x01 ^ value;
        report
    }

    #[test]
    fn charging_requires_a_valid_single_flag() {
        assert_eq!(decode_charging_reply(&reply(1)), None);
        for (value, expected) in [(0, Some(false)), (1, Some(true)), (2, None), (255, None)] {
            let mut report = reply(value);
            report[10] = CHARGING_QUERY;
            report[CHECKSUM_INDEX] ^= BATTERY_QUERY ^ CHARGING_QUERY;
            assert_eq!(decode_charging_reply(&report), expected);
            report[CHECKSUM_INDEX] ^= 1;
            assert_eq!(decode_charging_reply(&report), None);
        }
    }

    #[test]
    fn accepts_linked_and_idle_reports() {
        for value in [0, 42, 100] {
            assert_eq!(
                decode_battery_reply(&reply(value)),
                Some((ConnectionState::Connected, Some(value)))
            );
        }
        assert_eq!(
            decode_battery_reply(&reply(0xff)),
            Some((ConnectionState::Disconnected, None))
        );
        assert_eq!(decode_battery_reply(&reply(101)), None);
    }

    #[test]
    fn ignores_unsolicited_failed_or_malformed_reports() {
        assert_eq!(decode_battery_reply(&reply(42)[..50]), None);
        assert_eq!(decode_battery_reply(&headset_query(BATTERY_QUERY)), None);
        for (offset, value) in [(1, 4), (2, 0x61), (6, 6), (10, 0x2a), (11, 2), (12, 0)] {
            let mut report = reply(42);
            report[CHECKSUM_INDEX] ^= report[offset] ^ value;
            report[offset] = value;
            assert_eq!(decode_battery_reply(&report), None);
        }
        let mut report = reply(42);
        report[CHECKSUM_INDEX] ^= 1;
        assert_eq!(decode_battery_reply(&report), None);
    }

    #[test]
    fn control_events_require_valid_physical_reports() {
        let event = |command, kind, value| {
            let mut report = [0; REPORT_LEN];
            report[..14]
                .copy_from_slice(&[2, 2, 0x60, 0, 0, 0, 5, 0, 0, 0, command, kind, 1, value]);
            report[CHECKSUM_INDEX] = report[..CHECKSUM_INDEX]
                .iter()
                .fold(0, |xor, byte| xor ^ byte);
            report
        };
        assert_eq!(
            decode_control_event(&event(BALANCE_QUERY, 2, 20)),
            Some(HeadsetControlEvent::Balance(20))
        );
        assert_eq!(
            decode_control_event(&event(MUTE_QUERY, 2, 0)),
            Some(HeadsetControlEvent::MicMuted(false))
        );
        assert_eq!(decode_control_event(&event(MUTE_QUERY, 2, 0xff)), None);
        assert_eq!(decode_control_event(&event(BALANCE_QUERY, 1, 10)), None);
        let mut corrupted = event(MUTE_QUERY, 2, 1);
        corrupted[CHECKSUM_INDEX] ^= 1;
        assert_eq!(decode_control_event(&corrupted), None);
    }

    fn payload_reply(command: u8, payload: &[u8]) -> [u8; REPORT_LEN] {
        let mut report = [0; REPORT_LEN];
        let len = payload.len() as u8;
        report[0] = REPORT_ID;
        report[1] = 0x02;
        report[2] = TRANSACTION;
        report[6] = len + 4;
        report[9] = HEADSET_DIRECTION;
        report[10] = command;
        report[11] = 0x01;
        report[12] = len;
        report[13..13 + payload.len()].copy_from_slice(payload);
        report[CHECKSUM_INDEX] = report[..CHECKSUM_INDEX]
            .iter()
            .fold(0, |xor, byte| xor ^ byte);
        report
    }

    #[test]
    fn decodes_firmware_version_anc_sidetone_led_and_roller() {
        assert_eq!(
            decode_firmware_version_reply(&payload_reply(
                FIRMWARE_VERSION_QUERY,
                &[1, 2, 3, 4, 1, 2, 3, 4]
            )),
            Some("1.2.3.4".into())
        );
        assert_eq!(
            decode_firmware_version_reply(&payload_reply(FIRMWARE_VERSION_QUERY, &[1, 2, 3])),
            None
        );

        assert_eq!(
            decode_anc_reply(&payload_reply(ANC_QUERY, &[0, 3])),
            Some(AncState {
                mode: AncMode::Off,
                level: 3,
            })
        );
        assert_eq!(decode_anc_reply(&payload_reply(ANC_QUERY, &[0, 5])), None);

        assert_eq!(
            decode_sidetone_reply(&payload_reply(SIDETONE_QUERY, &[12])),
            Some(12)
        );
        assert_eq!(
            decode_sidetone_reply(&payload_reply(SIDETONE_QUERY, &[16])),
            None
        );

        assert_eq!(
            decode_led_status_reply(&payload_reply(LED_STATUS_QUERY, &[2])),
            Some(2)
        );
        assert_eq!(
            decode_led_status_reply(&payload_reply(LED_STATUS_QUERY, &[3])),
            None
        );

        assert_eq!(
            decode_roller_function_reply(&payload_reply(ROLLER_FUNCTION_QUERY, &[0])),
            Some(RollerFunction::GameChatBalance)
        );
        assert_eq!(
            decode_roller_function_reply(&payload_reply(ROLLER_FUNCTION_QUERY, &[0xff])),
            None
        );

        assert_eq!(
            decode_silence_detection_reply(&payload_reply(SILENCE_DETECTION_QUERY, &[15])),
            Some(15)
        );
        assert_eq!(
            decode_silence_detection_reply(&payload_reply(SILENCE_DETECTION_QUERY, &[0xff])),
            None
        );

        assert_eq!(
            decode_hyperspeed_mode_reply(&payload_reply(HYPERSPEED_MODE_QUERY, &[1])),
            Some(HyperSpeedMode::UltraLowLatency)
        );
        assert_eq!(
            decode_hyperspeed_mode_reply(&payload_reply(HYPERSPEED_MODE_QUERY, &[0xff])),
            None
        );
    }

    #[test]
    fn decodes_mic_and_speaker_eq_with_sign_magnitude_bytes() {
        assert_eq!(
            decode_mic_preset_reply(&payload_reply(MIC_PRESET_EQ_QUERY, &[35])),
            Some(MicPresetEq::Conference)
        );
        assert_eq!(
            decode_mic_preset_reply(&payload_reply(MIC_PRESET_EQ_QUERY, &[0xff])),
            None
        );

        let raw_mic = [0x86, 0x85, 0x84, 0x81, 0, 1, 2, 3, 12, 0x8c];
        assert_eq!(
            decode_mic_custom_eq_reply(&payload_reply(MIC_CUSTOM_EQ_QUERY, &raw_mic)),
            Some([-6, -5, -4, -1, 0, 1, 2, 3, 12, -12])
        );
        assert_eq!(
            decode_mic_custom_eq_reply(&payload_reply(
                MIC_CUSTOM_EQ_QUERY,
                &[13, 0, 0, 0, 0, 0, 0, 0, 0, 0]
            )),
            None
        );

        let slot = decode_speaker_eq_order_reply(&payload_reply(
            SPEAKER_EQ_ORDER_QUERY,
            &[2, 3, 1, 1, 3, 0],
        ))
        .unwrap();
        assert_eq!(slot.index, 2);
        assert!(slot.enabled);
        assert!(slot.active);
        assert_eq!(slot.label(), "Movie");

        let raw_spk = [2, 3, 2, 1, 0, 0x81, 0x82, 0, 1, 2, 3];
        assert_eq!(
            decode_speaker_eq_band_reply(&payload_reply(SPEAKER_EQ_BAND_QUERY, &raw_spk), 2),
            Some([3, 2, 1, 0, -1, -2, 0, 1, 2, 3])
        );
        assert_eq!(
            decode_speaker_eq_band_reply(&payload_reply(SPEAKER_EQ_BAND_QUERY, &raw_spk), 1),
            None
        );
    }

    #[test]
    fn parameterized_query_sets_valid_checksum() {
        let query = headset_query_with_arg(SPEAKER_EQ_ORDER_QUERY, 4);
        assert_eq!(query[0], REPORT_ID);
        assert_eq!(query[6], 6);
        assert_eq!(query[10], SPEAKER_EQ_ORDER_QUERY);
        assert_eq!(query[12], 1);
        assert_eq!(query[13], 4);
        assert_eq!(
            query[..CHECKSUM_INDEX]
                .iter()
                .fold(0, |xor, byte| xor ^ byte),
            query[CHECKSUM_INDEX]
        );
    }

    #[test]
    fn set_packets_and_acks_match_verified_framing() {
        let anc = headset_set_packet(SET_ANC, &[0x50, 4]).unwrap();
        assert_eq!(anc[0], REPORT_ID);
        assert_eq!(anc[2], TRANSACTION);
        assert_eq!(anc[6], 6);
        assert_eq!(anc[9..15], [HEADSET_DIRECTION, SET_ANC, 0, 2, 0x50, 4]);
        assert_eq!(
            anc[..CHECKSUM_INDEX].iter().fold(0, |xor, byte| xor ^ byte),
            anc[CHECKSUM_INDEX]
        );
        assert_eq!(headset_set_packet(SET_ANC, &[]), None);

        assert_eq!(
            decode_set_ack(&payload_reply(SET_LED_STATUS, &[0]), SET_LED_STATUS),
            Some(())
        );
        assert_eq!(
            decode_set_ack(&payload_reply(SET_LED_STATUS, &[1]), SET_LED_STATUS),
            None
        );

        assert_eq!(
            decode_anc_reply(&payload_reply(ANC_QUERY, &[1, 2])),
            Some(AncState {
                mode: AncMode::Anc,
                level: 2,
            })
        );
        assert_eq!(
            decode_anc_reply(&payload_reply(ANC_QUERY, &[0x50, 3])),
            Some(AncState {
                mode: AncMode::Ambient,
                level: 3,
            })
        );
        assert_eq!(
            decode_mic_preset_reply(&payload_reply(MIC_PRESET_EQ_QUERY, &[32])),
            Some(MicPresetEq::Default)
        );
        assert_eq!(
            decode_mic_preset_reply(&payload_reply(MIC_PRESET_EQ_QUERY, &[33])),
            Some(MicPresetEq::MicBoost)
        );
        assert_eq!(
            decode_mic_preset_reply(&payload_reply(MIC_PRESET_EQ_QUERY, &[34])),
            Some(MicPresetEq::Broadcast)
        );
        assert_eq!(
            decode_bt_call_action_reply(&payload_reply(BT_CALL_ACTION_QUERY, &[0])),
            Some(BtCallAction::DoNothing)
        );
        assert_eq!(
            decode_bt_call_action_reply(&payload_reply(BT_CALL_ACTION_QUERY, &[1])),
            Some(BtCallAction::LowerVolume)
        );
        assert_eq!(
            decode_bt_call_action_reply(&payload_reply(BT_CALL_ACTION_QUERY, &[2])),
            Some(BtCallAction::Mute)
        );
        assert_eq!(
            decode_bt_call_action_reply(&payload_reply(BT_CALL_ACTION_QUERY, &[0xff])),
            None
        );

        let eq = [-12, -6, -1, 0, 1, 2, 3, 6, 10, 12];
        let encoded = encode_eq_bands(&eq).unwrap();
        assert_eq!(
            decode_mic_custom_eq_reply(&payload_reply(MIC_CUSTOM_EQ_QUERY, &encoded)),
            Some(eq)
        );
        assert_eq!(encode_signed_eq_band(-13), None);
        assert_eq!(encode_signed_eq_band(13), None);
        assert_eq!(
            decode_hyperspeed_mode_reply(&payload_reply(HYPERSPEED_MODE_QUERY, &[0])),
            Some(HyperSpeedMode::Range)
        );
        assert_eq!(
            decode_roller_function_reply(&payload_reply(ROLLER_FUNCTION_QUERY, &[3])),
            Some(RollerFunction::BluetoothVolume)
        );
    }
}
