use std::time::{Duration, Instant};

const DEVICE_SETTLE: Duration = Duration::from_millis(200);
const RECEIVER_INTERVAL: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum Refresh {
    Playback,
    Receiver,
}

#[derive(Default)]
pub struct Schedule {
    next_receiver: Option<Instant>,
    pending: Option<(Instant, Refresh)>,
}

impl Schedule {
    pub fn request(&mut self, now: Instant, refresh: Refresh) {
        // Bound the delay from the first event, even if Windows keeps sending
        // more events. A receiver check also reads playback and can serve both.
        let (deadline, queued) = self.pending.get_or_insert((now + DEVICE_SETTLE, refresh));
        if refresh > *queued {
            *deadline = now + DEVICE_SETTLE;
            *queued = refresh;
        }
    }

    pub fn receiver_finished(&mut self, now: Instant) {
        self.next_receiver = Some(now + RECEIVER_INTERVAL);
    }

    pub fn take(&mut self, now: Instant, busy: bool, poll_receiver: bool) -> Option<Refresh> {
        if busy {
            return None;
        }
        let pending = self.pending.filter(|(deadline, _)| now >= *deadline);
        let receiver_due = self.next_receiver.is_none_or(|deadline| now >= deadline);
        if receiver_due && (poll_receiver || pending.is_some_and(|(_, r)| r == Refresh::Receiver)) {
            if pending.is_some() {
                self.pending = None;
            }
            return Some(Refresh::Receiver);
        }
        if pending.is_some_and(|(_, r)| r == Refresh::Playback) {
            self.pending = None;
            return Some(Refresh::Playback);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notification_bursts_remain_queued_until_the_worker_is_idle() {
        let now = Instant::now();
        let mut schedule = Schedule::default();
        schedule.request(now, Refresh::Playback);
        schedule.request(now + Duration::from_millis(150), Refresh::Playback);
        assert_eq!(schedule.take(now, false, false), None);
        let settled = now + DEVICE_SETTLE;
        assert_eq!(schedule.take(settled, true, false), None);
        assert_eq!(
            schedule.take(settled, false, false),
            Some(Refresh::Playback)
        );
        assert_eq!(schedule.take(settled, false, false), None);
    }

    #[test]
    fn visible_battery_checks_share_the_receiver_interval() {
        let now = Instant::now();
        let mut schedule = Schedule::default();
        schedule.receiver_finished(now);
        assert_eq!(schedule.take(now, true, true), None);
        assert_eq!(
            schedule.take(now + Duration::from_secs(2), false, true),
            None
        );
        let due = now + RECEIVER_INTERVAL;
        assert_eq!(schedule.take(due, false, false), None);
        assert_eq!(schedule.take(due, false, true), Some(Refresh::Receiver));
        schedule.receiver_finished(due);
        assert_eq!(schedule.take(due + RECEIVER_INTERVAL, false, false), None);
    }

    #[test]
    fn playback_refresh_does_not_move_the_wireless_poll() {
        let now = Instant::now();
        let mut schedule = Schedule::default();
        schedule.receiver_finished(now);
        schedule.request(now, Refresh::Playback);
        assert_eq!(
            schedule.take(now + DEVICE_SETTLE, false, true),
            Some(Refresh::Playback)
        );
        assert_eq!(
            schedule.take(now + RECEIVER_INTERVAL, false, true),
            Some(Refresh::Receiver)
        );
    }

    #[test]
    fn resume_waits_for_the_receiver_and_consumes_pending_playback_work() {
        let now = Instant::now();
        let mut schedule = Schedule::default();
        schedule.receiver_finished(now);
        schedule.request(now, Refresh::Playback);
        schedule.request(now, Refresh::Receiver);
        assert_eq!(schedule.take(now + DEVICE_SETTLE, false, false), None);
        let due = now + RECEIVER_INTERVAL;
        assert_eq!(schedule.take(due, false, false), Some(Refresh::Receiver));
        schedule.receiver_finished(due);
        assert_eq!(schedule.take(due + RECEIVER_INTERVAL, false, false), None);
    }
}
