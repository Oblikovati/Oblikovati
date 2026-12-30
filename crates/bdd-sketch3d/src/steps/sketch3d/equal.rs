// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Equal (`features/sketch3d/equal`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_arc3d, add_line3d, aim_and_click_nth_entity, assert_status_contains,
    assert_ui_contains, constraints3d, has_constraint, ids_of_kind, search_commands,
    set_camera_view, start_tool,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::types::{GEO3_D_EQUAL, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_LINE};

const EQUAL_PROMPT_FIRST: &str = "Select first line or arc to make equal";
const EQUAL_PROMPT_SECOND: &str =
    "Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift";

#[given(
    "the user creates separate lines from (-50, -30, 0) to (-10, -30, 0) mm and from (10, -30, 0) to (25, -30, 0) mm"
)]
fn create_separate_unequal_lines(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_line3d(world, sid, [-5.0, -3.0, 0.0], [-1.0, -3.0, 0.0]);
    let _ = add_line3d(world, sid, [1.0, -3.0, 0.0], [2.5, -3.0, 0.0]);
    world.sketch.entity_count = super::constraint_ops::entities3d(world, sid).len();
}

#[given(
    "the user creates connected lines from (-30, -20, 0) to (0, 0, 0) mm and from (0, 0, 0) to (20, 0, 0) mm"
)]
fn create_connected_unequal_lines(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_line3d(world, sid, [-3.0, -2.0, 0.0], [0.0, 0.0, 0.0]);
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    world.sketch.entity_count = super::constraint_ops::entities3d(world, sid).len();
}

#[given(
    "the user creates three-point arcs through (20, -10, 0), (30, 10, 0), (40, -10, 0) mm and through (50, -10, 0), (55, 0, 0), (60, -10, 0) mm"
)]
fn create_two_unequal_arcs(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_arc3d(
        world,
        sid,
        [2.0, -1.0, 0.0],
        [3.0, 1.0, 0.0],
        [4.0, -1.0, 0.0],
    );
    let _ = add_arc3d(
        world,
        sid,
        [5.0, -1.0, 0.0],
        [5.5, 0.0, 0.0],
        [6.0, -1.0, 0.0],
    );
    world.sketch.entity_count = super::constraint_ops::entities3d(world, sid).len();
}

#[when("the user clicks Command Search and types \"Equal\"")]
fn click_command_search_and_type_equal(world: &mut BddWorld) {
    search_commands(world, "Equal");
}

#[then("the top visible result is \"Equal\" under \"3D Sketch > Constrain > Equal\"")]
#[then("the next visible result is \"Equal\" under \"Sketch > Constrain > Equal\"")]
#[then("a further visible result is \"Mirror\" under \"3D Model > Pattern > Mirror\"")]
fn equal_search_results(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[when("the user clicks the result under \"3D Sketch > Constrain > Equal\"")]
fn click_equal_search_result(world: &mut BddWorld) {
    super::command_search::click_row(world, "Equal", "3D Sketch > Constrain > Equal");
}

#[when("the user clicks Equal in the gallery")]
#[when("the user clicks Equal")]
fn click_equal_command(world: &mut BddWorld) {
    start_tool(world, "Equal", "Equal");
}

#[given("the active 3D sketch contains two separate straight line segments")]
#[given(
    "the active 3D sketch contains two separate straight line segments of visibly different lengths"
)]
#[given(
    "the active 3D sketch contains two connected straight segments with visibly different projected lengths"
)]
fn active_sketch_has_two_lines(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).len() >= 2);
}

#[given("the active 3D sketch contains visible straight segments")]
#[given("the active 3D sketch contains a visible straight segment")]
fn active_sketch_has_visible_straight_segments(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).is_empty());
}

#[given("no constraint already relates the two segments")]
#[given("no relation already constrains their lengths to be equal")]
#[given("no Equal relation already links the arcs")]
#[then("no Equal relation is created")]
fn no_equal_constraint_exists(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!has_constraint(world, sid, GEO3_D_EQUAL.0.as_ref()));
}

#[given("the viewport shows the sketch in the Front view")]
fn viewport_shows_front_view(world: &mut BddWorld) {
    set_camera_view(world, [0.0, 0.0, 20.0], [0.0, 0.0, 0.0], "equal-front-view");
}

#[given(
    "the active 3D sketch contains two separate three-point arcs of visibly different projected sizes"
)]
fn active_sketch_has_two_unequal_arcs(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(ids_of_kind(world, sid, SKETCH3_D_ENTITY_ARC.0.as_ref()).len() >= 2);
}

#[when("the user clicks the Constrain panel dropdown on the 3D Sketch ribbon")]
#[when("the user clicks the Constrain gallery on the 3D Sketch ribbon")]
fn open_constrain_gallery(world: &mut BddWorld) {
    world
        .click_widget("Constrain")
        .expect("click Constrain gallery");
}

#[then("the status prompt reads \"Select first line or arc to make equal\"")]
fn status_prompt_first_equal(world: &mut BddWorld) {
    assert_status_contains(world, EQUAL_PROMPT_FIRST);
}

#[then(
    "the status prompt reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
#[then(
    "the status prompt still reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
fn status_prompt_second_equal(world: &mut BddWorld) {
    assert_status_contains(world, EQUAL_PROMPT_SECOND);
}

#[when("the user clicks the longer segment")]
#[when("the user clicks the straight segment")]
fn click_equal_first_line(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 0);
}

#[when("the user clicks the shorter segment")]
fn click_equal_second_line(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 1);
}

#[when("the user clicks the longer diagonal segment")]
fn click_equal_first_connected_line(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 2);
}

#[when("the user clicks the shorter horizontal segment")]
fn click_equal_second_connected_line(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 3);
}

#[when("the user clicks the larger arc")]
fn click_equal_first_arc(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_ARC.0.as_ref(), 0);
}

#[when("the user clicks the smaller arc")]
fn click_equal_second_arc(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_ARC.0.as_ref(), 1);
}

#[then("the shorter segment visibly changes length to match the longer segment")]
#[then("the two segments appear equal in projected length")]
#[then("the first-selected diagonal appears shorter than it did before the relation")]
#[then("the smaller arc visibly grows")]
#[then("the arcs appear to have matching projected radii")]
fn equal_constraint_applied(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_EQUAL.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "equal-applied");
}

#[given("Equal has accepted a relation and is asking for a first line or arc again")]
fn equal_accepted_relation_from_search(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let lines = ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
    assert!(lines.len() >= 2, "need 2 lines for Equal relation");
    start_tool(world, "Equal", "Equal");
    aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 0);
    aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 1);
}

#[then("the status prompt remains active for another selection")]
fn status_prompt_remains_active(world: &mut BddWorld) {
    assert_status_contains(world, EQUAL_PROMPT_FIRST);
}

#[then("the existing straight segments remain unchanged")]
fn existing_segments_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(constraints3d(world, sid).is_empty());
}

#[then("the selected curve appears blue")]
fn selected_curve_appears_blue(world: &mut BddWorld) {
    super::pick_colour::is_highlighted(world);
}

#[then("the pick cue identifies \"1. Curve (3D Sketch1)\"")]
fn pick_cue_identifies_curve(world: &mut BddWorld) {
    assert_ui_contains(world, &["1. Curve ("]);
}

#[then("the curve returns to its unselected appearance")]
fn curve_returns_unselected(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
    capture_and_verify_vulkan_frame(world, "equal-curve-unselected");
}
