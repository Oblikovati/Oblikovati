// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step module and shared-step delegation hooks for `assembly/assembly-in-place-component`.
mod setup;
mod steps_given;
mod steps_then;
mod steps_then_props_bom;
mod steps_when;

use super::*;
use setup::{CREATE_DIALOG, OPEN_TEMPLATE_WINDOW, click_in_window, is_in_place_feature, settle};

pub(super) fn handle_ok(world: &mut ApplicationWorld) -> bool {
    if !is_in_place_feature(world) {
        return false;
    }
    if diagnostics::window_geometry(OPEN_TEMPLATE_WINDOW).is_some() {
        click_in_window(world, OPEN_TEMPLATE_WINDOW, "OK");
        return true;
    }
    if diagnostics::window_geometry(CREATE_DIALOG).is_some() {
        click_in_window(world, CREATE_DIALOG, "OK");
        return true;
    }
    false
}

pub(super) fn handle_cancel(world: &mut ApplicationWorld) -> bool {
    if !is_in_place_feature(world) {
        return false;
    }
    if diagnostics::window_geometry(OPEN_TEMPLATE_WINDOW).is_some() {
        click_in_window(world, OPEN_TEMPLATE_WINDOW, "Cancel");
        return true;
    }
    if diagnostics::window_geometry(CREATE_DIALOG).is_some() {
        click_in_window(world, CREATE_DIALOG, "Cancel");
        return true;
    }
    false
}

pub(super) fn handle_template_window_closes(world: &mut ApplicationWorld) -> bool {
    if !is_in_place_feature(world) {
        return false;
    }
    settle(world);
    assert!(
        diagnostics::window_geometry(OPEN_TEMPLATE_WINDOW).is_none(),
        "expected Open Template window to close"
    );
    true
}

pub(super) fn handle_confirm_dialog(world: &mut ApplicationWorld) -> bool {
    if !is_in_place_feature(world) {
        return false;
    }
    if diagnostics::window_geometry(CREATE_DIALOG).is_some() {
        click_in_window(world, CREATE_DIALOG, "OK");
        return true;
    }
    false
}

pub(super) fn handle_joint_catchall(world: &mut ApplicationWorld, step_text: &str) -> bool {
    if !is_in_place_feature(world) {
        return false;
    }
    if step_text.contains("virtual component icon") {
        let state = world.state();
        let occs = &state.browser.as_ref().expect("browser").occurrences;
        assert!(occs.iter().any(|o| o.virtual_));
        assert!(setup::window_shows(world, "Model", "[V]"));
        return true;
    }
    if step_text.contains("Default BOM Structure remain available") {
        assert!(setup::window_shows(
            world,
            CREATE_DIALOG,
            "New Component Name"
        ));
        assert!(setup::window_shows(
            world,
            CREATE_DIALOG,
            "Default BOM Structure"
        ));
        return true;
    }
    false
}

pub(super) fn handle_default_available(world: &mut ApplicationWorld) -> bool {
    if !is_in_place_feature(world) {
        return false;
    }
    world.expect_text("Default");
    true
}
