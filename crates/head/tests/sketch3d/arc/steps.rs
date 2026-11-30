// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Arc (`sketch3d/arc`).
#[path = "helpers.rs"]
mod helpers;
#[path = "selection.rs"]
mod selection;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::{GuiSpatialArcMode, GuiSpatialSketchAction};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates and enters 3D Sketch1")]
fn create_and_enter_3d_sketch1(world: &mut ApplicationWorld) {
    click_start_3d_sketch(world);
    assert_eq!(active_spatial_sketch(world).name(), Some("3D Sketch1"));
}

#[given("the user creates an ordinary line from (-40, -20, 0) to (-10, -20, 0) mm")]
fn create_background_ordinary_line(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, [-4.0, -2.0, 0.0]);
    click_model_point(world, [-1.0, -2.0, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape);
    assert_eq!(active_spatial_sketch(world).lines().len(), 1);
    world.observed_counts = vec![
        active_spatial_sketch(world).lines().len(),
        active_spatial_sketch(world).arcs().len(),
    ];
}

#[given("a 3D sketch is active and no command is active")]
#[given("a 3D sketch is active with no command active")]
#[given("a populated 3D sketch is active and no command is active")]
fn active_3d_sketch_idle(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    let st = spatial_state(world);
    assert!(!st.active && st.arc_mode.is_none());
    world.observed_counts = vec![
        active_spatial_sketch(world).lines().len(),
        active_spatial_sketch(world).arcs().len(),
    ];
}

#[given("Dynamic Dimension is enabled")]
fn dynamic_dimension_enabled(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleDynamicInput(true));
    assert!(spatial_state(world).dynamic_input_enabled);
}

#[given("Dynamic Dimension is disabled")]
fn dynamic_dimension_disabled(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::ToggleDynamicInput(false));
    assert!(!spatial_state(world).dynamic_input_enabled);
}

#[when("the user clicks the Arc flyout arrow in the 3D Sketch ribbon's Draw panel")]
fn click_arc_flyout(world: &mut ApplicationWorld) {
    click_arc_flyout_arrow(world);
}

#[then("the flyout offers \"Arc Three Point\" and \"Arc Center Point\"")]
fn flyout_offers_arc_choices(world: &mut ApplicationWorld) {
    world.expect_text("Arc Three Point");
    world.expect_text("Arc Center Point");
}

#[when("the user clicks \"Arc Center Point\" in the flyout")]
fn click_arc_center_point_in_flyout(world: &mut ApplicationWorld) {
    click_arc_flyout_choice(world, "Arc Center Point");
    assert_eq!(
        spatial_state(world).arc_mode,
        Some(GuiSpatialArcMode::CenterPoint)
    );
}

#[when("the user clicks \"Arc Three Point\" in the flyout")]
fn click_arc_three_point_in_flyout(world: &mut ApplicationWorld) {
    click_arc_flyout_choice(world, "Arc Three Point");
    assert_eq!(
        spatial_state(world).arc_mode,
        Some(GuiSpatialArcMode::ThreePoint)
    );
}

#[then("the status prompt reads \"Select center\"")]
#[then("the status prompt still reads \"Select center\"")]
fn prompt_select_center(world: &mut ApplicationWorld) {
    expect_status_prompt(world, "Select center");
}

#[then("the status prompt reads \"Select start of arc\"")]
fn prompt_select_start_of_arc(world: &mut ApplicationWorld) {
    expect_status_prompt(world, "Select start of arc");
}

#[then("the status prompt reads \"Select end of arc\"")]
fn prompt_select_end_of_arc(world: &mut ApplicationWorld) {
    expect_status_prompt(world, "Select end of arc");
}

#[then("the status prompt reads \"Select point on arc\"")]
fn prompt_select_point_on_arc(world: &mut ApplicationWorld) {
    expect_status_prompt(world, "Select point on arc");
}

#[then("the status prompt reads \"Select start point\"")]
fn prompt_select_start_point(world: &mut ApplicationWorld) {
    expect_status_prompt(world, "Select start point");
}

#[then("the status prompt reads \"Select end point\"")]
fn prompt_select_end_point(world: &mut ApplicationWorld) {
    expect_status_prompt(world, "Select end point");
}

#[when("the user presses Escape before choosing a center")]
#[when("the user presses Escape once")]
fn press_escape_arc(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape);
}

#[then("the coordinate triad disappears")]
fn coordinate_triad_disappears(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(!st.active && st.arc_mode.is_none());
}

#[then("no arc is created")]
#[then("no arc has been accepted from this placement")]
#[then("no arc from the pending placement remains")]
fn no_arc_created(world: &mut ApplicationWorld) {
    let before = world.observed_counts.get(1).copied().unwrap_or(0);
    assert_eq!(active_spatial_sketch(world).arcs().len(), before);
}

#[when("the user clicks an end point")]
fn click_three_point_end(world: &mut ApplicationWorld) {
    click_model_point(world, [3.0, 0.0, 0.0]);
    assert_eq!(spatial_state(world).arc_stage, 2);
}

#[when("the user clicks a point on the arc")]
fn click_point_on_arc(world: &mut ApplicationWorld) {
    click_model_point(world, [2.0, 1.0, 0.0]);
}

