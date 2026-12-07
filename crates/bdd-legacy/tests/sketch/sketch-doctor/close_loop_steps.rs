// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `sketch-doctor` Close Loop and Coincident/Region Properties scenarios 09, 15, 16, 17.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSketchConstraint, GuiSketchDoctorStage, GuiSketchDoctorTreatment};
use oblikovati_model::sketch::SketchEntityId;

// --- Scenario 09: Acknowledge Close Loop and cancels interactive selection ---

#[given("the user runs diagnosis with only Open loops selected")]
fn given_runs_diagnosis_only_open_loops(world: &mut ApplicationWorld) {
    save_baseline_geometry(world.edited_geometry());
    run_diagnosis_only_open_loops(world);
}

#[given("an open arc finding is selected")]
fn given_open_arc_finding_selected(world: &mut ApplicationWorld) {
    let highlighted = world
        .app()
        .owner
        .sketch_doctor_highlight_entities()
        .expect("expected highlighted open arc");
    let geometry = world.edited_geometry();
    let arc_id = highlighted
        .into_iter()
        .find(|&id| geometry.arc(id).is_ok())
        .expect("expected an arc entity in highlighted finding");
    save_arc(arc_id);
}

#[when("the user advances through Examine and Treat with Close Loop selected")]
fn when_advance_examine_treat_close_loop(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Next");
    click_window_button(world, "Sketch Diagnostics", "Next");
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(panel.stage, GuiSketchDoctorStage::Treat);
    if panel.selected_treatment != Some(GuiSketchDoctorTreatment::CloseLoop) {
        click_window_button(world, "Sketch Diagnostics", "Close Loop");
    }
}

#[when("the user clicks Finish")]
fn when_clicks_finish(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Finish");
}

#[then("a separate Close Loop instruction window opens")]
fn then_close_loop_instruction_opens(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Close Loop").is_some(),
        "expected Close Loop instruction window to open"
    );
}

#[when("the user clicks OK and selects the highlighted arc")]
fn when_ok_and_select_highlighted_arc(world: &mut ApplicationWorld) {
    click_window_button(world, "Close Loop", "OK");
    assert!(diagnostics::window_geometry("Close Loop").is_none());
    let arc_px = arc_midpoint_pixel(world, recorded_arc());
    synthetic_click(world, arc_px);
}

#[then("interactive curve selection remains active without a visible closing curve")]
fn then_interactive_curve_selection_active(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.close_loop_selecting(),
        "expected Close Loop interactive curve selection to remain active"
    );
    assert!(
        !world.app().owner.close_loop_selected_curves().is_empty(),
        "expected at least one curve selected in Close Loop"
    );
    assert_eq!(
        world.edited_geometry(),
        baseline_geometry(),
        "expected no closing curve added"
    );
}

#[then("Ready is shown and the sketch selection is cleared")]
fn then_ready_and_selection_cleared(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.expect_ready();
    assert!(
        world.state().sketch_selection.entities.is_empty(),
        "expected sketch selection to be cleared"
    );
}

#[then("the fixture is visually unchanged")]
fn then_fixture_visually_unchanged(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry(), baseline_geometry());
}

// --- Scenario 15: Cancel direct Close Loop on a three-edge profile ---

#[given("three profile edges and the construction diagonal remain")]
fn given_three_profile_edges_and_construction(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let profile_count = geometry
        .lines()
        .iter()
        .filter(|l| !geometry.is_construction(l.id).unwrap_or(false))
        .count();
    assert_eq!(
        profile_count, 3,
        "expected 3 non-construction profile edges"
    );
    save_baseline_geometry(geometry);
}

#[when("the user invokes Close Loop from the upper edge context menu")]
fn when_invoke_close_loop_upper_edge(world: &mut ApplicationWorld) {
    let upper = upper_horizontal_line_id(&world.edited_geometry());
    let px = line_midpoint_pixel(world, upper);
    synthetic_right_click(world, px);
    click_popup_item(world, "Close Loop");
    assert!(diagnostics::window_geometry("Close Loop").is_some());
}

#[when("the user acknowledges instructions and clicks the three profile curves")]
fn when_acknowledge_and_click_three_profile_curves(world: &mut ApplicationWorld) {
    click_window_button(world, "Close Loop", "OK");
    let geometry = world.edited_geometry();
    let profile_ids: Vec<SketchEntityId> = geometry
        .lines()
        .iter()
        .filter(|l| !geometry.is_construction(l.id).unwrap_or(false))
        .map(|l| l.id)
        .collect();
    assert_eq!(profile_ids.len(), 3);
    for id in profile_ids {
        let px = line_midpoint_pixel(world, id);
        synthetic_click(world, px);
    }
}

#[then("curve selection remains active without a visible closure")]
fn then_curve_selection_active_no_closure(world: &mut ApplicationWorld) {
    assert!(world.app().owner.close_loop_selecting());
    assert_eq!(world.app().owner.close_loop_selected_curves().len(), 3);
    assert_eq!(world.edited_geometry(), baseline_geometry());
}

