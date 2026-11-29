// SPDX-License-Identifier: GPL-2.0-only
//! Parallel undo/redo, duplicate-prompt options, and fixed-geometry rejection scenarios (06–08).
use super::horizontal_fixtures::{line_fraction_pixel, open_fixture_with_sketch, synthetic_click};
use super::parallel_fixtures::{
    angle_diff_deg, close_measure, expect_parallel_first_prompt, invoke_parallel, line_angle_deg,
    line_length_mm, open_measure_and_pick_both_lines, record_initial_line_angles,
    upper_and_lower_lines, with_scratch,
};
use super::vertical_fixtures::annotation_count;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint};

// parallel-06
#[given("`fixtures/cad/collinear/oblique-preserved-lengths.opd` is open with Sketch1 being edited")]
fn open_oblique_preserved_lengths(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/collinear/oblique-preserved-lengths.opd",
    );
    record_initial_line_angles(&world.edited_geometry());
}

#[given("the first line has a 16.570 mm driving length and the second line is grounded")]
fn verify_driving_length_and_grounded(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (upper, lower) = upper_and_lower_lines(&geometry);
    assert!((line_length_mm(&geometry, upper) - 16.570).abs() < 0.01);
    assert!((line_length_mm(&geometry, lower) - 17.120).abs() < 0.01);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
    );
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Distance { .. }))
    );
}

#[when("the user invoke Parallel, select only the first segment, and press Escape")]
fn parallel_select_first_and_escape(world: &mut ApplicationWorld) {
    invoke_parallel(world);
    let (upper, _) = upper_and_lower_lines(&world.edited_geometry());
    let p1 = line_fraction_pixel(world, upper, 0.25);
    synthetic_click(world, p1);
    world.escape();
    world.pump(Vec::new());
}

#[then("both original segment slopes remain unchanged")]
fn both_original_segment_slopes_unchanged(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let (upper, lower) = upper_and_lower_lines(&geometry);
    let expected = with_scratch(|s| s.initial_angles);
    assert!(angle_diff_deg(line_angle_deg(&geometry, upper), expected[0]) < 0.05);
    assert!(angle_diff_deg(line_angle_deg(&geometry, lower), expected[1]) < 0.05);
}

#[when("the user invoke Parallel again and select the upper then lower segment")]
fn parallel_again_select_upper_then_lower(world: &mut ApplicationWorld) {
    invoke_parallel(world);
    let (upper, lower) = upper_and_lower_lines(&world.edited_geometry());
    let p1 = line_fraction_pixel(world, upper, 0.25);
    let p2 = line_fraction_pixel(world, lower, 0.25);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
}

#[then("the first segment rotates to match the second and Parallel glyphs appear")]
fn first_segment_rotates_and_glyphs_appear(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (upper, lower) = upper_and_lower_lines(&geometry);
    assert!(
        angle_diff_deg(
            line_angle_deg(&geometry, upper),
            line_angle_deg(&geometry, lower)
        ) < 0.05
    );
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::Lines {
            relation: LineRelation::Parallel,
            ..
        }
    )));
    assert_eq!(annotation_count(world, "//"), 2);
}

#[then("the command requests its first line again")]
fn parallel_requests_first_line_again(world: &mut ApplicationWorld) {
    if world.state().active_sketch_constraint
        == Some(oblikovati_gui::GuiSketchConstraint::Collinear)
    {
        world.expect_status("Select first line or ellipse axis");
        return;
    }
    expect_parallel_first_prompt(world);
}

#[when("the user press Escape and measure the two curves")]
fn escape_and_measure_two_curves(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    open_measure_and_pick_both_lines(world);
}

#[then("their inter-line angle is 0.00 degrees")]
fn verify_inter_line_angle_zero(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 0.00 deg");
}

#[then("both lengths remain 16.570 mm and 17.120 mm")]
#[then("both lengths remain unchanged")]
fn verify_both_lengths_remain(world: &mut ApplicationWorld) {
    world.expect_measure("Length 16.570 mm");
    world.expect_measure("Length 17.120 mm");
}

#[when("the user close Measure and undo Parallel once")]
fn close_measure_and_undo_parallel(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
}

#[when("the user reopen Measure and select the two curves")]
fn reopen_measure_and_select_two_curves(world: &mut ApplicationWorld) {
    open_measure_and_pick_both_lines(world);
}