#[then("the accepted arc remains visible in the sketch")]
#[then("the accepted center-point arc remains visible in the sketch")]
fn accepted_arc_visible(world: &mut ApplicationWorld) {
    let before = world.observed_counts.get(1).copied().unwrap_or(0);
    assert!(
        active_spatial_sketch(world).arcs().len() > before,
        "expected newly accepted 3D arc"
    );
}

#[when("the user clicks a center point in the viewport")]
fn click_center_point(world: &mut ApplicationWorld) {
    click_model_point(world, [2.0, 0.0, 0.0]);
    let hover = project_model_pixel(world, [3.0, 0.0, 0.0]);
    world.hover(hover);
    world.pump(Vec::new());
}

#[when("the user clicks an arc start point")]
fn click_arc_start_point(world: &mut ApplicationWorld) {
    click_model_point(world, [3.0, 0.0, 0.0]);
    let hover = project_model_pixel(world, [2.0, 1.0, 0.0]);
    world.hover(hover);
    world.pump(Vec::new());
}

#[when("the user clicks an arc end point")]
fn click_arc_end_point(world: &mut ApplicationWorld) {
    click_model_point(world, [2.0, 1.0, 0.0]);
}

#[then("a dynamic dimension is displayed beside the pointer")]
fn dynamic_dimension_displayed(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).dynamic_dimension_visible);
    assert!(diagnostics::window_geometry("##spatial-line-hud").is_some());
}

#[then("a dynamic angle is displayed beside the pointer")]
fn dynamic_angle_displayed(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).dynamic_angle_visible);
    assert!(diagnostics::window_geometry("##spatial-line-hud").is_some());
}

#[then("no dynamic dimension input is displayed beside the pointer")]
fn no_dynamic_dimension_displayed(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).dynamic_dimension_visible);
    assert!(diagnostics::window_geometry("##spatial-line-hud").is_none());
}

#[then("no dynamic angle input is displayed beside the pointer")]
fn no_dynamic_angle_displayed(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).dynamic_angle_visible);
    assert!(diagnostics::window_geometry("##spatial-line-hud").is_none());
}

#[then("the point pick cue clears")]
fn point_pick_cue_clears(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).pick_cue.is_none());
}

#[then("arc placement ends")]
fn arc_placement_ends(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).arc_mode.is_none());
}

#[then("arc placement ends and the status returns to Ready")]
fn arc_placement_ends_ready(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).arc_mode.is_none());
    expect_status_prompt(world, "Ready");
}

#[then("the existing sketch geometry remains unchanged")]
fn existing_geometry_unchanged(world: &mut ApplicationWorld) {
    let lines_before = world.observed_counts.first().copied().unwrap_or(1);
    let arcs_before = world.observed_counts.get(1).copied().unwrap_or(0);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.lines().len(), lines_before);
    assert_eq!(sketch.arcs().len(), arcs_before);
}

#[given("the user creates a three-point arc through (10, 0, 0), (20, 10, 0), and (30, 0, 0) mm")]
fn create_specific_three_point_arc(world: &mut ApplicationWorld) {
    click_arc_flyout_arrow(world);
    click_arc_flyout_choice(world, "Arc Three Point");
    click_model_point(world, [1.0, 0.0, 0.0]);
    click_model_point(world, [3.0, 0.0, 0.0]);
    click_model_point(world, [2.0, 1.0, 0.0]);
    assert_eq!(active_spatial_sketch(world).arcs().len(), 1);
}

#[given(
    "the user creates a center-point arc with center (20, 0, 0), start (30, 0, 0), and end (20, 10, 0) mm"
)]
fn create_specific_center_point_arc(world: &mut ApplicationWorld) {
    click_arc_flyout_arrow(world);
    click_arc_flyout_choice(world, "Arc Center Point");
    click_model_point(world, [2.0, 0.0, 0.0]);
    click_model_point(world, [3.0, 0.0, 0.0]);
    click_model_point(world, [2.0, 1.0, 0.0]);
    assert_eq!(active_spatial_sketch(world).arcs().len(), 1);
}

#[given("the user ends arc placement and selects that arc")]
fn end_arc_and_select_it(world: &mut ApplicationWorld) {
    for _ in 0..2 {
        if spatial_state(world).arc_mode.is_none() {
            break;
        }
        press_key(world, ViewportPhysicalKey::Escape);
    }
    let mid = arc_body_point(world);
    click_model_point(world, mid);
    assert!(spatial_state(world).selected_arc.is_some());
}

#[given("the pointer is away from the selected arc")]
fn pointer_away_from_arc(world: &mut ApplicationWorld) {
    let empty = viewport_entity_selection::empty_viewport_point(world);
    world.hover(empty);
    world.pump(Vec::new());
}

#[then("the context menu offers Repeat Three Point Arc")]
fn menu_offers_repeat_three_point_arc(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Three Point Arc");
}

#[then("the context menu offers Repeat Center Arc")]
fn menu_offers_repeat_center_arc(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Center Arc");
}

#[then("the context menu offers Display Curvature")]
fn menu_offers_display_curvature(world: &mut ApplicationWorld) {
    world.expect_text("Display Curvature");
}
