// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The only clock reading: the watchdog of the trusted documentation operation, and
//! the times of the parts of a check.

#![allow(
    clippy::disallowed_types,
    clippy::disallowed_methods,
    reason = "only this private module reads a clock, for the documentation watchdog and for the times that `check --timings` prints; no test asserts clock behavior"
)]

use std::time::{Duration, Instant};

pub(crate) struct Watchdog {
    started: Instant,
    limit: Duration,
}
impl Watchdog {
    pub(crate) fn start(build: bool) -> Self {
        Self {
            started: Instant::now(),
            limit: Duration::from_secs(if build { 1800 } else { 300 }),
        }
    }
    pub(crate) fn expired(&self) -> bool {
        self.started.elapsed() >= self.limit
    }
    pub(crate) fn pause() {
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The time between the parts of one check.
pub(crate) struct Stopwatch {
    last: Instant,
}
impl Stopwatch {
    pub(crate) fn start() -> Self {
        Self {
            last: Instant::now(),
        }
    }
    /// The seconds since the last call, or since the start.
    pub(crate) fn lap(&mut self) -> f64 {
        let now = Instant::now();
        let seconds = now.duration_since(self.last).as_secs_f64();
        self.last = now;
        seconds
    }
}
