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

/// Time between two reads of the live state in [`wait_for`].
const LIVE_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// The largest part of one round that counts as waiting time.
const LONGEST_ROUND: Duration = Duration::from_millis(500);

/// A time limit that counts only the time in which this process runs.
///
/// A computer that sleeps, or a heat guard that freezes the test together with the application,
/// must not use up the time that the application has for its answer.
///
/// # Example
/// ```
/// use std::time::Duration;
/// let mut patience = oblikovati_bdd_core::wait::Patience::new(Duration::ZERO);
/// assert!(patience.is_over());
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Patience {
    left: Duration,
    last: Instant,
}

impl Patience {
    /// Start to wait for `limit` at most; example: `Patience::new(Duration::from_secs(2))`.
    pub fn new(limit: Duration) -> Self {
        Self {
            left: limit,
            last: Instant::now(),
        }
    }

    /// Ask one time in each round of the wait; example: `if patience.is_over() { return None; }`.
    pub fn is_over(&mut self) -> bool {
        let now = Instant::now();
        self.spend(now - self.last);
        self.last = now;
        self.left.is_zero()
    }

    pub fn spend(&mut self, round: Duration) {
        self.left = self.left.saturating_sub(round.min(LONGEST_ROUND));
    }
}

/// Repeat `probe` until it gives a value; `None` after `timeout`. It runs one time at minimum.
///
/// # Example
/// ```
/// use std::time::Duration;
/// assert_eq!(oblikovati_bdd_core::wait::wait_for(Duration::ZERO, || Some(4)), Some(4));
/// ```
pub fn wait_for<T>(timeout: Duration, mut probe: impl FnMut() -> Option<T>) -> Option<T> {
    let mut patience = Patience::new(timeout);
    loop {
        if let Some(value) = probe() {
            return Some(value);
        }
        if patience.is_over() {
            return None;
        }
        std::thread::sleep(LIVE_POLL_INTERVAL);
    }
}

/// Poll `read` until `done` accepts the value or `timeout` elapses, returning the last read.
///
/// Always calls `read` at least once so callers can assert on the final observed state.
///
/// # Example
/// ```
/// use std::time::Duration;
/// let v = oblikovati_bdd_core::wait::wait_until_or_last(Duration::ZERO, || 7, |&n| n == 7);
/// assert_eq!(v, 7);
/// ```
pub fn wait_until_or_last<T>(
    timeout: Duration,
    mut read: impl FnMut() -> T,
    mut done: impl FnMut(&T) -> bool,
) -> T {
    let mut patience = Patience::new(timeout);
    loop {
        let value = read();
        if done(&value) || patience.is_over() {
            return value;
        }
        std::thread::sleep(LIVE_POLL_INTERVAL);
    }
}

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