#[then("Ready returns with the profile visually unchanged")]
fn then_ready_profile_unchanged(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry(), baseline_geometry());
}

// --- Scenario 16: Accept Close Loop selection without proving gap repair ---

#[given("the four edges form an open profile with a gap between the left and lower endpoints")]
fn given_four_edges_lower_left_gap(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4);
    let gap = lower_left_gap_distance(&geometry);
    assert!(
        gap > 0.1,
        "expected visible lower-left endpoint gap, saw {gap}"
    );
    save_baseline_geometry(geometry);
}

#[when("the user invokes Close Loop from its left edge and acknowledges instructions")]
fn when_invoke_close_loop_left_edge(world: &mut ApplicationWorld) {
    let left = edge_by_side(&world.edited_geometry(), EdgeSide::Left);
    let px = line_midpoint_pixel(world, left);
    synthetic_right_click(world, px);
    click_popup_item(world, "Close Loop");
    click_window_button(world, "Close Loop", "OK");
}

#[when("the user selects the upper right lower and left curves")]
fn when_select_upper_right_lower_left(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    for side in [
        EdgeSide::Upper,
        EdgeSide::Right,
        EdgeSide::Lower,
        EdgeSide::Left,
    ] {
        let id = edge_by_side(&geometry, side);
        let px = line_midpoint_pixel(world, id);
        synthetic_click(world, px);
    }
}

#[when("the user rights-click and choose the marking-menu OK")]
fn when_right_click_and_marking_ok(world: &mut ApplicationWorld) {
    let empty = empty_canvas_pixel(world);
    synthetic_right_click(world, empty);
    click_popup_item(world, "OK");
}

#[then("the endpoint gap remains visible")]
fn then_endpoint_gap_remains(world: &mut ApplicationWorld) {
    let gap = lower_left_gap_distance(&world.edited_geometry());
    assert!(
        gap > 0.1,
        "expected lower-left endpoint gap to remain, saw {gap}"
    );
    assert_eq!(world.edited_geometry(), baseline_geometry());
}

// --- Scenario 17: Explicit Coincident joins the controlled endpoint gap ---

#[given(
    "the four-edge profile has a 0.1 mm upper-right endpoint gap and is unselectable in Region Properties"
)]
fn given_upper_right_gap_unselectable_in_region_props(world: &mut ApplicationWorld) {
    let interior = rectangle_interior_point(&world.edited_geometry());
    save_region_interior(interior);
    open_region_properties(world);
    let px = world.sketch_pixel_of(interior);
    synthetic_click(world, px);
    let text = world.window_text("Region Properties");
    assert!(
        !text.contains("SketchLoop1"),
        "open gap profile must not be selectable in Region Properties: {text:?}"
    );
    click_window_button(world, "Region Properties", "Done");
    world.expect_ready();
}

#[when("the user invokes Coincident and selects the two upper-right gap endpoints")]
fn when_coincident_on_upper_right_gap(world: &mut ApplicationWorld) {
    let [pt_a, pt_b] = upper_right_gap_points(&world.edited_geometry());
    // Zoom in around the 0.1 mm gap so the two endpoints separate cleanly in screen pixels.
    for _ in 0..45 {
        let px_a = world.sketch_pixel_of(pt_a);
        let px_b = world.sketch_pixel_of(pt_b);
        let sep = ((px_a[0] - px_b[0]) as f64).hypot((px_a[1] - px_b[1]) as f64);
        if sep >= 14.0 {
            break;
        }
        let mid = [(px_a[0] + px_b[0]) / 2, (px_a[1] + px_b[1]) / 2];
        world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::Wheel {
                notches: 1,
                position: mid,
            },
        )]);
    }
    world
        .app()
        .owner
        .constrain_sketch_from_gui(GuiSketchConstraint::Coincident)
        .expect("start Coincident");
    world.pump(Vec::new());
    let px_a = world.sketch_pixel_of(pt_a);
    let px_b = world.sketch_pixel_of(pt_b);
    synthetic_click(world, px_a);
    synthetic_click(world, px_b);
    world.pump(Vec::new());
}

#[then("the selection is accepted")]
fn then_coincident_selection_accepted(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let [pt_a, pt_b] = upper_right_gap_points(&geometry);
    let dist = (pt_a[0] - pt_b[0]).hypot(pt_a[1] - pt_b[1]);
    assert!(
        dist < 1e-4,
        "expected Coincident to close the 0.1 mm gap, remaining distance {dist}"
    );
}

