// SPDX-License-Identifier: GPL-2.0-only
//! When each protocol may start its BLE adverts again.
//!
//! They share one radio, so the rules live together and are tested together, on
//! a simulated adapter. No WinRT here.

use crate::restart_gate::RestartGate;
use std::time::{Duration, Instant};

/// MTA v1: GATT `0x9955`, marker `0x3331`, brand frame, name frame.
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

/// Recovery of the MTA v1 advertisers.
pub struct AdvertHealth {
    each: [RestartGate; ADVERTISERS],
    all: RestartGate,
    last: Option<Instant>,
}

impl Default for AdvertHealth {
    fn default() -> Self {
        Self::new()
    }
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

/// The Quick Share `0xFEF3` GATT advert.
pub struct QuickShareAdvert(RestartGate);

impl Default for QuickShareAdvert {
    fn default() -> Self {
        Self::new()
    }
}

impl QuickShareAdvert {
    pub fn new() -> Self {
        Self(RestartGate::new(Duration::ZERO, FIRST_PAUSE, MAX_PAUSE))
    }

    /// Whether to start it now. `shared_air`: MTA advertises next to it. Without
    /// MTA an aborted advert is started again at every call, as it always was.
    /// `down`: never started, or stopped, which is not a contest with anyone.
    pub fn start_now(&mut self, now: Instant, shared_air: bool, down: bool, aborted: bool) -> bool {
        let paced = self.0.observe(now, aborted);
        down || (aborted && (paced || !shared_air))
    }
}

/// Pacing of the MTA v2 (OPPO Share) advertisers.
pub fn mta_v2_gate() -> RestartGate {
    RestartGate::new(Duration::from_secs(4), Duration::from_secs(8), MAX_PAUSE)
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUICK_SHARE: usize = ADVERTISERS;
    const V2: [usize; 2] = [ADVERTISERS + 1, ADVERTISERS + 2];
    const TICKS_PER_SEC: u64 = 2;

    /// An adapter with a limited number of advertising sets, as the #735 log
    /// shows Windows using it: the sets that are up keep their place, a newcomer
    /// finds none free and is aborted, and every start makes all the others
    /// report `Aborted` for a moment.
    struct Adapter {
        slots: usize,
        powered: bool,
        up: Vec<usize>,
        starts: Vec<u64>,
        disturbed: bool,
    }

    impl Adapter {
        fn start(&mut self, tick: u64, advert: usize) {
            self.starts.push(tick);
            self.disturbed = true;
            if self.powered && !self.up.contains(&advert) && self.up.len() < self.slots {
                self.up.push(advert);
            }
        }

        fn aborted(&self, advert: usize) -> bool {
            self.disturbed || !self.up.contains(&advert)
        }
    }

    /// The three protocols, each checking at its own real cadence.
    struct Pc {
        adapter: Adapter,
        tick: u64,
        t0: Instant,
        v1: AdvertHealth,
        quick_share: QuickShareAdvert,
        v2: RestartGate,
        shared_air: bool,
    }

    impl Pc {
        /// `order`: the adverts in the order the protocols are switched on.
        fn new(slots: usize, shared_air: bool, order: &[usize]) -> Self {
            let mut pc = Self {
                adapter: Adapter { slots, powered: true, up: vec![], starts: vec![], disturbed: false },
                tick: 0,
                t0: Instant::now(),
                v1: AdvertHealth::new(),
                quick_share: QuickShareAdvert::new(),
                v2: mta_v2_gate(),
                shared_air,
            };
            for advert in order {
                pc.adapter.start(0, *advert);
            }
            pc.adapter.starts.clear();
            pc
        }

        fn run(&mut self, secs: u64) {
            for _ in 0..secs * TICKS_PER_SEC {
                self.tick += 1;
                let tick = self.tick;
                let now = self.t0 + Duration::from_millis(tick * 1000 / TICKS_PER_SEC);
                self.adapter.disturbed = false;
                if tick % (5 * TICKS_PER_SEC) == 0
                    && self.quick_share.start_now(now, self.shared_air, false, self.adapter.aborted(QUICK_SHARE))
                {
                    self.adapter.start(tick, QUICK_SHARE);
                }
                if tick % (4 * TICKS_PER_SEC) == 0
                    && self.v2.observe(now, V2.iter().any(|a| self.adapter.aborted(*a)))
                {
                    V2.iter().for_each(|a| self.adapter.start(tick, *a));
                }
                let aborted = std::array::from_fn(|a| self.adapter.aborted(a));
                match self.v1.next(now, aborted, false) {
                    Recovery::None => {}
                    Recovery::Restart(a) => self.adapter.start(tick, a),
                    Recovery::Rebuild => (0..ADVERTISERS).for_each(|a| self.adapter.start(tick, a)),
                }
            }
        }

        /// Interruptions of everyone's adverts in the last ten minutes.
        fn recent_starts(&self) -> usize {
            let since = self.tick.saturating_sub(600 * TICKS_PER_SEC);
            self.adapter.starts.iter().filter(|t| **t > since).count()
        }
    }

    fn v1_first() -> Vec<usize> {
        (0..=V2[1]).collect()
    }

    fn v1_last() -> Vec<usize> {
        (0..=V2[1]).rev().collect()
    }

    #[test]
    fn with_room_for_all_nobody_is_ever_restarted() {
        for order in [v1_first(), v1_last()] {
            let mut pc = Pc::new(order.len(), true, &order);
            pc.run(3600);
            assert_eq!((pc.adapter.up.len(), pc.recent_starts()), (order.len(), 0));
        }
    }

    #[test]
    fn on_a_crowded_adapter_nobody_loses_the_place_it_has() {
        for order in [v1_first(), v1_last()] {
            for slots in 1..order.len() {
                let mut pc = Pc::new(slots, true, &order);
                let before = pc.adapter.up.clone();
                pc.run(3600);
                assert_eq!(pc.adapter.up, before);
                // Seven adverts, each retried once a minute at most.
                assert!(pc.recent_starts() <= 70, "{slots}: {}", pc.recent_starts());
            }
        }
    }

    #[test]
    fn quick_share_no_longer_interrupts_mta_every_five_seconds() {
        // v1 holds all four places, as in the #735 log.
        let order: Vec<usize> = (0..=QUICK_SHARE).collect();
        let interruptions = |shared_air| {
            let mut pc = Pc::new(ADVERTISERS, shared_air, &order);
            // OPPO Share is off here.
            pc.v2 = RestartGate::new(Duration::MAX, Duration::ZERO, Duration::ZERO);
            pc.run(3600);
            pc.recent_starts()
        };
        assert_eq!(interruptions(false), 120);
        assert_eq!(interruptions(true), 10);
    }

    #[test]
    fn all_protocols_come_back_after_bluetooth_was_off() {
        for off in [3, 30, 600] {
            let order = v1_first();
            let mut pc = Pc::new(order.len(), true, &order);
            pc.run(60);
            pc.adapter.powered = false;
            pc.adapter.up.clear();
            pc.run(off);
            pc.adapter.powered = true;
            pc.run(90);
            assert_eq!(pc.adapter.up.len(), order.len(), "off for {off} s");
        }
    }

    #[test]
    fn quick_share_backs_off_only_next_to_mta() {
        let starts = |shared| {
            let mut advert = QuickShareAdvert::new();
            let t0 = Instant::now();
            (0..24)
                .map(|tick| tick * 5)
                .filter(|s| advert.start_now(t0 + Duration::from_secs(*s), shared, false, true))
                .collect::<Vec<u64>>()
        };
        // MTA off: every 5 s tick, as before.
        assert_eq!(starts(false), (0..24).map(|t| t * 5).collect::<Vec<u64>>());
        assert_eq!(starts(true), [0, 10, 30, 70]);

        // A first start is never delayed, and a running advert is left alone.
        let (mut advert, now) = (QuickShareAdvert::new(), Instant::now());
        for shared in [false, true] {
            assert!(advert.start_now(now, shared, true, false));
            assert!(!advert.start_now(now, shared, false, false));
        }
    }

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
