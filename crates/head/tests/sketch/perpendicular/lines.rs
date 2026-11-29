// SPDX-License-Identifier: GPL-2.0-only
//! Perpendicular measurement, over-constraint conflict, undo/redo, and fixed-line scenarios (05–07).
use super::horizontal_fixtures::{line_fraction_pixel, synthetic_click};
use super::perpendicular_fixtures::{
    close_measure, committed_geometry, invoke_parallel, invoke_perpendicular, line_length_mm,
    line_unit_dir, lines_angle_deg, lines_are_parallel, lines_are_perpendicular, open_measure,
    record_committed_geometry, select_both_lines_in_measure,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint, SketchEntityId};

// perpendicular-05
#[given("the two lines have a retained Perpendicular relation")]
fn verify_retained_perpendicular_relation(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    assert!(geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Lines {
                relation: LineRelation::Perpendicular,
                ..
            }
        )
    }));
}

#[when("the user move Measure aside and select both curves")]
fn move_measure_aside_and_select_both(world: &mut ApplicationWorld) {
    open_measure(world);
    select_both_lines_in_measure(world);
}

#[then("Measure reports an angle of 90.00 degrees and minimum distance of 48.240 mm")]
fn measure_reports_90_and_48_240(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 90.00 deg");
    world.expect_measure("Minimum distance 48.240 mm");
}

#[then("their lengths are 16.570 mm and 17.120 mm")]
fn measure_reports_16_570_and_17_120(world: &mut ApplicationWorld) {
    world.expect_measure("Length 16.570 mm");
    world.expect_measure("Length 17.120 mm");
}

// perpendicular-06
#[given("the first line has a 16.570 mm driving length and the second line is grounded")]
fn verify_preserved_lengths_and_ground(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    let len0 = line_length_mm(&geometry, geometry.lines()[0].id);
    let len1 = line_length_mm(&geometry, geometry.lines()[1].id);
    assert!(
        (len0 - 16.570).abs() < 1e-2,
        "expected 16.570 mm, got {len0}"
    );
    assert!(
        (len1 - 17.120).abs() < 1e-2,
        "expected 17.120 mm, got {len1}"
    );
    let second = geometry.lines()[1];
    assert!(geometry.constraints().iter().any(|c| {
        matches!(&c.relation, PlanarConstraint::Ground { points }
            if second.endpoints.iter().all(|ep| points.iter().any(|p| p.id == *ep)))
    }));
}

#[given("the user applies Parallel to the upper then lower line and exits the command")]
fn apply_parallel_and_exit(world: &mut ApplicationWorld) {
    invoke_parallel(world);
    let lines: Vec<SketchEntityId> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    let upper = line_fraction_pixel(world, lines[0], 0.35);
    let lower = line_fraction_pixel(world, lines[1], 0.65);
    synthetic_click(world, upper);
    synthetic_click(world, lower);
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert!(lines_are_parallel(&geometry, lines[0], lines[1]));
}

#[when("the user invoke Perpendicular and select both segments")]
fn invoke_perpendicular_select_both_segments(world: &mut ApplicationWorld) {
    invoke_perpendicular(world);
    let lines: Vec<SketchEntityId> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    let first = line_fraction_pixel(world, lines[0], 0.35);
    let second = line_fraction_pixel(world, lines[1], 0.65);
    synthetic_click(world, first);
    synthetic_click(world, second);
}

#[then("Create Constraint reports that the sketch would be over-constrained")]
fn create_constraint_reports_over_constrained(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Adding this constraint will over-constrain the sketch");
}

#[when("the user click Cancel and press Escape")]
fn click_cancel_and_press_escape(world: &mut ApplicationWorld) {
    let cancel = world.run_in_window("Create Constraint", "Cancel").center();
    synthetic_click(world, diagnostics::pointer_pixels(cancel));
    world.escape();
    world.pump(Vec::new());
}

#[then("the parallel geometry remains visible")]
fn parallel_geometry_remains_visible(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let lines = geometry.lines();
    assert!(lines_are_parallel(&geometry, lines[0].id, lines[1].id));
}

