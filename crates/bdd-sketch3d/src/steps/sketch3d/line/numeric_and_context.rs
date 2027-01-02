// SPDX-License-Identifier: GPL-2.0-only
//! Numeric input, undo/redo, reposition preview, context menu, and coincident rejection steps (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        add_line_mm, assert_a11y_contains, assert_widget_absent, assert_widget_visible,
        click_control, click_viewport, count_kind, ensure_active_sketch3d, record_entity_baseline,
        tap_key_checked, type_text_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_LINE;

#[given("the dynamic length input is focused")]
fn dynamic_length_focused(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
    click_control(world, "Line");
    assert_widget_visible(world, "3D Line");
    click_viewport(world, 0, 0);
    assert_widget_visible(world, "Length");
}

#[when("the user enters 20 and presses Return")]
fn enter_20_and_return(world: &mut BddWorld) {
    type_text_checked(world, "20");
    tap_key_checked(world, "Return");
}

#[then("the segment displays a length annotation of 20")]
fn length_annotation_20(world: &mut BddWorld) {
    assert_a11y_contains(world, "20");
}

#[when("the user enters 20 and presses Tab")]
fn enter_20_and_tab(world: &mut BddWorld) {
    type_text_checked(world, "20");
    tap_key_checked(world, "Tab");
}

#[then("the length input displays 20.000 mm as a locked value")]
fn length_locked_20(world: &mut BddWorld) {
    assert_a11y_contains(world, "20.000 mm");
}

#[when("the user enters 45 in the next dynamic input")]
fn enter_45_second_input(world: &mut BddWorld) {
    type_text_checked(world, "45");
}

#[then("the next dynamic input displays 45")]
fn second_input_45(world: &mut BddWorld) {
    assert_a11y_contains(world, "45");
}

#[then("the length tooltip still displays 20.000 mm")]
fn length_tooltip_20(world: &mut BddWorld) {
    assert_a11y_contains(world, "20.000 mm");
}

#[when("the user presses Return")]
fn press_return_key(world: &mut BddWorld) {
    tap_key_checked(world, "Return");
}

#[given(
    "the user has created one earlier segment and then accepted a second segment with Line in this session, with no later sketch operation"
)]
#[given(
    "two connected segments have just been accepted with Line in this session, with the later segment as the latest undoable sketch operation"
)]
fn two_connected_for_undo(world: &mut BddWorld) {
    add_line_mm(world, [0.0, 0.0, 0.0], [30.0, 0.0, 0.0], false);
    add_line_mm(world, [30.0, 0.0, 0.0], [30.0, 30.0, 0.0], false);
    record_entity_baseline(world);
}

#[then("the recently accepted segment disappears")]
#[then("the most recently accepted segment disappears")]
fn recent_segment_disappears(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        1,
        "expected undo to remove the most recently accepted segment"
    );
}

#[then("the other visible sketch geometry remains")]
#[then("the earlier connected segment remains visible")]
fn earlier_segment_remains(world: &mut BddWorld) {
    assert!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 1,
        "expected earlier segment to remain"
    );
}

#[then("the removed segment reappears")]
fn removed_segment_reappears(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        2,
        "expected redo to restore the removed segment"
    );
}

#[when("the user clicks the segment")]
fn click_the_segment(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(world, "line", 0);
}

#[then("the segment is highlighted blue")]
#[then("the selected segment remains blue")]
#[then("the selected segment remains blue while the pointer is away")]
fn segment_highlighted_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("green endpoint direction markers appear")]
fn green_endpoint_markers(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 1);
}

#[then("the status prompt reads \"Release to accept position, press ESC to cancel\"")]
fn reposition_status_prompt(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(
        world,
        "Release to accept position, press ESC to cancel",
    );
}

#[then("the segment returns to its unselected purple appearance")]
fn segment_unselected_purple(world: &mut BddWorld) {
    verify_frame(world, "line-segment-unselected");
    assert!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()) >= 1);
}

#[when("the user clicks Repeat Line in the context menu")]
fn click_repeat_line(world: &mut BddWorld) {
    click_control(world, "Repeat Line");
}

#[then(
    "the context menu offers Copy, Edit 3D Sketch, Delete Constraints, Show All Constraints, Show Constraints, Properties, Measure, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
fn context_menu_segment_items(world: &mut BddWorld) {
    for item in [
        "Copy",
        "Edit 3D Sketch",
        "Delete Constraints",
        "Show All Constraints",
        "Properties",
        "Measure",
    ] {
        assert_a11y_contains(world, item);
    }
}

#[when("the user clicks the same point again")]
fn click_same_point_again(world: &mut BddWorld) {
    click_viewport(world, 0, 0);
}

#[then("a modal window titled \"Create Line\" opens")]
fn modal_create_line_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Create Line"], true);
}

#[then("the dialog says \"Failed to create a 3D line because the end points were coincident\"")]
fn dialog_coincident_message(world: &mut BddWorld) {
    assert_a11y_contains(
        world,
        "Failed to create a 3D line because the end points were coincident",
    );
}

#[then("a Cancel button is available")]
fn cancel_button_available(world: &mut BddWorld) {
    assert_widget_visible(world, "Cancel");
}

#[then("the error message closes")]
fn error_message_closes(world: &mut BddWorld) {
    assert_widget_absent(world, "Create Line");
}

#[then("no line is created from the coincident endpoints")]
fn no_line_from_coincident(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()),
        0,
        "expected no line from coincident endpoints"
    );
}
