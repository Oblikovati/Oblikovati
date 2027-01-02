// SPDX-License-Identifier: GPL-2.0-only
//! The place of the window, and the end of the sketch (#4429).

use super::*;
use crate::declarative::operation_dialogs::{OperationDialogs, OperationWindow};
use oblikovati_foundation::DocumentSketchId;

fn in_sketch() -> GuiCommandState {
    GuiCommandState {
        document: Some(12),
        active_sketch: Some(DocumentSketchId(1)),
        ..Default::default()
    }
}

#[test]
fn the_window_opens_at_a_free_place_of_a_panel_that_would_cover_it() {
    assert_eq!(place_beside(None, [1440., 900.]), POSITION);
    let away = [900., 100., 1200., 500.];
    assert_eq!(place_beside(Some(away), [1440., 900.]), POSITION);
    let panel = [308., 157., 618., 577.];
    assert_eq!(place_beside(Some(panel), [1440., 900.]), [308., 585.]);
    // A low window has no space below the panel.
    assert_eq!(
        place_beside(Some(panel), [1440., 720.]),
        [626., POSITION[1]]
    );
    let wide = [400., 157., 900., 700.];
    assert_eq!(place_beside(Some(wide), [1000., 720.]), [62., POSITION[1]]);
}

/// The window closed with the sketch, but the check box of Move stayed on (move-07).
#[test]
fn the_end_of_the_sketch_clears_the_window_and_its_check_box() {
    let dialogs = OperationDialogs::default();
    dialogs.open(OperationWindow::PreciseInput);
    dialogs.sync_before_docking(&in_sketch());
    assert!(dialogs.precise_input.is_open() && dialogs.sketch_move.precise_input_checked());
    dialogs.sync_before_docking(&GuiCommandState::default());
    assert!(!dialogs.precise_input.is_open() && !dialogs.sketch_move.precise_input_checked());
}

/// Absolute puts the triad on the origin, and the next step of the tool ends it (copy-14).
#[test]
fn absolute_moves_the_triad_and_stays_until_the_next_step_of_the_tool() {
    let mut window = PreciseInputUi::default();
    let at_step = |step| {
        let ends = [[440, 300], [400, 260]];
        let center = [400, 300];
        Some(GuiSketchTriad {
            center,
            ends,
            step,
            is_last: false,
            has_base: false,
        })
    };
    let mut actions = Vec::new();
    window.follow_tool_step(at_step(1));
    window.choose_reference(false, &mut actions);
    let reset = GuiShellAction::PreciseTriad(GuiTriadStep::Reset);
    assert_eq!(actions, [reset]);
    window.follow_tool_step(at_step(1));
    assert!(!window.from_triad);
    window.follow_tool_step(None);
    window.follow_tool_step(at_step(2));
    assert!(!window.from_triad, "the tool is a new one");
    window.follow_tool_step(at_step(3));
    assert!(window.from_triad);
}

/// Stretch-22 has a base point, and move-14 and copy-17 do not.
#[test]
fn reset_gives_zero_only_to_a_tool_with_a_base_point() {
    let mut window = PreciseInputUi::default();
    window.set_values(["5", "7"]);
    window.reset_values();
    assert_eq!(window.values, ["", ""]);
    window.has_base = true;
    window.reset_values();
    assert_eq!(window.values, ["0", "0"]);
}

/// The HUD Settings give the start mode, and a choice in the window stays after that (#4430).
#[test]
fn the_pointer_mode_of_the_hud_settings_is_the_start_mode() {
    let mut window = PreciseInputUi::default();
    let mut options = SketchApplicationOptions::default();
    window.follow_hud_settings(Some(&options));
    assert!(window.coordinates == Coordinates::Both);
    options.pointer_input_cartesian = false;
    window.follow_hud_settings(Some(&options));
    assert!(window.coordinates == Coordinates::DistanceAndAngle);
    window.coordinates = Coordinates::Both;
    window.follow_hud_settings(Some(&options));
    assert!(window.coordinates == Coordinates::Both);
}

/// Rotate needs one position, thus its center stays in the fields until the next rotation.
#[test]
fn the_last_position_of_a_tool_stays_in_the_fields() {
    let mut window = PreciseInputUi {
        given: ["0", "5"].map(str::to_owned),
        ..Default::default()
    };
    window.show_last_position(false);
    assert_eq!(window.values, ["", ""]);
    window.show_last_position(true);
    assert_eq!(window.values, ["0", "5"]);
    window.show_last_position(true);
    assert_eq!(window.values, ["0", "5"]);
    window.show_last_position(false);
    assert_eq!(window.values, ["", ""]);
}

/// The triad starts at the place of the tool, thus the first position is relative to it (copy-14).
#[test]
fn a_window_that_opens_again_does_not_keep_absolute() {
    let mut window = PreciseInputUi::default();
    window.choose_reference(false, &mut Vec::new());
    let mut ctx = crate::test_context::create();
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    window.start(ctx.frame());
    ctx.render();
    assert!(window.from_triad);
}

/// Stretch-33: the host gets each typed position one time, and none after the last one.
#[test]
fn a_typed_position_has_a_preview_until_the_fields_change() {
    let mut window = PreciseInputUi::default();
    let mut actions = Vec::new();
    window.set_values(["5", "0"]);
    let typed = window.point();
    window.preview(typed, &mut actions);
    window.preview(typed, &mut actions);
    window.preview(None, &mut actions);
    let shown = GuiPrecisePoint {
        at: [5.0, 0.0],
        from_triad: true,
    };
    let wanted = [Some(shown), None].map(GuiShellAction::PreviewPrecisePoint);
    assert_eq!(actions, wanted);
}
