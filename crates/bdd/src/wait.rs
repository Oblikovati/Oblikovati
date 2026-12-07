// SPDX-License-Identifier: GPL-2.0-only
//! Bounded condition-based wait helpers replacing arbitrary `sleep()` loops in BDD scenarios.

use std::{
    fmt, thread,
    time::{Duration, Instant},
};

/// Result of a bounded [`pump_until`] wait that satisfied its predicate.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PumpOutcome {
    pub frames: usize,
    pub elapsed: Duration,
}

/// Structured timeout error returned when [`pump_until`] exhausts its frame budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PumpTimeoutError {
    pub label: String,
    pub max_frames: usize,
    pub elapsed: Duration,
}

impl fmt::Display for PumpTimeoutError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "pump_until({:?}): predicate did not become true within {} frames ({:?})",
            self.label, self.max_frames, self.elapsed
        )
    }
}

impl std::error::Error for PumpTimeoutError {}

/// Pump frames until `predicate` returns `Ok(true)` or `max_frames` frames have been pumped.
///
/// `step` is called once per frame iteration (for example `runtime.stepFrame` or yielding to the
/// live window loop) before re-evaluating `predicate`.
pub fn pump_until<S, P>(
    label: impl Into<String>,
    max_frames: usize,
    poll_interval: Duration,
    mut step: S,
    mut predicate: P,
) -> Result<PumpOutcome, String>
where
    S: FnMut(usize) -> Result<(), String>,
    P: FnMut() -> Result<bool, String>,
{
    let label = label.into();
    let started = Instant::now();
    if predicate()? {
        return Ok(PumpOutcome {
            frames: 0,
            elapsed: started.elapsed(),
        });
    }
    for frame in 1..=max_frames {
        step(frame)?;
        if predicate()? {
            return Ok(PumpOutcome {
                frames: frame,
                elapsed: started.elapsed(),
            });
        }
        if !poll_interval.is_zero() {
            thread::sleep(poll_interval);
        }
    }
    Err(PumpTimeoutError {
        label,
        max_frames,
        elapsed: started.elapsed(),
    }
    .to_string())
}
