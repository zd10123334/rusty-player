// Copyright 2015 The Servo Project Developers.
// Enhanced for Rusty Player (2026).
// Licensed under the Apache License, Version 2.0 or the MIT license.

use std::ops::{Add, Sub};
use std::time::Duration;

/// A timestamp relative to the beginning of playback. `ticks / ticks_per_second` represents the
/// number of seconds. Use `.duration()` to convert to a standard Rust `Duration`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timestamp {
    pub ticks: i64,
    pub ticks_per_second: f64,
}

impl Timestamp {
    pub fn new(ticks: i64, ticks_per_second: f64) -> Self {
        Self {
            ticks,
            ticks_per_second,
        }
    }

    pub fn from_seconds(seconds: f64) -> Self {
        Self {
            ticks: (seconds * 1_000_000.0) as i64,
            ticks_per_second: 1_000_000.0,
        }
    }

    pub fn seconds(&self) -> f64 {
        if self.ticks_per_second <= 0.0 {
            0.0
        } else {
            self.ticks as f64 / self.ticks_per_second
        }
    }

    pub fn duration(&self) -> Duration {
        let secs = self.seconds().max(0.0);
        Duration::from_secs_f64(secs)
    }
}

impl Add<i64> for Timestamp {
    type Output = Timestamp;

    fn add(self, other: i64) -> Timestamp {
        Timestamp {
            ticks: self.ticks + other,
            ticks_per_second: self.ticks_per_second,
        }
    }
}

impl Sub<i64> for Timestamp {
    type Output = Timestamp;

    fn sub(self, other: i64) -> Timestamp {
        Timestamp {
            ticks: self.ticks - other,
            ticks_per_second: self.ticks_per_second,
        }
    }
}
