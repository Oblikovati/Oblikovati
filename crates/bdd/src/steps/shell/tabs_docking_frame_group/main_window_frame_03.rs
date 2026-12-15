// SPDX-License-Identifier: GPL-2.0-only
//! Main window frame and accessibility black-box Cucumber steps (part 3 of 3) (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{then, when};

#[when("the user changes UI Text size between 100% and 150%")]
fn when_ui_scaling_contract_change_ui_text_size(world: &mut BddWorld) {
    step_op(
        world,
        "main_window_frame",
        "when_ui_scaling_contract_change_ui_text_size",
    );
}

#[then(
    "chrome heights, paddings, scrollbars, and control widths scale proportionally without clipping labels or controls"
)]
fn then_ui_scaling_contract_ui_scales_proportionally(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_ui_scaling_contract_ui_scales_proportionally",
    );
}

#[then("the controls are distinguishable by their icons and accessible names")]
fn then_main_window_frame_accessibility_frame_icons_and_native_names(world: &mut BddWorld) {
    step_check(
        world,
        "main_window_frame",
        "then_main_window_frame_accessibility_frame_icons_and_native_names",
    );
}