#[when("the user undo the preceding Parallel transaction")]
fn undo_preceding_parallel(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[then("both independent segment slopes return")]
fn independent_segment_slopes_return(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let lines = geometry.lines();
    let angle = lines_angle_deg(&geometry, lines[0].id, lines[1].id);
    assert!(
        (angle - 18.71).abs() < 0.05,
        "expected ~18.71 deg after undoing Parallel, got {angle:.2}"
    );
}

#[when("the user invoke Perpendicular, select the first then second segment and press Escape")]
fn invoke_perpendicular_select_segments_and_escape(world: &mut ApplicationWorld) {
    invoke_perpendicular_select_both_segments(world);
    world.escape();
    world.pump(Vec::new());
}

#[then("the relation commits and both lengths remain 16.570 mm and 17.120 mm")]
fn relation_commits_and_lengths_remain(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let lines = geometry.lines();
    assert!(lines_are_perpendicular(&geometry, lines[0].id, lines[1].id));
    let len0 = line_length_mm(&geometry, lines[0].id);
    let len1 = line_length_mm(&geometry, lines[1].id);
    assert!(
        (len0 - 16.570).abs() < 1e-2,
        "expected 16.570 mm, got {len0}"
    );
    assert!(
        (len1 - 17.120).abs() < 1e-2,
        "expected 17.120 mm, got {len1}"
    );
    record_committed_geometry(geometry);
}

#[when("the user open Measure and select both curves")]
#[when("the user reopen Measure and select both curves")]
fn open_measure_select_both(world: &mut ApplicationWorld) {
    open_measure(world);
    select_both_lines_in_measure(world);
}

#[when("the user close Measure and undo Perpendicular once")]
fn close_measure_and_undo_perpendicular(world: &mut ApplicationWorld) {
    close_measure(world);
    world.undo();
    world.pump(Vec::new());
}

#[then("the angle is 18.71 degrees")]
fn measure_angle_18_71(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 18.71 deg");
}

#[then("both lengths remain unchanged")]
fn measure_both_lengths_unchanged(world: &mut ApplicationWorld) {
    world.expect_measure("Length 16.570 mm");
    world.expect_measure("Length 17.120 mm");
}

#[when("the user close Measure and redo Perpendicular once")]
fn close_measure_and_redo_perpendicular(world: &mut ApplicationWorld) {
    close_measure(world);
    world.redo();
    world.pump(Vec::new());
}

#[then("the angle is 90.00 degrees and the committed placement returns")]
fn measure_90_and_committed_placement_returns(world: &mut ApplicationWorld) {
    world.expect_measure("Angle 90.00 deg");
    let current = world.edited_geometry();
    let committed = committed_geometry();
    assert!(current.same_recipe(&committed));
}

// perpendicular-07
#[given("both independent nonperpendicular lines have Fix relations")]
fn verify_both_lines_have_fix(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    assert!(!lines_are_perpendicular(
        &geometry,
        geometry.lines()[0].id,
        geometry.lines()[1].id
    ));
    for line in geometry.lines() {
        for ep in line.endpoints {
            let fixed = geometry.constraints().iter().any(|c| match &c.relation {
                PlanarConstraint::Fix { point, .. } => *point == ep,
                PlanarConstraint::Ground { points } => points.iter().any(|p| p.id == ep),
                _ => false,
            });
            assert!(fixed, "expected endpoint {ep:?} to be fixed/grounded");
        }
    }
}

#[when("the user invoke Perpendicular and select their visible interiors")]
fn invoke_perpendicular_select_visible_interiors(world: &mut ApplicationWorld) {
    invoke_perpendicular_select_both_segments(world);
}

#[then("both selected lines are highlighted blue")]
fn both_selected_lines_highlighted_blue(world: &mut ApplicationWorld) {
    let lines: Vec<SketchEntityId> = world
        .edited_geometry()
        .lines()
        .iter()
        .map(|l| l.id)
        .collect();
    let selected: Vec<SketchEntityId> = world
        .state()
        .sketch_selection
        .entities
        .iter()
        .map(|(_, entity)| *entity)
        .collect();
    assert_eq!(selected.len(), 2);
    for id in lines {
        assert!(
            selected.contains(&id),
            "expected line {id:?} highlighted blue"
        );
    }
}

#[then("Perpendicular requests its first line or ellipse axis again")]
fn perpendicular_requests_first_line_or_ellipse_axis(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_none());
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Perpendicular)
    );
    world.expect_status("Perpendicular: Select first line or ellipse axis");
}

#[then("Ready returns and both lines remain in place")]
fn ready_returns_and_both_lines_remain(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    for line in before.lines() {
        let old_dir = line_unit_dir(before, line.id);
        let new_dir = line_unit_dir(&current, line.id);
        assert!(
            (old_dir[0] - new_dir[0]).abs() < 1e-6 && (old_dir[1] - new_dir[1]).abs() < 1e-6,
            "expected line {:?} to remain in place",
            line.id
        );
    }
}
