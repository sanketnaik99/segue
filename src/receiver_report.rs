use crate::ConnectionState;

pub(crate) const REPORT_LEN: usize = 64;
const CHECKSUM_INDEX: usize = 62;
const REPORT_ID: u8 = 0x02;
const TRANSACTION: u8 = 0x60;
const HEADSET_DIRECTION: u8 = 0x80;
pub(crate) const BATTERY_QUERY: u8 = 0x21;
pub(crate) const BALANCE_QUERY: u8 = 0x5c;
pub(crate) const MUTE_QUERY: u8 = 0x55;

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

pub(crate) fn decode_headset_reply(report: &[u8], command: u8) -> Option<u8> {
    decode_value(report, HEADSET_DIRECTION, command, 1)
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

pub(crate) fn decode_battery_reply(report: &[u8]) -> Option<ConnectionState> {
    match decode_headset_reply(report, BATTERY_QUERY)? {
        0..=100 => Some(ConnectionState::Connected),
        0xff => Some(ConnectionState::Disconnected),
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
    fn accepts_linked_and_idle_reports() {
        for value in [0, 42, 100] {
            assert_eq!(
                decode_battery_reply(&reply(value)),
                Some(ConnectionState::Connected)
            );
        }
        assert_eq!(
            decode_battery_reply(&reply(0xff)),
            Some(ConnectionState::Disconnected)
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
}
