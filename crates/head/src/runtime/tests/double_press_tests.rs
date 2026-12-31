// SPDX-License-Identifier: GPL-2.0-only
//! Two near and fast presses are a double-click (#4430).

use super::{DOUBLE_CLICK_TIME, LastPress};
use oblikovati_foundation::Instant;
use std::time::Duration;

#[test]
fn a_double_click_is_two_near_presses_in_a_short_time() {
    let start = Instant::now();
    let soon = start + Duration::from_millis(100);
    let mut last = LastPress::default();
    assert!(!last.is_doubled_by(start, [10, 10]));
    assert!(last.is_doubled_by(soon, [12, 9]));
    assert!(!last.is_doubled_by(soon, [12, 9]), "a third press");
    assert!(!last.is_doubled_by(soon, [30, 9]), "a different place");
    let late = soon + DOUBLE_CLICK_TIME * 2;
    assert!(!last.is_doubled_by(late, [30, 9]), "too late");
}

#[test]
fn the_time_of_the_window_replaces_the_time_of_a_slow_frame() {
    let start = Instant::now();
    let late = start + DOUBLE_CLICK_TIME * 4;
    let mut last = LastPress::default();
    assert!(!last.is_doubled_by(start, [10, 10]));
    last.note_clock(true);
    assert!(last.is_doubled_by(late, [10, 10]), "a fast press");
    last.note_clock(true);
    assert!(!last.is_doubled_by(late, [10, 10]), "no press before it");
    last.note_clock(true);
    assert!(!last.is_doubled_by(late, [30, 10]), "a different place");
}
