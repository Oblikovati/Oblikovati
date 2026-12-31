// SPDX-License-Identifier: GPL-2.0-only
//! Core placement and lifecycle steps for 3D Sketch -> Arc (`sketch3d/arc`) (#4303).

use super::live::{
    add_arc_mm, add_line_mm, assert_a11y_absent, assert_a11y_contains, assert_widget_absent,
    assert_widget_visible, click_control, click_viewport, count_kind, create_named_sketch3d,
    ensure_active_sketch3d, entities, record_entity_baseline, right_click_viewport,
    tap_key_checked,
};
use crate::{steps::sketch3d::line::guides, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_ARC;

#[given("the user creates and enters 3D Sketch1")]
fn create_and_enter_3d_sketch1(world: &mut BddWorld) {
    create_named_sketch3d(world, "3D Sketch1");
    record_entity_baseline(world);
}

#[given("the user creates an ordinary line from (-40, -20, 0) to (-10, -20, 0) mm")]
fn create_background_ordinary_line(world: &mut BddWorld) {
    add_line_mm(world, [-40.0, -20.0, 0.0], [-10.0, -20.0, 0.0], false);
    record_entity_baseline(world);
}

#[given("a 3D sketch is active and no command is active")]
#[given("a 3D sketch is active with no command active")]
#[given("a populated 3D sketch is active and no command is active")]
fn active_3d_sketch_idle(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[given("Dynamic Dimension is enabled")]
fn dynamic_dimension_enabled(world: &mut BddWorld) {
    set_dynamic_dimension_state(world, true);
}

#[given("Dynamic Dimension is disabled")]
fn dynamic_dimension_disabled(world: &mut BddWorld) {
    set_dynamic_dimension_state(world, false);
}

fn set_dynamic_dimension_state(world: &mut BddWorld, enabled: bool) {
    ensure_active_sketch3d(world);
    right_click_viewport(world, 140, 80);
    let node = world
        .find_widget("Dynamic Dimension")
        .expect("Dynamic Dimension in context menu");
    if node.checked != enabled {
        click_control(world, "Dynamic Dimension");
    } else {
        tap_key_checked(world, "Escape");
    }
}

#[when("the user clicks the Arc flyout arrow in the 3D Sketch ribbon's Draw panel")]
fn click_arc_flyout(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    guides::note_without(world);
    click_control(world, "Arc");
    assert_widget_visible(world, "3D Arc");
}

#[then("the flyout offers \"Arc Three Point\" and \"Arc Center Point\"")]
fn flyout_offers_arc_choices(world: &mut BddWorld) {
    assert_widget_visible(world, "Arc Three Point");
    assert_widget_visible(world, "Arc Center Point");
}

#[when("the user clicks \"Arc Center Point\" in the flyout")]
fn click_arc_center_point_in_flyout(world: &mut BddWorld) {
    record_entity_baseline(world);
    click_control(world, "Arc Center Point");
}

#[when("the user clicks \"Arc Three Point\" in the flyout")]
fn click_arc_three_point_in_flyout(world: &mut BddWorld) {
    record_entity_baseline(world);
    click_control(world, "Arc Three Point");
}

#[then("the status prompt reads \"Select center\"")]
#[then("the status prompt still reads \"Select center\"")]
fn prompt_select_center(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(world, "Select center");
}

#[then("the status prompt reads \"Select start of arc\"")]
fn prompt_select_start_of_arc(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(
        world,
        "Select start of arc",
    );
}

#[then("the status prompt reads \"Select end of arc\"")]
fn prompt_select_end_of_arc(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(world, "Select end of arc");
}

#[then("the status prompt reads \"Select point on arc\"")]
fn prompt_select_point_on_arc(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(
        world,
        "Select point on arc",
    );
}

#[then("the status prompt reads \"Select start point\"")]
fn prompt_select_start_point(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(
        world,
        "Select start point",
    );
}

#[then("the status prompt reads \"Select end point\"")]
fn prompt_select_end_point(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_status_contains_or_a11y(world, "Select end point");
}

#[when("the user presses Escape before choosing a center")]
#[when("the user presses Escape once")]
fn press_escape_arc(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
}

#[then("the coordinate triad disappears")]
fn coordinate_triad_disappears(world: &mut BddWorld) {
    guides::are_away(world);
}

#[then("no arc is created")]
#[then("no arc has been accepted from this placement")]
#[then("no arc from the pending placement remains")]
fn no_arc_created(world: &mut BddWorld) {
    assert_eq!(
        entities(world).len(),
        world.sketch.entity_count,
        "expected no new arc entity to be committed"
    );
}

#[when("the user clicks an end point")]
fn click_three_point_end(world: &mut BddWorld) {
    click_viewport(world, 80, 0);
}

#[when("the user clicks a point on the arc")]
fn click_point_on_arc(world: &mut BddWorld) {
    click_viewport(world, 40, -40);
}

#[then("the accepted arc remains visible in the sketch")]
#[then("the accepted center-point arc remains visible in the sketch")]
fn accepted_arc_visible(world: &mut BddWorld) {
    let ok = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        (count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()) > 0).then_some(())
    });
    assert!(
        ok.is_some(),
        "expected at least one committed 3D arc in the active sketch"
    );
}

