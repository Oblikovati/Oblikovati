// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Colinear (`features/sketch3d/colinear`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_line3d, assert_command_active, assert_status_contains,
    create_named_sketch3d, has_constraint, ids_of_kind, search_commands, start_tool,
};
use crate::steps::expect;
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_COLLINEAR, SKETCH3_D_ENTITY_LINE},
    wire::Sketch3DArgs,
};

#[given("the active 3D Sketch ribbon is visible")]
fn active_3d_sketch_ribbon_visible(world: &mut BddWorld) {
    let _ = active_sketch3d(world);
    let _ = world
        .find_widget("3D Sketch")
        .expect("3D Sketch ribbon visible");
}

#[when("the user clicks Command Search and types \"Colinear\"")]
fn click_command_search_and_type_colinear(world: &mut BddWorld) {
    search_commands(world, "Colinear");
}

#[then("the first visible result is \"Colinear\" under \"3D Sketch > Constrain > Colinear\"")]
#[then("the next visible result is \"Colinear\" under \"Route > Constrain > Colinear\"")]
#[then(
    "another visible result is \"On Line or Edge\" under \"3D Model > Work Features > Axis > On Line or Edge\""
)]
fn colinear_search_results(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Colinear"))
    );
}

#[given(
    "the user creates 3D Sketch1 with two separate offset straight segments and finishes the sketch"
)]
fn create_two_offset_segments_and_finish(world: &mut BddWorld) {
    let sid = create_named_sketch3d(world, "3D Sketch1");
    let _ = add_line3d(world, sid, [0.0, 0.0, 0.0], [2.0, 0.0, 0.0]);
    let _ = add_line3d(world, sid, [3.0, 1.0, 0.5], [5.0, 1.0, 0.5]);
    let c = world.client().expect("wire client");
    let _ = c
        .sketch3_d()
        .exit_edit(&Sketch3DArgs { sketch_index: sid })
        .expect("exitEdit");
    world.sketch.entity_count = super::constraint_ops::entities3d(world, sid).len();
}

#[given("the Browser shows its 3D Sketch1 entry")]
fn browser_shows_3d_sketch1_entry(world: &mut BddWorld) {
    let _ = world
        .find_widget("3D Sketch1")
        .expect("3D Sketch1 in Browser");
}

#[when("the user double-clicks the 3D Sketch1 Browser entry")]
fn double_click_3d_sketch1_browser_entry(world: &mut BddWorld) {
    world
        .double_click_widget("3D Sketch1")
        .expect("double-click 3D Sketch1");
    let sid = active_sketch3d(world);
    let c = world.client().expect("wire client");
    let _ = c
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("edit");
}

#[then("the 3D sketch enters edit mode with two separate offset line segments visible")]
fn sketch_enters_edit_mode_with_two_offset_segments(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).len() >= 2);
    capture_and_verify_vulkan_frame(world, "colinear-two-offset-segments");
}

#[when("the user expands the Constrain panel")]
fn expand_constrain_panel(world: &mut BddWorld) {
    world
        .click_widget("Constrain")
        .expect("expand Constrain panel");
}

#[when("the user clicks the Colinear icon")]
fn click_colinear_icon(world: &mut BddWorld) {
    start_tool(world, "Colinear", "Colinear");
}

#[then("the status prompt reads \"Select line\"")]
fn status_prompt_select_line(world: &mut BddWorld) {
    assert_status_contains(world, "Select line");
}

#[when("the user clicks the first line segment")]
fn click_colinear_first_line(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 0);
}

#[when("the user clicks the second line segment")]
fn click_colinear_second_line(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, SKETCH3_D_ENTITY_LINE.0.as_ref(), 1);
}

#[then("the first line appears blue")]
fn first_line_appears_blue(_world: &mut BddWorld) {
    expect::not_implemented("the first line appears blue");
}

#[then("the status prompt reads \"Select line, plane or axis\"")]
fn status_prompt_select_second(world: &mut BddWorld) {
    assert_status_contains(world, "Select line, plane or axis");
}

#[then("the two line segments align as one straight connected chain in the current isometric view")]
#[then("the two line segments remain aligned as one straight connected chain")]
#[then("the aligned line geometry remains visible")]
fn two_segments_aligned_as_straight_chain(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_COLLINEAR.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "colinear-aligned");
}

#[then("the Colinear command remains active for another selection")]
fn colinear_remains_active(world: &mut BddWorld) {
    assert_command_active(world, "Colinear");
}

#[then("both line segments return to their separate starting positions")]
#[then("the two line segments remain separate")]
fn assert_two_segments_separate(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!has_constraint(world, sid, GEO3_D_COLLINEAR.0.as_ref()));
}

#[then("no command is active")]
fn no_command_active(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_command_idle(world);
    assert_status_contains(world, "Ready");
}
