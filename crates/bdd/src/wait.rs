// SPDX-License-Identifier: GPL-2.0-only
//! Bounded `pump_until(predicate, max_frames)` waiter replacing arbitrary frame-count loops.

use std::time::{Duration, Instant};

/// Successful result of a bounded [`pump_until`] wait.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PumpOutcome {
    pub frames_pumped: usize,
    pub elapsed: Duration,
}

/// Diagnostic failure emitted when [`pump_until`] exhausts its frame budget.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PumpTimeoutError {
    pub label: String,
    pub max_frames: usize,
    pub elapsed: Duration,
}

impl std::fmt::Display for PumpTimeoutError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "pump_until({:?}): predicate did not become true within {} frame(s) ({:?})",
            self.label, self.max_frames, self.elapsed
        )
    }
}

impl std::error::Error for PumpTimeoutError {}

/// Pump at most `max_frames` iterations until `predicate()` returns `Ok(true)`.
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
    let start = Instant::now();
    if predicate()? {
        return Ok(PumpOutcome::zero(start));
    }
    pump_loop(
        &label,
        max_frames,
        poll_interval,
        start,
        &mut step,
        &mut predicate,
    )
}

fn pump_loop(
    label: &str,
    max_frames: usize,
    poll: Duration,
    start: Instant,
    step: &mut dyn FnMut(usize) -> Result<(), String>,
    predicate: &mut dyn FnMut() -> Result<bool, String>,
) -> Result<PumpOutcome, String> {
    for frame in 1..=max_frames {
        step(frame)?;
        if !poll.is_zero() {
            std::thread::sleep(poll);
        }
        if predicate()? {
            return Ok(PumpOutcome::at(frame, start));
        }
    }
    Err(timeout_message(label, max_frames, start))
}

impl PumpOutcome {
    fn zero(start: Instant) -> Self {
        Self {
            frames_pumped: 0,
            elapsed: start.elapsed(),
        }
    }

    fn at(frames_pumped: usize, start: Instant) -> Self {
        Self {
            frames_pumped,
            elapsed: start.elapsed(),
        }
    }
}

fn timeout_message(label: &str, max_frames: usize, start: Instant) -> String {
    PumpTimeoutError {
        label: label.to_owned(),
        max_frames,
        elapsed: start.elapsed(),
    }
    .to_string()
}
