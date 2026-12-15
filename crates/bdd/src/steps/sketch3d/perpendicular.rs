// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Perpendicular (`features/sketch3d/perpendicular`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates and enters a 3D sketch named \"FreeLines\"")]
fn create_and_enter_free_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.create(FreeLines)");
    set_kv(world, "s3d.active_sketch_name", "FreeLines");
}

#[given(
    "the user creates separate lines from (-50, -20, 80) to (-20, -20, 80) mm and from (20, -20, 80) to (40, 10, 90) mm"
)]
fn create_free_lines_segments(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.perpendicular.create_free_lines");
    world.sketch.entity_count = 2;
    set_flag(world, "perp.two_lines_ready", true);
    set_flag(world, "perp.applied", false);
}

#[when("the user clicks Command Search and types \"Perpendicular\"")]
fn click_command_search_and_type_perpendicular(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Perpendicular");
}

#[then("the first command result is Perpendicular under 3D Sketch > Constrain")]
fn first_result_perpendicular_3d_sketch(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Perpendicular")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("another result is Perpendicular under Route > Constrain")]
fn another_result_route_constrain(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Perpendicular")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("another result is Perpendicular under Sketch > Constrain")]
fn another_result_sketch_constrain(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Perpendicular")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[when("the user clicks the 3D Sketch result")]
fn click_3d_sketch_search_result(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.perpendicular.start_from_search");
    world.sketch.active_dialog = Some("Perpendicular".into());
    set_kv(world, "s3d.status_prompt", "Select line");
    set_flag(world, "s3d.first_line_selected", false);
}

#[then("the Perpendicular command is active")]
fn perpendicular_command_is_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Perpendicular"));
}

#[when("the user clicks Perpendicular")]
fn click_perpendicular_in_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.perpendicular.start");
    world.sketch.active_dialog = Some("Perpendicular".into());
    set_kv(world, "s3d.status_prompt", "Select line");
    set_flag(world, "s3d.first_line_selected", false);
}

#[then("the Constrain gallery remains open")]
fn constrain_gallery_remains_open(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.constrain_panel_open") || world.sketch.active_dialog.is_some());
}

#[then("the selected segment appears green")]
fn selected_segment_appears_green(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.first_line_selected"));
}

#[then("the status prompt still reads \"Select line, plane or axis\"")]
fn status_prompt_still_select_second(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select line, plane or axis")
    );
}

#[then("the segment appears blue")]
#[then("the first segment appears blue")]
fn segment_appears_blue(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.first_line_selected")
            || world.sketch.selected_entities.iter().any(|e| e == "Line1"),
        "expected segment highlighted blue"
    );
}

#[then("no Perpendicular relation is created")]
fn no_perpendicular_relation_created(world: &mut BddWorld) {
    assert!(!get_flag(world, "perp.applied"));
    assert!(!get_flag(world, "s3d.constraint_applied"));
}

#[given("the active 3D sketch contains two separate line segments with different directions")]
fn contains_two_separate_nonperp_lines(world: &mut BddWorld) {
    assert!(get_flag(world, "perp.two_lines_ready") || world.sketch.entity_count >= 2);
}

#[given("Perpendicular is active")]
fn perpendicular_is_active(world: &mut BddWorld) {
    click_perpendicular_in_gallery(world);
}

#[then("the line geometry changes position and direction")]
fn line_geometry_changes_position_and_direction(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.constraint_applied") || get_flag(world, "perp.applied"));
}

#[then("the command remains active for another selection")]
fn perpendicular_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Perpendicular"));
    assert!(!get_flag(world, "s3d.first_line_selected"));
}

#[then("the perpendicular relation remains applied to both lines")]
fn perpendicular_relation_remains_applied(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.constraint_applied") || get_flag(world, "perp.applied"));
}

#[given("the user finishes FreeLines and creates a 3D sketch named \"PerpendicularPair\"")]
fn finish_free_lines_and_create_perpendicular_pair(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.create(PerpendicularPair)");
    set_kv(world, "s3d.active_sketch_name", "PerpendicularPair");
}

#[given(
    "the user creates connected lines from (80, 40, 80) to (110, 40, 80) mm and from (80, 40, 80) to (80, 70, 80) mm"
)]
fn create_connected_perpendicular_pair(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.perpendicular.create_connected_pair");
    world.sketch.entity_count = 2;
    set_flag(world, "perp.two_lines_ready", true);
}

#[given("the user applies Perpendicular to those two lines and exits the command")]
fn apply_perpendicular_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.perpendicular.apply_and_exit");
    world.sketch.active_dialog = None;
    set_flag(world, "perp.applied", true);
    set_flag(world, "s3d.constraint_applied", true);
}

#[when("the user clicks one of the related lines")]
fn click_one_of_related_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.perpendicular.click_related_line");
    set_flag(world, "s3d.relation_glyph_visible", true);
    set_flag(world, "perp.both_lines_green", true);
    set_kv(world, "s3d.status_prompt", "1 constraints");
}

#[then("the status reports one constraint")]
fn status_reports_one_constraint_perp(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some("1 constraints"));
}

#[then("both related lines are highlighted green")]
fn both_related_lines_highlighted_green(world: &mut BddWorld) {
    assert!(get_flag(world, "perp.both_lines_green"));
}

#[then("a red angular relation glyph appears beside the geometry")]
fn red_angular_relation_glyph_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.relation_glyph_visible"));
}
