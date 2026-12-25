// SPDX-License-Identifier: GPL-2.0-only
//! When to hand the group credentials to the phone again.

use std::time::{Duration, Instant};

const INTERVAL: Duration = Duration::from_secs(8);
const MAX_RESENDS: u8 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Wait,
    /// The phone has not joined. It may only have remembered our id (MTA-rs 4.3).
    Resend(u8),
    /// It joined, or it had every chance to. Bluetooth is no longer needed.
    Release,
}

/// Runs from the first credential write until the phone joins the group.
/// A phone that knows this PC joins within two seconds, before any resend.
pub struct OfferResend {
    last: Instant,
    sent: u8,
    released: bool,
}

impl OfferResend {
    pub fn new(first_write: Instant) -> Self {
        Self { last: first_write, sent: 0, released: false }
    }

    pub fn next(&mut self, now: Instant, joined: bool) -> Step {
        if self.released {
            return Step::Wait;
        }
        let due = now.saturating_duration_since(self.last) >= INTERVAL;
        if joined || (due && self.sent >= MAX_RESENDS) {
            self.released = true;
            return Step::Release;
        }
        if !due {
            return Step::Wait;
        }
        self.last = now;
        self.sent += 1;
        Step::Resend(self.sent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn steps(joined_at: u64) -> Vec<(u64, Step)> {
        let t0 = Instant::now();
        let mut resend = OfferResend::new(t0);
        (0..120)
            .map(|s| (s, resend.next(t0 + Duration::from_secs(s), s >= joined_at)))
            .filter(|(_, step)| *step != Step::Wait)
            .collect()
    }

    #[test]
    fn a_phone_that_joins_gets_the_credentials_once() {
        assert_eq!(steps(2), [(2, Step::Release)]);
    }

    #[test]
    fn a_first_contact_gets_them_again_until_it_joins() {
        assert_eq!(steps(10), [(8, Step::Resend(1)), (10, Step::Release)]);
    }

    #[test]
    fn resends_are_bounded() {
        let got = steps(u64::MAX);
        assert_eq!(got.len(), usize::from(MAX_RESENDS) + 1);
        assert_eq!(got.last(), Some(&(56, Step::Release)));
    }
}
