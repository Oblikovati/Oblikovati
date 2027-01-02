// SPDX-License-Identifier: GPL-2.0-only
//! Enter, Tab, and Shift+Tab in the value fields of a feature panel (#4305, #4432).

use crate::{
    KEYSYM_SHIFT_L, KEYSYM_TAB,
    a11y::A11yNode,
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::feature_ids,
            preset_ops, preview_view,
            shared::{ensure_live_sketch_rect, tap_part_key},
        },
        shell::live_controls::nodes,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const COMMAND: &str = "Extrude";
const DISTANCE: &str = "Distance";
const ENTER_FINISHES: &str = "Single ENTER to finish command";
const FOCUS_TIME: Duration = Duration::from_secs(5);

/// Open Extrude for the rectangle, and keep the number of features before the draft.
fn open_extrude_draft(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    world.part.last_feature_count = Some(feature_ids(world).len());
    preset_ops::open_draft(world, COMMAND);
}

fn features_added(world: &BddWorld) -> usize {
    let before = world.part.last_feature_count;
    feature_ids(world).len() - before.expect("the number of features before the draft")
}

/// Use the menu of the panel, and read the mark of its row again in the open menu.
fn set_enter_finishes(world: &mut BddWorld, finishes: bool) {
    panel::press(world, "Advanced Settings", "button");
    expect::text_shown(world, &[ENTER_FINISHES]);
    let row = nodes(world)
        .into_iter()
        .find(|node| node.name == ENTER_FINISHES);
    if row.expect("the row of the menu").checked != finishes {
        panel::press(world, ENTER_FINISHES, "list item");
        panel::press(world, "Advanced Settings", "button");
    }
    expect::widget_checked(world, &[ENTER_FINISHES], finishes);
    panel::click_title(world);
    expect::text_absent(world, &[ENTER_FINISHES]);
}

#[given(
    regex = r"^a feature Properties panel has valid geometry and Single ENTER to finish command is (checked|unchecked)$"
)]
fn given_set_enter_preference(world: &mut BddWorld, setting: String) {
    open_extrude_draft(world);
    set_enter_finishes(world, setting == "checked");
    world.part.last_preview = Some(preview_view::shown_on_a_side(world).numbers());
}

#[given("the user has entered a valid value in the active Properties field")]
fn given_type_valid_distance(world: &mut BddWorld) {
    panel::enter(world, DISTANCE, "35 mm");
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the feature is committed and Properties closes")]
fn then_enter_commits(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    assert_eq!(features_added(world), 1, "features after Enter");
    expect::solid_count(world, 1);
    // The rectangle has 20 x 20 mm.
    panel::volume_near(world, 2.0 * 2.0 * 3.5);
}

#[then("the value is applied to the preview and Properties remains open")]
fn then_enter_keeps_the_draft(world: &mut BddWorld) {
    let before = world.part.last_preview.expect("the preview before");
    preview_view::wait_until(world, "the preview of the new value", |now| {
        now.pixels >= preview_view::FACE_PIXELS && now.numbers() != before
    });
    expect::panel_open(world, &[COMMAND], true);
    panel::field_holds(world, DISTANCE, "35 mm");
    assert_eq!(features_added(world), 0, "features after Enter");
}

#[given("a feature Properties panel stays open while values are edited")]
fn given_open_value_fields(world: &mut BddWorld) {
    open_extrude_draft(world);
}

#[given("a value editor has keyboard focus")]
fn given_focus_distance(world: &mut BddWorld) {
    panel::press(world, DISTANCE, "text");
    let has_focus = |field: &A11yNode| field.name == DISTANCE;
    focus_where(world, "the keyboard in Distance", has_focus);
}

#[when("the user presses Tab")]
fn when_tab(world: &mut BddWorld) {
    tap_part_key(world, "Tab");
}

#[then("focus advances to the next available field in reading order")]
fn then_next_field_has_focus(world: &mut BddWorld) {
    let nodes = nodes(world);
    let distance = nodes.iter().find(|node| node.name == DISTANCE);
    let from = reading_place(distance.expect("the field Distance"));
    let is_after = |field: &A11yNode| field.name != DISTANCE && reading_place(field) > from;
    focus_where(world, "the keyboard in a field after Distance", is_after);
}

#[when("the user presses Shift+Tab")]
fn when_shift_tab(world: &mut BddWorld) {
    let pressed = world.key_combo(&[KEYSYM_SHIFT_L], KEYSYM_TAB);
    pressed.expect("press Shift+Tab");
}

#[then("focus returns to the original field")]
fn then_distance_has_focus(world: &mut BddWorld) {
    let has_focus = |field: &A11yNode| field.name == DISTANCE;
    focus_where(world, "the keyboard in Distance again", has_focus);
}

#[then("no feature has been committed")]
fn then_draft_stays_uncommitted(world: &mut BddWorld) {
    expect::panel_open(world, &[COMMAND], true);
    assert_eq!(features_added(world), 0, "features of the open draft");
}

/// The top and then the left of a control.
fn reading_place(node: &A11yNode) -> Option<[i16; 2]> {
    node.bounds.map(|[left, top, ..]| [top, left])
}

/// Wait until the control with the keyboard has the property that `expected` names.
fn focus_where(world: &BddWorld, expected: &str, accept: impl Fn(&A11yNode) -> bool) {
    let mut last = Vec::new();
    let found = wait_for(FOCUS_TIME, || {
        let focused: Vec<_> = nodes(world).into_iter().filter(|it| it.focused).collect();
        last = focused.iter().map(|it| it.name.clone()).collect();
        focused.iter().any(&accept).then_some(())
    });
    assert!(found.is_some(), "expected {expected}, got {last:?}");
}
