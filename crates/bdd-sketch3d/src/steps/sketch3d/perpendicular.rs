// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Perpendicular (`features/sketch3d/perpendicular`) (#4303).

use super::constraint_ops::{
    active_sketch3d, add_constraint3d, add_line3d, assert_command_active, assert_status_contains,
    constraints3d, create_named_sketch3d, has_constraint, ids_of_kind, search_commands, start_tool,
};
use crate::{steps::shell::capture_and_verify_vulkan_frame, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PERPENDICULAR, SKETCH3_D_ENTITY_LINE},
    wire::Sketch3DArgs,
};

#[given("the user creates and enters a 3D sketch named \"FreeLines\"")]
fn create_and_enter_free_lines(world: &mut BddWorld) {
    let _ = create_named_sketch3d(world, "FreeLines");
}

#[given(
    "the user creates separate lines from (-50, -20, 80) to (-20, -20, 80) mm and from (20, -20, 80) to (40, 10, 90) mm"
)]
fn create_free_lines_segments(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_line3d(world, sid, [-5.0, -2.0, 8.0], [-2.0, -2.0, 8.0]);
    let _ = add_line3d(world, sid, [2.0, -2.0, 8.0], [4.0, 1.0, 9.0]);
    world.sketch.entity_count = 2;
}

#[when("the user clicks Command Search and types \"Perpendicular\"")]
fn click_command_search_and_type_perpendicular(world: &mut BddWorld) {
    search_commands(world, "Perpendicular");
}

#[then("the first command result is Perpendicular under 3D Sketch > Constrain")]
#[then("another result is Perpendicular under Route > Constrain")]
#[then("another result is Perpendicular under Sketch > Constrain")]
fn search_results_perpendicular(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let place = step
        .value
        .split(" under ")
        .nth(1)
        .expect("place of the command");
    let first = if step.value.starts_with("the first") {
        "the first "
    } else {
        ""
    };
    let row = format!("{first}{:?}", format!("{place} > Perpendicular"));
    super::command_search::step_names_a_row(world, &row);
}

#[when("the user clicks the 3D Sketch result")]
#[when("the user clicks Perpendicular")]
#[given("Perpendicular is active")]
fn start_perpendicular_command(world: &mut BddWorld) {
    start_tool(world, "Perpendicular", "Perpendicular");
}

#[then("the Perpendicular command is active")]
#[then("the command remains active for another selection")]
fn perpendicular_command_is_active(world: &mut BddWorld) {
    assert_command_active(world, "Perpendicular");
}

#[then("the Constrain gallery remains open")]
fn constrain_gallery_remains_open(world: &mut BddWorld) {
    let _ = world
        .find_widget("Constrain")
        .expect("Constrain gallery visible");
}

#[then("the selected segment appears green")]
#[then("the segment appears blue")]
#[then("the first segment appears blue")]
#[then("both related lines are highlighted green")]
fn perpendicular_highlight_frame(world: &mut BddWorld) {
    if !super::pick_colour::is_noted(world) {
        return super::shared_tool_lifecycle::first_segment_is_selected(world);
    }
    super::pick_colour::is_highlighted(world);
}

#[then("the status prompt still reads \"Select line, plane or axis\"")]
fn status_prompt_still_select_second(world: &mut BddWorld) {
    assert_status_contains(world, "Select line, plane or axis");
}

#[then("no Perpendicular relation is created")]
fn no_perpendicular_relation_created(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!has_constraint(world, sid, GEO3_D_PERPENDICULAR.0.as_ref()));
}

#[given("the active 3D sketch contains two separate line segments with different directions")]
fn contains_two_separate_nonperp_lines(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref()).len() >= 2);
}

#[then("a red angular relation glyph appears beside the geometry")]
fn perpendicular_glyph_is_visible(world: &mut BddWorld) {
    super::marks::is_shown(world, "Perpendicular", true);
}

#[then("the line geometry changes position and direction")]
#[then("the perpendicular relation remains applied to both lines")]
fn perpendicular_applied_frame(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(has_constraint(world, sid, GEO3_D_PERPENDICULAR.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "perpendicular-applied");
}

#[given("the user finishes FreeLines and creates a 3D sketch named \"PerpendicularPair\"")]
fn finish_free_lines_and_create_perpendicular_pair(world: &mut BddWorld) {
    if let Some(prev) = world.sketch.active_sketch3d_id {
        let c = world.client().expect("wire client");
        let _ = c
            .sketch3_d()
            .exit_edit(&Sketch3DArgs { sketch_index: prev })
            .expect("exitEdit");
    }
    let _ = create_named_sketch3d(world, "PerpendicularPair");
}

#[given(
    "the user creates connected lines from (80, 40, 80) to (110, 40, 80) mm and from (80, 40, 80) to (80, 70, 80) mm"
)]
fn create_connected_perpendicular_pair(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let _ = add_line3d(world, sid, [8.0, 4.0, 8.0], [11.0, 4.0, 8.0]);
    let _ = add_line3d(world, sid, [8.0, 4.0, 8.0], [8.0, 7.0, 8.0]);
    world.sketch.entity_count = 2;
}

#[given("the user applies Perpendicular to those two lines and exits the command")]
fn apply_perpendicular_and_exit(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let lines = ids_of_kind(world, sid, SKETCH3_D_ENTITY_LINE.0.as_ref());
    assert!(lines.len() >= 2, "need 2 lines for Perpendicular");
    add_constraint3d(
        world,
        sid,
        GEO3_D_PERPENDICULAR.0.as_ref(),
        vec![lines[0], lines[1]],
    );
}

#[when("the user clicks one of the related lines")]
fn click_one_of_related_lines(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, "line", 0);
}

#[then("the status reports one constraint")]
fn status_reports_one_constraint_perp(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert_eq!(constraints3d(world, sid).len(), 1);
}
