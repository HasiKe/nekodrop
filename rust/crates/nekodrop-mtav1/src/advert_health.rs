// SPDX-License-Identifier: GPL-2.0-only
//! Recovery policy for the v1 advertisers. No WinRT here, so it can be tested.

use nekodrop_transfer::restart_gate::RestartGate;
use std::time::{Duration, Instant};

/// GATT `0x9955`, marker `0x3331`, brand frame, name frame.
pub const ADVERTISERS: usize = 4;

const HOLD: Duration = Duration::from_secs(6);
const FIRST_PAUSE: Duration = Duration::from_secs(10);
const MAX_PAUSE: Duration = Duration::from_secs(60);
/// Let one start settle before the next: each makes Windows reshuffle them all.
const SPACING: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recovery {
    None,
    /// Start this one again. The GATT service of the others stays up.
    Restart(usize),
    /// All are gone, for example after Bluetooth was switched off and on.
    Rebuild,
}

pub struct AdvertHealth {
    each: [RestartGate; ADVERTISERS],
    all: RestartGate,
    last: Option<Instant>,
}

impl AdvertHealth {
    pub fn new() -> Self {
        let gate = RestartGate::new(HOLD, FIRST_PAUSE, MAX_PAUSE);
        Self {
            each: std::array::from_fn(|_| gate.clone()),
            all: gate,
            last: None,
        }
    }

    /// `in_use`: a phone is reading or writing our GATT service, or sending files.
    pub fn next(&mut self, now: Instant, aborted: [bool; ADVERTISERS], in_use: bool) -> Recovery {
        if in_use || self.last.is_some_and(|at| now.saturating_duration_since(at) < SPACING) {
            return Recovery::None;
        }
        let all_down = aborted.iter().all(|down| *down);
        if self.all.observe(now, all_down) {
            self.last = Some(now);
            return Recovery::Rebuild;
        }
        if all_down {
            return Recovery::None;
        }
        for (i, gate) in self.each.iter_mut().enumerate() {
            if gate.observe(now, aborted[i]) {
                self.last = Some(now);
                return Recovery::Restart(i);
            }
        }
        Recovery::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(health: &mut AdvertHealth, t0: Instant, secs: std::ops::Range<u64>, aborted: [bool; 4]) -> Vec<(u64, Recovery)> {
        secs.map(|s| (s, health.next(t0 + Duration::from_secs(s), aborted, false)))
            .filter(|(_, r)| *r != Recovery::None)
            .collect()
    }

    #[test]
    fn every_frame_is_recovered_including_the_name() {
        // Before #735 only the first two were looked at, so a lost name frame
        // stayed lost and the phone had nothing to list.
        for lost in 0..ADVERTISERS {
            let mut aborted = [false; ADVERTISERS];
            aborted[lost] = true;
            let got = run(&mut AdvertHealth::new(), Instant::now(), 0..10, aborted);
            assert_eq!(got, [(6, Recovery::Restart(lost))]);
        }
    }

    #[test]
    fn two_lost_frames_are_not_started_together() {
        let got = run(&mut AdvertHealth::new(), Instant::now(), 0..10, [false, false, true, true]);
        assert_eq!(got, [(6, Recovery::Restart(2)), (8, Recovery::Restart(3))]);
    }

    #[test]
    fn a_dead_radio_rebuilds_everything_with_backoff() {
        let got = run(&mut AdvertHealth::new(), Instant::now(), 0..40, [true; ADVERTISERS]);
        assert_eq!(got, [(6, Recovery::Rebuild), (16, Recovery::Rebuild), (36, Recovery::Rebuild)]);
    }

    #[test]
    fn a_phone_in_the_middle_of_a_handshake_is_left_alone() {
        let mut health = AdvertHealth::new();
        let t0 = Instant::now();
        for s in 0..120 {
            assert_eq!(health.next(t0 + Duration::from_secs(s), [true; ADVERTISERS], true), Recovery::None);
        }
    }
}