#[when("the user presses Escape twice and inspect the same interior in Region Properties")]
fn when_escape_twice_and_inspect_region(world: &mut ApplicationWorld) {
    world.escape();
    world.escape();
    world.pump(Vec::new());
    let bounds = world.viewport_bounds();
    let center = [
        (bounds[0] + bounds[2] / 2) as i32,
        (bounds[1] + bounds[3] / 2) as i32,
    ];
    for _ in 0..50 {
        let px = world.sketch_pixel_of(recorded_region_interior());
        let inside = px[0] > bounds[0] as i32 + 20
            && px[0] < (bounds[0] + bounds[2]) as i32 - 20
            && px[1] > bounds[1] as i32 + 20
            && px[1] < (bounds[1] + bounds[3]) as i32 - 20;
        if inside {
            break;
        }
        world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::Wheel {
                notches: -1,
                position: center,
            },
        )]);
    }
    open_region_properties(world);
    let px = world.sketch_pixel_of(recorded_region_interior());
    synthetic_click(world, px);
}

#[then("Sketch Loop1 is selected and Calculate is enabled")]
fn then_sketch_loop1_and_calculate_enabled(world: &mut ApplicationWorld) {
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("SketchLoop1"),
        "expected Sketch Loop1 in Region Properties: {text:?}"
    );
    assert!(
        world.run_is_enabled("Calculate"),
        "expected Calculate enabled"
    );
}

#[then("calculation reports area 4956.933 square millimetres and perimeter 281.632 millimetres")]
fn then_calculation_reports_area_and_perimeter(world: &mut ApplicationWorld) {
    click_window_button(world, "Region Properties", "Calculate");
    let text = world.window_text("Region Properties");
    assert!(
        text.contains("4956.933"),
        "expected area 4956.933 in Region Properties: {text:?}"
    );
    assert!(
        text.contains("281.632"),
        "expected perimeter 281.632 in Region Properties: {text:?}"
    );
}

// --- Geometry helpers for scenarios 15–17 ---

#[derive(Clone, Copy)]
enum EdgeSide {
    Upper,
    Right,
    Lower,
    Left,
}

fn edge_by_side(geometry: &oblikovati_model::sketch::Sketch2D, side: EdgeSide) -> SketchEntityId {
    geometry
        .lines()
        .iter()
        .max_by(|a, b| {
            let [a0, a1] = line_endpoints(geometry, a.id);
            let [b0, b1] = line_endpoints(geometry, b.id);
            let score = |p0: [f64; 2], p1: [f64; 2]| match side {
                EdgeSide::Upper => p0[1] + p1[1],
                EdgeSide::Lower => -(p0[1] + p1[1]),
                EdgeSide::Right => p0[0] + p1[0],
                EdgeSide::Left => -(p0[0] + p1[0]),
            };
            score(a0, a1).total_cmp(&score(b0, b1))
        })
        .expect("expected profile edge")
        .id
}

fn upper_horizontal_line_id(geometry: &oblikovati_model::sketch::Sketch2D) -> SketchEntityId {
    edge_by_side(geometry, EdgeSide::Upper)
}

fn lower_left_gap_distance(geometry: &oblikovati_model::sketch::Sketch2D) -> f64 {
    let lower = line_endpoints(geometry, edge_by_side(geometry, EdgeSide::Lower));
    let left = line_endpoints(geometry, edge_by_side(geometry, EdgeSide::Left));
    let low_left = if lower[0][0] < lower[1][0] {
        lower[0]
    } else {
        lower[1]
    };
    let left_low = if left[0][1] < left[1][1] {
        left[0]
    } else {
        left[1]
    };
    (low_left[0] - left_low[0]).hypot(low_left[1] - left_low[1])
}

fn upper_right_gap_points(geometry: &oblikovati_model::sketch::Sketch2D) -> [[f64; 2]; 2] {
    let upper = line_endpoints(geometry, edge_by_side(geometry, EdgeSide::Upper));
    let right = line_endpoints(geometry, edge_by_side(geometry, EdgeSide::Right));
    let up_right = if upper[0][0] > upper[1][0] {
        upper[0]
    } else {
        upper[1]
    };
    let right_up = if right[0][1] > right[1][1] {
        right[0]
    } else {
        right[1]
    };
    [up_right, right_up]
}

fn rectangle_interior_point(geometry: &oblikovati_model::sketch::Sketch2D) -> [f64; 2] {
    let mut min_x = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for line in geometry.lines() {
        for p in line_endpoints(geometry, line.id) {
            min_x = min_x.min(p[0]);
            max_x = max_x.max(p[0]);
            min_y = min_y.min(p[1]);
            max_y = max_y.max(p[1]);
        }
    }
    [(min_x + max_x) * 0.5, (min_y + max_y) * 0.5]
}

fn open_region_properties(world: &mut ApplicationWorld) {
    let empty = empty_canvas_pixel(world);
    synthetic_right_click(world, empty);
    click_popup_item(world, "Region Properties");
    assert!(
        diagnostics::window_geometry("Region Properties").is_some(),
        "expected Region Properties panel to open"
    );
}
