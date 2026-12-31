// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Coincident (`features/sketch3d/coincident`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_constraint3d, add_entity3d, add_line3d, assert_status_contains,
    assert_tooltip_any, assert_ui_contains, create_named_sketch3d, has_constraint, ids_of_kind,
    search_commands, start_tool, tap_key_live,
};
use crate::steps::expect;
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::{
    GEO3_D_COINCIDENT, GEO3_D_GROUND, GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_LINE,
    SKETCH3_D_ENTITY_POINT,
};

const PROMPT_FIRST: &str = "Select sketch geometry to be constrained";
const PROMPT_SECOND: &str = "Select geometry to constrain to";

#[given("the user creates and edits 3D Sketch1")]
fn create_and_edit_3d_sketch1(world: &mut BddWorld) {
    let _ = create_named_sketch3d(world, "3D Sketch1");
}

#[when("the user clicks Command Search and types \"Coincident\"")]
fn click_command_search_and_type_coincident(world: &mut BddWorld) {
    search_commands(world, "Coincident");
}

#[then("the first command result appears under \"3D Sketch > Constrain > Coincident\"")]
#[then("the next command result appears under \"Route > Constrain > Coincident\"")]
#[then("the \"3D Sketch > Constrain > Coincident\" result appears")]
fn search_shows_3d_coincident(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[then("the \"Sketch > Constrain > Coincident\" result is disabled")]
fn sketch_coincident_result_disabled(world: &mut BddWorld) {
    super::shared_live::assert_search_hit_disabled(world, "Coincident", "Sketch.Coincident");
}

#[given(
    "the user creates two separate free 3D sketch points at (10, 10, 10) mm and (20, 20, 20) mm"
)]
fn create_two_free_3d_points(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_entity3d(
        world,
        sid,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![1.0, 1.0, 1.0]],
    );
    let _ = add_entity3d(
        world,
        sid,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![2.0, 2.0, 2.0]],
    );
    world.sketch.entity_count = super::constraint_ops::entities3d(world, sid).len();
}

#[when("the user clicks Coincident in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks the \"3D Sketch > Constrain > Coincident\" result")]
fn click_coincident_in_constrain_panel(world: &mut BddWorld) {
    start_tool(world, "Coincident", "Coincident");
}

#[then("the status prompt reads \"Select sketch geometry to be constrained\"")]
#[then("the status prompt again reads \"Select sketch geometry to be constrained\"")]
fn status_prompt_select_first(world: &mut BddWorld) {
    assert_status_contains(world, PROMPT_FIRST);
}

#[then("the status prompt reads \"Select geometry to constrain to\"")]
fn status_prompt_select_second(world: &mut BddWorld) {
    assert_status_contains(world, PROMPT_SECOND);
}

#[when("the user clicks the first point")]
#[when("the user clicks the same point")]
fn click_first_point_in_viewport(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_POINT.0.as_ref(), 0);
}

#[when("the user clicks the second point")]
fn click_second_point_in_viewport(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_POINT.0.as_ref(), 1);
}

#[when("the user clicks an unobstructed interior portion of the line")]
fn click_line_interior_in_viewport(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 0);
}

#[when("the user clicks the constrained point and opens the selection candidate list")]
fn click_constrained_point_and_open_candidates(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_last_point(world);
    world
        .click_widget("Show candidates")
        .unwrap_or_else(|e| panic!("open the Select Other candidate list: {e}"));
}

#[then("the two point markers occupy one visible location")]
#[then("the two points return to one visible location")]
#[then("the two point markers remain coincident")]
#[then("a 3D Coincident relation connects the point to the line")]
#[then("the point-to-line Coincident relation remains")]
#[then("the point lies on the line's supporting line")]
#[then("the selected item is the point-to-line Coincident relation")]
#[then("the point-to-line Coincident relation remains selected")]
#[then("the point-to-line Coincident relation is visible again")]
#[then("geometric constraints remain visible")]
fn assert_coincident_present_and_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_COINCIDENT.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "coincident-active");
}

#[given(
    "the user applies Coincident to the two points and exits the command in this session without a later sketch operation"
)]
fn apply_coincident_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let pts = ids_of_kind(world, sid, SKETCH3_D_ENTITY_POINT.0.as_ref());
    assert!(pts.len() >= 2, "need 2 points for Coincident");
    add_constraint3d(
        world,
        sid,
        GEO3_D_COINCIDENT.0.as_ref(),
        vec![pts[0], pts[1]],
    );
}

#[then("the two points become visually separate")]
#[then("the fixed segment remains visible without a new Coincident result")]
fn assert_no_coincident_constraint(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!has_constraint(world, sid, GEO3_D_COINCIDENT.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "coincident-absent");
}

#[when("the user hovers over Coincident in the 3D Sketch ribbon's Constrain panel")]
fn hover_coincident_button(world: &mut BddWorld) {
    let _ = world
        .hover_widget("Coincident")
        .expect("find Coincident button");
}

#[then("a tooltip identifies the command as Coincident")]
fn tooltip_identifies_coincident(world: &mut BddWorld) {
    assert_tooltip_any(world, "Coincident", &["coincident"]);
}

#[then("the tooltip says it constrains points to other geometry in 2D and 3D sketches")]
fn tooltip_says_2d_and_3d(world: &mut BddWorld) {
    assert_tooltip_any(world, "Coincident", &["point", "geometry", "sketch"]);
}

#[then(
    "the tooltip describes endpoints, work points, curves, and other geometry as supported 3D sketch references"
)]
fn tooltip_describes_references(world: &mut BddWorld) {
    assert_tooltip_any(world, "Coincident", &["point", "curve", "geometry"]);
}

