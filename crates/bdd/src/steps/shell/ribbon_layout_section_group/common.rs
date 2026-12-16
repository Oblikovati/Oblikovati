// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon layout & section-view helpers re-exported from [`crate::steps::shell::shared`].

pub(crate) use crate::steps::shell::shared::{
    assert_a11y_active, assert_a11y_contains, assert_camera_valid, assert_ribbon_populated,
    assert_status_readable, capture_viewport_frame, click_control, double_click_control,
    ensure_live_part, open_fixture_live as open_fixture, right_click_control, tap_live_key,
};
