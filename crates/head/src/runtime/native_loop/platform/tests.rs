// SPDX-License-Identifier: GPL-2.0-only
//! The validation switch and the area of the window for the accessibility tree (#4429, #4430).

use super::asks_for_validation;
use std::ffi::OsStr;

#[test]
fn only_the_value_1_starts_the_validation_layer() {
    assert!(asks_for_validation(Some(OsStr::new("1"))));
    for switch in [None, Some(OsStr::new("0")), Some(OsStr::new(""))] {
        assert!(!asks_for_validation(switch), "{switch:?}");
    }
}

#[cfg(target_os = "linux")]
#[test]
fn a_window_away_from_the_corner_keeps_its_size() {
    let bounds = super::screen_rect([100, 50, 900, 650]);
    assert_eq!([bounds.width(), bounds.height()], [800., 600.]);
}
