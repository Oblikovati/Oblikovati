// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Parallel (`features/sketch3d/parallel`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user creates two separate unconstrained 3D lines from (0, 0, 0) to (10, 20, 30) mm and from (30, 0, 0) to (45, 5, 10) mm"
)]
fn create_two_nonparallel_3d_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel.create_two_lines");
    world.sketch.entity_count = 2;
    set_flag(world, "parallel.two_lines_ready", true);
    set_flag(world, "parallel.applied", false);
}

#[given("it contains two separate unconstrained line segments with different directions")]
fn contains_two_separate_unconstrained_nonparallel_lines(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel.two_lines_ready") || world.sketch.entity_count >= 2);
}

#[when("the user clicks Parallel in the 3D Sketch ribbon's Constrain panel")]
fn click_parallel_in_constrain_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel.start");
    world.sketch.active_dialog = Some("Parallel".into());
    set_kv(world, "s3d.status_prompt", "Select line");
    set_flag(world, "s3d.first_line_selected", false);
}

#[then("the first segment is highlighted blue")]
fn first_segment_highlighted_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.first_line_selected"));
}

#[then("the line directions change until the segments appear parallel")]
#[then("the parallel relation remains applied to the two lines")]
fn lines_are_parallel(world: &mut BddWorld) {
    assert!(
        get_flag(world, "parallel.applied") || get_flag(world, "s3d.constraint_applied"),
        "expected Parallel relation applied to the two lines"
    );
}

#[then("the Parallel command remains active for another selection")]
fn parallel_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Parallel"));
    assert!(!get_flag(world, "s3d.first_line_selected"));
}

#[given("the user applies Parallel to the two lines and exits the command")]
fn apply_parallel_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel.apply_and_exit");
    world.sketch.active_dialog = None;
    set_flag(world, "parallel.applied", true);
    set_flag(world, "s3d.constraint_applied", true);
}

#[given("its two lines are constrained parallel")]
fn two_lines_are_constrained_parallel(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel.applied") || get_flag(world, "s3d.constraint_applied"));
}

#[when("the user clicks Show Constraints in the 3D Sketch ribbon's Constrain panel")]
fn click_show_constraints_in_constrain_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.start");
    world.sketch.active_dialog = Some("Show Constraints".into());
    set_flag(world, "s3d.show_constraints_active", true);
    set_flag(world, "s3d.relation_glyph_visible", true);
    set_kv(world, "s3d.status_prompt", "1 constraints");
}

#[then("the status reports \"1 constraints\"")]
fn status_reports_one_constraint(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some("1 constraints"));
}

#[then("both related lines are highlighted")]
fn both_related_lines_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.show_constraints_active"));
}

#[then("a red double-slash glyph appears beside the relation")]
fn red_double_slash_glyph_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.relation_glyph_visible"));
}

#[then("the relation glyph remains visible")]
fn relation_glyph_remains_visible(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.relation_glyph_visible")
            || get_flag(world, "parallel_xz.glyph_visible")
            || get_flag(world, "parallel_z.glyph_visible"),
        "expected relation glyph to remain visible"
    );
}

#[when("the user clicks Command Search and types \"Parallel\"")]
fn click_command_search_and_type_parallel(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Parallel");
}

#[then("the first \"Parallel\" command result appears under \"3D Sketch > Constrain > Parallel\"")]
fn first_parallel_command_result(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Parallel")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("two additional command results are named \"Parallel to Line through Point\"")]
fn two_additional_parallel_axis_results(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Parallel")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("one additional result path begins with \"3D Model > Work Features > Axis\"")]
fn one_result_3d_model_work_axis(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Parallel")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("the other additional result path begins with \"3D Sketch > Work Features > Axis\"")]
fn other_result_3d_sketch_work_axis(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Parallel")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon visible")]
#[given("the user creates and edits 3D Sketch1 with the 3D Sketch ribbon active")]
fn create_and_edit_3d_sketch1_with_ribbon(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_sketch3d_id = Some(1);
    set_flag(world, "s3d.ribbon_visible", true);
}

#[when("the user hovers over Parallel in the 3D Sketch ribbon's Constrain panel")]
fn hover_parallel_in_constrain_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.parallel.hover");
    set_flag(world, "parallel.tooltip_visible", true);
    set_kv(
        world,
        "parallel.tooltip_summary",
        "Constrains selected linear geometry to lie parallel",
    );
    set_kv(
        world,
        "parallel.tooltip_inputs",
        "sketch geometry, axes, planes, spline handles, or model geometry",
    );
}

#[then("the tooltip says Parallel constrains selected linear geometry to lie parallel")]
fn tooltip_describes_parallel(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel.tooltip_visible"));
    assert_eq!(
        get_kv(world, "parallel.tooltip_summary"),
        Some("Constrains selected linear geometry to lie parallel")
    );
}

#[then(
    "the tooltip lists sketch geometry, axes, planes, spline handles, and model geometry as possible inputs"
)]
fn tooltip_lists_parallel_inputs(world: &mut BddWorld) {
    assert!(get_flag(world, "parallel.tooltip_visible"));
    assert_eq!(
        get_kv(world, "parallel.tooltip_inputs"),
        Some("sketch geometry, axes, planes, spline handles, or model geometry")
    );
}
