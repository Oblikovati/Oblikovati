// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/centerline`: scenarios 01–04 (conversion, creation, reverse, history).
use super::super::ApplicationWorld;
use cucumber::{given, then, when};

#[path = "dimension.rs"]
mod dimension;
#[path = "helpers.rs"]
mod helpers;
#[path = "measure.rs"]
mod measure;
#[path = "region_menu.rs"]
mod region_menu;
#[path = "selection.rs"]
mod selection;

use helpers::*;

// Fixture openings
#[given("`fixtures/cad/centerline/parallel-reference-lines.opd` is open with Sketch1 being edited")]
fn open_parallel_reference_lines(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/centerline/parallel-reference-lines.opd",
        false,
    );
}

#[given("`fixtures/cad/centerline/saved-diameter-8mm.opd` is open with Sketch1 being edited")]
fn open_saved_diameter_8mm(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/centerline/saved-diameter-8mm.opd",
        false,
    );
}

#[given("`fixtures/cad/centerline/diameter-placement-d27.opd` is open with Sketch1 being edited")]
fn open_diameter_placement_d27(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/centerline/diameter-placement-d27.opd",
        false,
    );
}

#[given("`fixtures/cad/centerline/retained-diameter-d27.opd` is open with Sketch1 being edited")]
fn open_retained_diameter_d27(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/centerline/retained-diameter-d27.opd",
        false,
    );
}

#[given(
    "a writable copy of `fixtures/cad/centerline/scaling-candidate.opd` is open with Sketch1 being edited"
)]
fn open_scaling_candidate_writable(world: &mut ApplicationWorld) {
    open_sketch_fixture(world, "fixtures/cad/centerline/scaling-candidate.opd", true);
}

#[given("`fixtures/cad/centerline/rectangle-region-20dof.opd` is open with Sketch1 being edited")]
fn open_rectangle_region_20dof(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/centerline/rectangle-region-20dof.opd",
        false,
    );
}

#[given("`fixtures/cad/centerline/rectangle-region.opd` is open with Sketch1 being edited")]
fn open_rectangle_region(world: &mut ApplicationWorld) {
    open_sketch_fixture(world, "fixtures/cad/centerline/rectangle-region.opd", false);
}

#[given(
    "`fixtures/cad/centerline/saved-diameter-fixed-circle-candidate.opd` is open with Sketch1 being edited"
)]
fn open_saved_diameter_fixed_circle(world: &mut ApplicationWorld) {
    open_sketch_fixture(
        world,
        "fixtures/cad/centerline/saved-diameter-fixed-circle-candidate.opd",
        false,
    );
}

// centerline-01
#[given("the upper regular line is selected")]
fn upper_regular_line_selected(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    expect_line_centerline(world, upper, false);
    world.text_creation_baseline = Some(world.edited_geometry());
    select_line(world, upper, 0.5);
}

#[when("the user apply Centerline and clear selection")]
fn apply_centerline_and_clear(world: &mut ApplicationWorld) {
    click_ribbon_centerline(world);
    clear_selection(world);
}

#[then("the line uses a long-short dashed appearance")]
#[then("the converted line has a long-short dashed appearance")]
fn upper_line_is_centerline(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    expect_line_centerline(world, upper, true);
}

#[then("its endpoints appear unchanged")]
fn upper_line_endpoints_unchanged(world: &mut ApplicationWorld) {
    let before = world
        .text_creation_baseline
        .clone()
        .expect("expected baseline geometry");
    let upper = upper_line_id(world);
    let after = world.edited_geometry();
    let [a0, b0] = line_endpoints(&before, upper);
    let [a1, b1] = line_endpoints(&after, upper);
    assert!(
        (a0[0] - a1[0]).hypot(a0[1] - a1[1]) < 1e-6 && (b0[0] - b1[0]).hypot(b0[1] - b1[1]) < 1e-6,
        "expected endpoints unchanged: before=({a0:?}, {b0:?}), after=({a1:?}, {b1:?})"
    );
}

// centerline-02
#[given("Centerline is off and no geometry is selected")]
fn centerline_off_and_no_selection(world: &mut ApplicationWorld) {
    fit_view(world);
    assert!(selected_picks(world).is_empty());
    assert!(!world.state().sketch_formats.centerline);
}

#[when("the user enable Centerline and create a line")]
fn enable_centerline_and_create_line(world: &mut ApplicationWorld) {
    click_ribbon_centerline(world);
    assert!(world.state().sketch_formats.centerline);
    world.escape();
    world.pump(Vec::new());
    for _ in 0..3 {
        let line_btn = super::super::diagnostics::pointer_pixels(world.run("Line").center());
        synthetic_click(world, line_btn);
        if world.state().sketch_tool_keyboard {
            break;
        }
    }
    assert!(
        world.state().sketch_tool_keyboard,
        "expected Line tool to become active"
    );
    let start = world.sketch_pixel_of([0.2, 0.25]);
    let end = world.sketch_pixel_of([-0.2, -0.25]);
    synthetic_click(world, start);
    synthetic_click(world, end);
    world.escape();
    world.pump(Vec::new());
    assert!(
        !world.edited_geometry().lines().is_empty(),
        "expected centerline line to be created"
    );
}

#[then("the new line uses centerline geometry")]
fn new_line_uses_centerline(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line = geometry.lines().last().expect("expected created line");
    expect_line_centerline(world, line.id, true);
}

// centerline-03
#[given("the upper centerline referenced by d0 is selected")]
fn upper_centerline_d0_selected(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    expect_line_centerline(world, upper, true);
    world.expect_annotation("\u{2300}8");
    select_line(world, upper, 0.5);
}

#[when("the user toggle Centerline and clear selection")]
fn toggle_centerline_and_clear(world: &mut ApplicationWorld) {
    click_ribbon_centerline(world);
    clear_selection(world);
}

#[then("the line returns to a regular geometry appearance")]
fn line_returns_to_regular(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    expect_line_centerline(world, upper, false);
}

#[then("an existing diameter-style dimension retains its annotation")]
fn existing_diameter_dimension_retains_annotation(world: &mut ApplicationWorld) {
    world.expect_annotation("\u{2300}8");
}

// centerline-04
#[given("the user converts the upper line to Centerline in this edit session")]
fn convert_upper_line_to_centerline(world: &mut ApplicationWorld) {
    let upper = upper_line_id(world);
    expect_line_centerline(world, upper, false);
    select_line(world, upper, 0.5);
    click_ribbon_centerline(world);
    expect_line_centerline(world, upper, true);
}

#[when("the user undo and redo it")]
fn undo_and_redo_conversion(world: &mut ApplicationWorld) {
    if super::points_import::is_active_points_import() {
        super::points_import::undo_and_redo_import(world);
        return;
    }
    if !world.state().sketch_block_names.is_empty() {
        super::create_block::undo_and_redo_block(world);
        return;
    }
    let upper = upper_line_id(world);
    world.undo();
    world.pump(Vec::new());
    let after_undo = world.edited_geometry().is_centerline(upper).unwrap();
    world.redo();
    world.pump(Vec::new());
    let after_redo = world.edited_geometry().is_centerline(upper).unwrap();
    world.observed_counts = vec![usize::from(after_undo), usize::from(after_redo)];
}

#[then("the prior and centerline states are restored respectively")]
fn prior_and_centerline_states_restored(world: &mut ApplicationWorld) {
    assert_eq!(world.observed_counts, vec![0, 1]);
    let upper = upper_line_id(world);
    expect_line_centerline(world, upper, true);
}