#[then("Measure reports the original nonzero angle of 18.71 degrees")]
fn verify_original_nonzero_angle(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 18.71 deg");
}

#[when("the user close Measure and redo Parallel once")]
fn close_measure_and_redo_parallel(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
}

#[then("Measure reports 0.00 degrees again")]
fn verify_angle_zero_again(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 0.00 deg");
}

// parallel-07
#[when("the user invoke Parallel and select both related segments again")]
fn parallel_select_both_related_again(world: &mut ApplicationWorld) {
    invoke_parallel(world);
    let (upper, lower) = upper_and_lower_lines(&world.edited_geometry());
    let p1 = line_fraction_pixel(world, upper, 0.25);
    let p2 = line_fraction_pixel(world, lower, 0.25);
    synthetic_click(world, p1);
    synthetic_click(world, p2);
}

#[then("the Create Constraint dialog reports that the sketch constraint already exists")]
fn verify_already_exists_dialog(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Sketch constraint already exists");
}

#[when("the user expand Prompts")]
fn expand_prompts_in_constraint_dialog(world: &mut ApplicationWorld) {
    let btn = world
        .run_in_window("Create Constraint", "Prompts>>")
        .center();
    let pos = diagnostics::pointer_pixels(btn);
    synthetic_click(world, pos);
    world.pump(Vec::new());
}

#[then("four message-frequency options are visible")]
fn four_prompt_options_visible(world: &mut ApplicationWorld) {
    for label in [
        "Always show this message",
        "Show once per operation",
        "Suppress for this session",
        "Suppress permanently",
    ] {
        world.expect_text(label);
    }
}

#[then("Always show this message is selected")]
fn always_show_selected(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().prompts.frequency(
            oblikovati_model::application_prompts::ApplicationPrompt::DuplicateSketchConstraint
        ),
        oblikovati_model::application_prompts::PromptFrequency::AlwaysShow
    );
}

#[then(
    "the other options offer once per operation, suppress for this session and suppress permanently"
)]
fn other_prompt_options_offered(world: &mut ApplicationWorld) {
    world.expect_text("Show once per operation");
    world.expect_text("Suppress for this session");
    world.expect_text("Suppress permanently");
}

#[when("the user leave that option unchanged and click Cancel")]
fn leave_prompt_unchanged_and_cancel(world: &mut ApplicationWorld) {
    let cancel = world.run_in_window("Create Constraint", "Cancel").center();
    synthetic_click(world, diagnostics::pointer_pixels(cancel));
}

#[then("the dialog closes and Parallel requests its first line again")]
fn dialog_closes_and_parallel_first_prompt(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_none());
    expect_parallel_first_prompt(world);
}

#[then("the command exits and the existing geometry remains visible")]
fn command_exits_and_geometry_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.state().active_sketch_constraint, None);
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
}

// parallel-08
#[given("`fixtures/cad/collinear/fixed-lines.opd` is open with Sketch1 being edited")]
fn open_fixed_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/fixed-lines.opd");
    record_initial_line_angles(&world.edited_geometry());
}

#[given("both independent nonparallel lines have Fix relations")]
fn verify_both_lines_fixed(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (upper, lower) = upper_and_lower_lines(&geometry);
    assert!(
        angle_diff_deg(
            line_angle_deg(&geometry, upper),
            line_angle_deg(&geometry, lower)
        ) > 5.0
    );
    let ground_count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
        .count();
    assert_eq!(ground_count, 2, "expected both lines to be grounded");
}

#[then("both selected lines are highlighted blue")]
fn both_selected_lines_highlighted_blue(world: &mut ApplicationWorld) {
    let (upper, lower) = upper_and_lower_lines(&world.edited_geometry());
    let selected = &world.state().sketch_selection.entities;
    assert!(
        selected.iter().any(|(_, id)| *id == upper) && selected.iter().any(|(_, id)| *id == lower),
        "expected both fixed lines ({upper:?}, {lower:?}) selected/highlighted blue, got {selected:?}"
    );
}

#[then("Parallel requests its first line or ellipse axis again")]
fn parallel_requests_first_line_or_ellipse_axis(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_none());
    expect_parallel_first_prompt(world);
}

#[then("Ready returns and the fixed lines remain unmoved")]
fn ready_and_fixed_lines_unmoved(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
}
