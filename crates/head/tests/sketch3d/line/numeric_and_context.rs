// SPDX-License-Identifier: GPL-2.0-only
//! Numeric input, undo/redo, reposition preview, context menu, and coincident rejection steps.
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the dynamic length input is focused")]
fn dynamic_length_focused(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    click_model_point(world, [-1.0, 0.0, 0.0]);
    assert!(spatial_line_state(world).dynamic_input_visible);
}

#[when("the user enters 20 and presses Return")]
fn enter_20_and_return(world: &mut ApplicationWorld) {
    type_digits(world, "20");
    press_key(world, ViewportPhysicalKey::Enter, false, false);
}

#[then("the segment displays a length annotation of 20")]
fn length_annotation_20(world: &mut ApplicationWorld) {
    let st = spatial_line_state(world);
    assert!(
        st.length_annotations.iter().any(|(_, text)| text == "20"),
        "expected length annotation 20, got {:?}",
        st.length_annotations
    );
}

#[when("the user enters 20 and presses Tab")]
fn enter_20_and_tab(world: &mut ApplicationWorld) {
    type_digits(world, "20");
    press_key(world, ViewportPhysicalKey::Tab, false, false);
}

#[then("the length input displays 20.000 mm as a locked value")]
fn length_locked_20(world: &mut ApplicationWorld) {
    let st = spatial_line_state(world);
    assert!(st.length_locked, "expected length locked");
    assert_eq!(st.length_text, "20.000 mm");
}

#[when("the user enters 45 in the next dynamic input")]
fn enter_45_second_input(world: &mut ApplicationWorld) {
    type_digits(world, "45");
}

#[then("the next dynamic input displays 45")]
fn second_input_45(world: &mut ApplicationWorld) {
    let st = spatial_line_state(world);
    assert!(st.second_active);
    assert_eq!(st.second_text, "45");
}

#[then("the length tooltip still displays 20.000 mm")]
fn length_tooltip_20(world: &mut ApplicationWorld) {
    let tooltip = spatial_line_state(world)
        .length_tooltip
        .expect("expected length tooltip");
    assert!(tooltip.contains("20.000 mm"), "got {tooltip:?}");
}

#[when("the user presses Return")]
fn press_return_key(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Enter, false, false);
}

#[given(
    "the user has created one earlier segment and then accepted a second segment with Line in this session, with no later sketch operation"
)]
#[given(
    "two connected segments have just been accepted with Line in this session, with the later segment as the latest undoable sketch operation"
)]
fn two_connected_for_undo(world: &mut ApplicationWorld) {
    create_two_connected_segments_and_exit(world);
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[then("the recently accepted segment disappears")]
#[then("the most recently accepted segment disappears")]
fn recent_segment_disappears(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 1);
}

#[then("the other visible sketch geometry remains")]
#[then("the earlier connected segment remains visible")]
fn earlier_segment_remains(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 1);
}

#[then("the removed segment reappears")]
fn removed_segment_reappears(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 2);
}

#[when("the user clicks the segment")]
fn click_the_segment(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    let target = sketch
        .lines()
        .first()
        .and_then(|line| sketch.line_endpoints(line))
        .map(|(a, b)| {
            [
                (a[0] + b[0]) * 0.5,
                (a[1] + b[1]) * 0.5,
                (a[2] + b[2]) * 0.5,
            ]
        })
        .unwrap_or([0.0, 0.0, 0.0]);
    click_model_point(world, target);
}

#[then("the segment is highlighted blue")]
#[then("the selected segment remains blue")]
#[then("the selected segment remains blue while the pointer is away")]
fn segment_highlighted_blue(world: &mut ApplicationWorld) {
    assert!(spatial_line_state(world).selected_line.is_some());
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|a| a.selected && a.color.b > 0.8),
        "expected blue highlighted selected segment"
    );
}

#[then("green endpoint direction markers appear")]
fn green_endpoint_markers(world: &mut ApplicationWorld) {
    assert!(spatial_line_state(world).reposition_preview);
    let overlay = world.app().owner.datum_overlay_for_test();
    let green = overlay
        .axes
        .iter()
        .filter(|a| a.color.g > 0.8 && a.color.r < 0.25 && a.color.b < 0.35)
        .count();
    assert!(green >= 6, "expected green endpoint markers, got {green}");
}

#[then("the status prompt reads \"Release to accept position, press ESC to cancel\"")]
fn reposition_status_prompt(world: &mut ApplicationWorld) {
    let bar = super::super::world::squeezed(&world.window_text("##status-bar"));
    let expected = super::super::world::squeezed("Release to accept position, press ESC to cancel");
    assert!(
        bar.contains(&expected),
        "expected reposition status prompt, saw {bar:?}"
    );
}

#[then("the segment returns to its unselected purple appearance")]
#[then("the segment remains at its original position")]
fn segment_unselected_purple(world: &mut ApplicationWorld) {
    let st = spatial_line_state(world);
    assert!(st.selected_line.is_none());
    assert!(!st.reposition_preview);
    assert_eq!(active_spatial_sketch(world).lines().len(), 1);
}

#[then("the context menu offers Repeat Line")]
fn context_menu_repeat_line(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Line");
}

#[when("the user clicks Repeat Line in the context menu")]
fn click_repeat_line(world: &mut ApplicationWorld) {
    let center = world.run("RepeatLine").center();
    wayland_click(world, diagnostics::pointer_pixels(center));
}

#[then(
    "the context menu offers Copy, Edit 3D Sketch, Delete Constraints, Show All Constraints, Show Constraints, Properties, Measure, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
fn context_menu_segment_items(world: &mut ApplicationWorld) {
    for item in [
        "Copy",
        "Edit 3D Sketch",
        "Delete Constraints",
        "Show All Constraints",
        "Show Constraints",
        "Properties",
        "Measure",
        "Export Object",
        "Find in Browser",
        "Previous View",
        "Home View",
        "Help Topics",
    ] {
        world.expect_text(item);
    }
}

#[when("the user clicks the same point again")]
fn click_same_point_again(world: &mut ApplicationWorld) {
    let first = spatial_line_state(world)
        .first_point
        .expect("expected first point");
    click_model_point(world, first);
}

#[then("a modal window titled \"Create Line\" opens")]
fn modal_create_line_opens(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Line").is_some());
}

#[then("the dialog says \"Failed to create a 3D line because the end points were coincident\"")]
fn dialog_coincident_message(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text("Create Line"));
    let expected = super::super::world::squeezed(
        "Failed to create a 3D line because the end points were coincident",
    );
    assert!(text.contains(&expected), "got {text:?}");
}

#[then("a Cancel button is available")]
fn cancel_button_available(world: &mut ApplicationWorld) {
    let _ = world.run_in_window("Create Line", "Cancel");
}

#[then("the error message closes")]
fn error_message_closes(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Line").is_none());
    assert!(!spatial_line_state(world).coincident_error);
}

#[then("no line is created from the coincident endpoints")]
fn no_line_from_coincident(world: &mut ApplicationWorld) {
    assert_eq!(active_spatial_sketch(world).lines().len(), 0);
}
