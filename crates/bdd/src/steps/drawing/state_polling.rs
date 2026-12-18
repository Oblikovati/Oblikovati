// SPDX-License-Identifier: GPL-2.0-only
//! Bounded polling of live wire state for drawing BDD assertions (#4301).
//!
//! Hosted macOS arm64 and Linux `hash:1/4` runners commit GUI actions a few frames after the
//! input that triggered them, so a one-shot `drawingDimensions.list` / annotation read can
//! observe the pre-commit document. Steps poll until the expected state appears and then
//! assert on the final read, keeping the assertion itself strict.

use crate::world::BddWorld;
use std::time::{Duration, Instant};

/// Upper bound for a committed GUI action to become visible through the wire API.
pub(crate) const STATE_SETTLE_TIMEOUT: Duration = Duration::from_secs(6);
const STATE_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// Re-read `read` until `done` accepts the value or `timeout` elapses; return the last read.
pub(crate) fn poll_state_until<T>(
    world: &BddWorld,
    timeout: Duration,
    read: impl Fn(&BddWorld) -> T,
    done: impl Fn(&T) -> bool,
) -> T {
    let deadline = Instant::now() + timeout;
    loop {
        let value = read(world);
        if done(&value) || Instant::now() >= deadline {
            return value;
        }
        std::thread::sleep(STATE_POLL_INTERVAL);
    }
}

/// Re-read `read` with [`STATE_SETTLE_TIMEOUT`] until `done` accepts it; return the last read.
pub(crate) fn poll_state<T>(
    world: &BddWorld,
    read: impl Fn(&BddWorld) -> T,
    done: impl Fn(&T) -> bool,
) -> T {
    poll_state_until(world, STATE_SETTLE_TIMEOUT, read, done)
}
