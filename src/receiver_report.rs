use crate::ConnectionState;

pub(crate) const REPORT_LEN: usize = 64;
const CHECKSUM_INDEX: usize = 62;
const REPORT_ID: u8 = 0x02;
const TRANSACTION: u8 = 0x60;
const HEADSET_DIRECTION: u8 = 0x80;
const BATTERY_QUERY: u8 = 0x21;

// This GET asks the receiver for a new headset reading. It has no setting to apply.
pub(crate) const fn battery_query() -> [u8; REPORT_LEN] {
    let mut report = [0; REPORT_LEN];
    report[0] = REPORT_ID;
    report[2] = TRANSACTION;
    report[6] = 5;
    report[9] = HEADSET_DIRECTION;
    report[10] = BATTERY_QUERY;
    report[CHECKSUM_INDEX] = REPORT_ID ^ TRANSACTION ^ 5 ^ HEADSET_DIRECTION ^ BATTERY_QUERY;
    report
}

pub(crate) fn decode_battery_reply(report: &[u8]) -> Option<ConnectionState> {
    let report: &[u8; REPORT_LEN] = report.try_into().ok()?;
    if report[0] != REPORT_ID
        || report[1] != 0x02
        || report[2] != TRANSACTION
        || report[6] != 5
        || report[9..13] != [HEADSET_DIRECTION, BATTERY_QUERY, 0x01, 0x01]
        || report[..CHECKSUM_INDEX]
            .iter()
            .fold(0, |xor, byte| xor ^ byte)
            != report[CHECKSUM_INDEX]
    {
        return None;
    }

    match report[13] {
        0..=100 => Some(ConnectionState::Connected),
        0xff => Some(ConnectionState::Disconnected),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(value: u8) -> [u8; REPORT_LEN] {
        let mut report = battery_query();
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
        assert_eq!(decode_battery_reply(&battery_query()), None);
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
}