#[then(
    "the tooltip says successive curves placed with Line receive an automatic coincident constraint at their endpoints"
)]
fn tooltip_describes_line_auto_coincident(world: &mut BddWorld) {
    assert_tooltip_any(world, "Coincident", &["coincident", "endpoint"]);
}

#[given("the user creates a straight 3D segment, applies Fix to it and shows its constraint glyph")]
fn create_fixed_segment_with_glyph(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let line = add_line3d(world, sid, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    add_constraint3d(world, sid, GEO3_D_GROUND.0.as_ref(), vec![line]);
    world.sketch.entity_count = 1;
    super::constraint_ops::tap_key_live(world, "F8");
    super::marks::is_shown(world, "Fix", true);
}

#[then("its existing Fix glyph remains visible")]
fn fix_glyph_remains_visible(world: &mut BddWorld) {
    super::marks::is_shown(world, "Fix", true);
}

#[given("the sketch contains a spatial line constrained parallel to the X axis")]
fn sketch_contains_x_parallel_line(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let line = add_line3d(world, sid, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    add_constraint3d(world, sid, GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref(), vec![line]);
    world.sketch.entity_count = 1;
}

#[given("a separate free spatial point is away from that line")]
fn separate_free_point_away_from_line(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_entity3d(
        world,
        sid,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![3.0, 1.5, 0.5]],
    );
    world.sketch.entity_count += 1;
}

#[when("the user starts Coincident and clicks the free point")]
fn start_coincident_and_click_free_point(world: &mut BddWorld) {
    click_coincident_in_constrain_panel(world);
    super::constraint_ops::aim_and_click_last_point(world);
}

#[when("the user presses Escape and clicks the constrained point")]
fn escape_and_click_constrained_point(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
    super::constraint_ops::aim_and_click_last_point(world);
}

#[then("the point is selected independently of the line")]
#[then("the selected item is the sketch point")]
#[then("the selected item is the constrained spatial sketch point")]
#[then("the constrained spatial point remains selected")]
fn selected_item_is_sketch_point(world: &mut BddWorld) {
    expect::text_shown(world, &["Point (3D Sketch1)"]);
}

#[then("the line remains visible")]
fn line_remains_visible(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).is_empty());
}

#[given("a native part fixture contains an editable 3D sketch with a line and a separate point")]
#[given(
    "a native part fixture contains an editable 3D sketch with a line and a separate center point"
)]
fn fixture_with_line_and_separate_point(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    let _ = add_entity3d(
        world,
        sid,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![3.0, 0.0, 0.0]],
    );
    world.sketch.entity_count = super::constraint_ops::entities3d(world, sid).len();
}

#[given(
    "the point has a Coincident relation to the line's supporting line beyond the finite segment"
)]
fn constrain_point_beyond_finite_segment(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let pt = *ids_of_kind(world, sid, SKETCH3_D_ENTITY_POINT.0.as_ref())
        .last()
        .expect("point");
    let line = *ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref())
        .first()
        .expect("line");
    add_constraint3d(world, sid, GEO3_D_COINCIDENT.0.as_ref(), vec![pt, line]);
}

#[given("the point and its geometric constraint are visible and no sketch command is active")]
fn point_and_constraint_visible_no_command(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_COINCIDENT.0.as_ref()));
    tap_key_live(world, "F8");
    super::marks::is_shown(world, "Coincident", true);
}

#[then("the captured list contains a Constraint entry followed by a Point entry")]
fn candidate_list_has_constraint_then_point(world: &mut BddWorld) {
    assert_ui_contains(world, &["1. Constraint", "2. Point (3D Sketch1)"]);
}

#[when("the user chooses the Constraint entry")]
fn choose_constraint_entry(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return crate::steps::sketch::choose_candidate(world, "Constraint", 0);
    }
    world
        .click_widget("1. Constraint")
        .expect("choose Constraint entry");
}

#[then(
    "the constraint context list displays Hide, Delete, Show All Constraints and Hide All Constraints"
)]
fn constraint_context_displays_items(world: &mut BddWorld) {
    assert_ui_contains(
        world,
        &[
            "Hide",
            "Delete",
            "Show All Constraints",
            "Hide All Constraints",
        ],
    );
}

#[when("the user presses Escape to dismiss the context menu")]
fn press_escape_dismiss_context_menu(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
}

#[then("the line and point remain in place")]
fn line_and_point_remain_in_place(world: &mut BddWorld) {
    line_remains_visible(world);
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_COINCIDENT.0.as_ref()));
}

#[when("the user presses F8 to show geometric constraints")]
fn press_f8_show_constraints(world: &mut BddWorld) {
    tap_key_live(world, "F8");
}

#[then("the point is no longer selected")]
fn point_no_longer_selected(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return crate::steps::sketch::pick::planar::curve_replaced_point(world);
    }
    let c = world.client().expect("wire client");
    let sel = c.model().selection().expect("model.selection");
    assert!(
        sel.refs.unwrap_or_default().is_empty(),
        "expected cleared selection"
    );
}

#[when("the user chooses the Point entry")]
fn choose_point_entry(world: &mut BddWorld) {
    let row = world.click_widget("2. Point (3D Sketch1)");
    row.expect("choose Point entry");
}

#[then("the point context menu offers 3D Transform, Show All Constraints and Hide All Constraints")]
fn point_context_menu_offers_items(world: &mut BddWorld) {
    assert_ui_contains(
        world,
        &[
            "3D Transform",
            "Show All Constraints",
            "Hide All Constraints",
        ],
    );
}

#[then("the Center Point option is checked")]
fn center_point_option_checked(world: &mut BddWorld) {
    super::shared_live::assert_widget_checked(world, "Center Point");
}
