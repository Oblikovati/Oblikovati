// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/break-out/break-out.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::{
    DrawingBreakOutDepthMode, DrawingCropBoundary, DrawingViewSketchEntity,
};

mod helpers;
use helpers::*;

pub(in super::super) fn click_dialog_if_open(world: &mut ApplicationWorld, label: &str) -> bool {
    if window_geometry("Break Out").is_some() {
        click_label_in_window(world, "Break Out", label);
        world.pump(Vec::new());
        world.pump(Vec::new());
        return true;
    }
    super::drawing_slice_view::click_dialog_if_open(world, label)
        || super::drawing_overlay_view::click_dialog_if_open(world, label)
        || super::drawing_break_view::click_dialog_if_open(world, label)
        || super::drawing_section_view::click_dialog_if_open(world, label)
}

#[when("I start Break Out from Place Views with no sketch selected")]
#[when("I start Break Out")]
fn when_start_break_out(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Break Out");
    world.pump(Vec::new());
}

#[when("I select the placed view")]
fn when_select_placed_view(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let px = view_center_px(world, &base.name);
    click_wayland(world, px);
    world.pump(Vec::new());
}

#[then("the software starts a view-owned sketch")]
fn then_view_owned_sketch_starts(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing Sketch").is_some(),
        "expected Drawing Sketch window to open for view-owned sketch"
    );
    world.expect_text("Finish Sketch");
}

#[when("I draw a closed circle and finish the sketch")]
fn when_draw_circle_and_finish_sketch(world: &mut ApplicationWorld) {
    draw_circle_and_finish_sketch(world);
}

#[then("the Break Out form opens with the circle selected as the boundary profile")]
fn then_break_out_form_opens_with_circle(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break Out").is_some(),
        "expected Break Out form to open after finishing boundary sketch"
    );
    world.expect_text("1 Profile");
    assert!(
        has_blue_highlight_on_circle(world),
        "expected circular boundary profile highlighted on the sheet"
    );
}

#[given(
    "the user starts Break Out, selects the base view, draws a closed circle within the view and finishes its view-owned sketch"
)]
fn given_break_out_workflow_circle_finished(world: &mut ApplicationWorld) {
    when_start_break_out(world);
    when_select_placed_view(world);
    draw_circle_and_finish_sketch(world);
}

#[given("I have finished a closed boundary sketch from the Break Out workflow")]
fn given_finished_boundary_sketch_from_break_out(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert!(
        base.sketches.iter().any(|s| s.has_closed_profile()),
        "expected a finished closed boundary sketch on the base view"
    );
}

#[given("the Break Out form is open")]
#[given("the Break Out form is open with a closed boundary profile selected")]
#[given("the Break Out form is open for a view of a single part")]
fn given_break_out_form_is_open(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break Out").is_some(),
        "expected Break Out form to be open"
    );
    world.expect_text("1 Profile");
}

#[then("the boundary sketch remains available under the view in the drawing browser")]
fn then_boundary_sketch_remains_in_browser(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let sketch = base
        .sketches
        .last()
        .expect("expected boundary sketch retained on base view");
    let _ = browser_entry_pixels(world, &sketch.name);
}

#[given(
    "the user creates a view-owned sketch on the base view, draws one closed circle within the view and finishes the sketch"
)]
fn given_create_base_view_circular_sketch(world: &mut ApplicationWorld) {
    create_base_view_circular_sketch(world);
}

#[given("the view has a closed circular view-owned sketch")]
fn given_view_has_closed_circular_sketch(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert!(
        base.sketches.iter().any(|s| {
            s.entities
                .iter()
                .any(|e| matches!(e, DrawingViewSketchEntity::Circle { .. }))
                && matches!(
                    s.closed_crop_boundary(),
                    Some(DrawingCropBoundary::Circular { .. })
                )
        }),
        "expected base view to have a closed circular view-owned sketch"
    );
}

#[then("the form opens with the circular profile highlighted")]
fn then_form_opens_with_circular_profile_highlighted(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break Out").is_some(),
        "expected Break Out form to be open"
    );
    assert!(
        has_blue_highlight_on_circle(world),
        "expected circular profile highlighted in Break Out"
    );
}

#[then("the depth mode is From Point")]
fn then_depth_mode_is_from_point(world: &mut ApplicationWorld) {
    let text: String = world
        .window_text("Break Out")
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect();
    assert!(
        text.contains("FromPoint"),
        "expected depth mode From Point in Break Out window; got {text:?}"
    );
}

#[then(expr = "the depth value is {string}")]
fn then_depth_value_is(world: &mut ApplicationWorld, expected: String) {
    let text = world.window_text("Break Out");
    assert!(
        text.contains(&expected),
        "expected depth value {expected:?} in Break Out window; got {text:?}"
    );
}

#[then("OK is disabled until a depth point is selected")]
#[then("OK is disabled until a point is selected")]
fn then_ok_disabled_until_depth_point(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK to be disabled until a depth point is selected"
    );
}