#[when("the user clicks a center point in the viewport")]
fn click_center_point(world: &mut BddWorld) {
    click_viewport(world, 0, 0);
}

#[when("the user clicks an arc start point")]
fn click_arc_start_point(world: &mut BddWorld) {
    click_viewport(world, 60, 0);
}

#[when("the user clicks an arc end point")]
fn click_arc_end_point(world: &mut BddWorld) {
    click_viewport(world, 0, -60);
}

#[then("a dynamic dimension is displayed beside the pointer")]
fn dynamic_dimension_displayed(world: &mut BddWorld) {
    assert_a11y_contains(world, "Dynamic Dimension");
}

#[then("a dynamic angle is displayed beside the pointer")]
fn dynamic_angle_displayed(world: &mut BddWorld) {
    assert_a11y_contains(world, "Angle");
}

#[then("no dynamic dimension input is displayed beside the pointer")]
fn no_dynamic_dimension_displayed(world: &mut BddWorld) {
    assert_widget_absent(world, "Dynamic Dimension Input");
}

#[then("no dynamic angle input is displayed beside the pointer")]
fn no_dynamic_angle_displayed(world: &mut BddWorld) {
    assert_widget_absent(world, "Dynamic Angle Input");
}

#[then("the point pick cue clears")]
fn point_pick_cue_clears(world: &mut BddWorld) {
    assert_a11y_absent(world, "Point (3D Sketch");
}

#[then("arc placement ends")]
fn arc_placement_ends(world: &mut BddWorld) {
    assert_a11y_contains(world, "Ready");
}

#[then("arc placement ends and the status returns to Ready")]
fn arc_placement_ends_ready(world: &mut BddWorld) {
    assert_a11y_contains(world, "Ready");
}

#[then("the existing sketch geometry remains unchanged")]
fn existing_geometry_unchanged(world: &mut BddWorld) {
    assert_eq!(
        entities(world).len(),
        world.sketch.entity_count,
        "expected existing sketch geometry count to remain unchanged"
    );
}

#[given("the user creates a three-point arc through (10, 0, 0), (20, 10, 0), and (30, 0, 0) mm")]
fn create_specific_three_point_arc(world: &mut BddWorld) {
    // The application keeps the last method of the flyout.
    ensure_active_sketch3d(world);
    click_control(world, "Arc");
    click_control(world, "Arc Three Point");
    tap_key_checked(world, "Escape");
    add_arc_mm(world, [20.0, 0.0, 0.0], [10.0, 0.0, 0.0], [30.0, 0.0, 0.0]);
    record_entity_baseline(world);
}

#[given(
    "the user creates a center-point arc with center (20, 0, 0), start (30, 0, 0), and end (20, 10, 0) mm"
)]
fn create_specific_center_point_arc(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    click_control(world, "Arc");
    assert_widget_visible(world, "Arc Center Point");
    click_control(world, "Arc Center Point");
    tap_key_checked(world, "Escape");
    add_arc_mm(world, [20.0, 0.0, 0.0], [30.0, 0.0, 0.0], [20.0, 10.0, 0.0]);
    record_entity_baseline(world);
}

#[given("the user ends arc placement and selects that arc")]
fn end_arc_and_select_it(world: &mut BddWorld) {
    tap_key_checked(world, "Escape");
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_ARC.0.as_ref(),
        0,
    );
}

#[given("the pointer is away from the selected arc")]
fn pointer_away_from_arc(world: &mut BddWorld) {
    assert!(
        count_kind(world, SKETCH3_D_ENTITY_ARC.0.as_ref()) > 0,
        "expected an arc in the active 3D sketch"
    );
}

#[then("the context menu offers Repeat Three Point Arc")]
fn menu_offers_repeat_three_point_arc(world: &mut BddWorld) {
    assert_a11y_contains(world, "Repeat Three Point Arc");
}

#[then("the context menu offers Repeat Center Arc")]
fn menu_offers_repeat_center_arc(world: &mut BddWorld) {
    assert_a11y_contains(world, "Repeat Center Arc");
}

#[then("the context menu offers Display Curvature")]
fn menu_offers_display_curvature(world: &mut BddWorld) {
    assert_a11y_contains(world, "Display Curvature");
}