#[then("Cancel is enabled")]
fn then_cancel_is_enabled(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Cancel"),
        "expected Cancel to be enabled"
    );
}

#[then("the depth mode choices include From Point, To Sketch, To Hole and Through Part")]
fn then_depth_mode_choices_include_all(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Break Out", "From Point");
    world.pump(Vec::new());
    for choice in ["From Point", "To Sketch", "To Hole", "Through Part"] {
        world.expect_text(choice);
    }
    world.escape();
    world.pump(Vec::new());
}

#[given("the user selects that sketch in the browser and starts Break Out")]
fn given_select_sketch_and_start_break_out(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let sketch = base
        .sketches
        .last()
        .expect("expected view-owned sketch on base view");
    click_browser_entry(world, &sketch.name);
    when_start_break_out(world);
}

#[when("I choose Through Part as the depth mode")]
fn when_choose_through_part(world: &mut ApplicationWorld) {
    select_depth_mode(world, "From Point", "Through Part");
}

#[then("the depth value field is disabled")]
fn then_depth_value_field_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("Depth"),
        "expected Depth value field to be disabled"
    );
}

#[then("the depth value field is enabled")]
fn then_depth_value_field_enabled(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Depth"),
        "expected Depth value field to be enabled"
    );
}

#[then("the software prompts me to select a part to break through")]
fn then_prompts_select_part_to_break_through(world: &mut ApplicationWorld) {
    world.expect_text("Select a part to break through");
}

#[when("I click empty space")]
fn when_click_empty_space(world: &mut ApplicationWorld) {
    let empty_px = sheet_mm_to_pixels(world, [395.0, 270.0]);
    click_wayland(world, empty_px);
    world.pump(Vec::new());
}

#[when("I select an edge of the projected part")]
fn when_select_edge_of_projected_part(world: &mut ApplicationWorld) {
    select_projected_part_edge(world);
}

#[then("the part view is highlighted")]
fn then_part_view_highlighted(world: &mut ApplicationWorld) {
    assert!(
        has_blue_highlight_on_base_view(world),
        "expected projected part view to be highlighted in blue"
    );
}

#[then("a Break Out entry appears under that view in the drawing browser")]
#[then("the Break Out entry remains under the view")]
fn then_break_out_entry_in_browser(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let bo = base
        .break_outs
        .last()
        .expect("expected Break Out entry on base view");
    let _ = browser_entry_pixels(world, &bo.name);
}

#[given(
    "the user selects that sketch, starts Break Out, chooses Through Part, selects an edge of the projected part and confirms"
)]
fn given_create_through_part_break_out(world: &mut ApplicationWorld) {
    given_select_sketch_and_start_break_out(world);
    when_choose_through_part(world);
    select_projected_part_edge(world);
    click_label_in_window(world, "Break Out", "OK");
    world.pump(Vec::new());
}

#[given("the view has a Break Out created with Through Part depth")]
fn given_view_has_through_part_break_out(world: &mut ApplicationWorld) {
    let base = base_view(world);
    assert!(
        base.break_outs
            .iter()
            .any(|b| b.depth_mode == DrawingBreakOutDepthMode::ThroughPart),
        "expected base view to have a Through Part Break Out"
    );
}

#[when("I open the context menu on its Break Out browser entry")]
fn when_open_break_out_context_menu(world: &mut ApplicationWorld) {
    let base = base_view(world);
    let bo = base
        .break_outs
        .last()
        .expect("expected Break Out entry on base view");
    right_click_browser_entry(world, &bo.name);
}

#[then("the menu offers Edit Break Out and Repeat Break Out")]
fn then_menu_offers_edit_and_repeat_break_out(world: &mut ApplicationWorld) {
    world.expect_text("Edit Break Out");
    world.expect_text("Repeat Break Out");
}

#[when("I choose Edit Break Out")]
fn when_choose_edit_break_out(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Edit Break Out");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Break Out form opens with Through Part selected")]
fn then_break_out_form_opens_with_through_part(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Break Out").is_some(),
        "expected Break Out form open for edit"
    );
    let text: String = world
        .window_text("Break Out")
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect();
    assert!(
        text.contains("ThroughPart"),
        "expected Through Part selected in Break Out form; got {text:?}"
    );
}

#[when("I change the depth mode to From Point")]
fn when_change_depth_mode_to_from_point(world: &mut ApplicationWorld) {
    select_depth_mode(world, "Through Part", "From Point");
}

#[then("Section All Parts is disabled")]
fn then_section_all_parts_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("Section All Parts"),
        "expected Section All Parts checkbox to be disabled for single-part view"
    );
}

#[then("Components within the section cut is unchecked")]
fn then_components_within_section_cut_unchecked(world: &mut ApplicationWorld) {
    world.expect_text("Components within the section cut");
    assert!(
        !world.checked("Components within the section cut"),
        "expected Components within the section cut to be unchecked"
    );
}
