// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 12-14 of `features/sketch/circle-tangent`: diameter editing, history, cancel, and F8 glyphs.
use super::*;
use oblikovati_model::sketch::PlanarConstraint;
use std::cell::Cell;

thread_local! {
    static BASELINE_EDGES: Cell<[[f64; 2]; 4]> = const { Cell::new([[0.0; 2]; 4]) };
}

fn capture_rect_edge_positions(world: &mut ApplicationWorld) -> [[f64; 2]; 4] {
    let geometry = world.edited_geometry();
    let edges = rect_edges(&geometry);
    [
        line_midpoint(&geometry, edges.top),
        line_midpoint(&geometry, edges.left),
        line_midpoint(&geometry, edges.bottom),
        line_midpoint(&geometry, edges.right),
    ]
}

fn place_circle_diameter_dimension(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let hit = circle_circumference_pixel(world);
    click_paired(world, hit);
    let geometry = world.edited_geometry();
    let circle = geometry.circles()[0];
    let center = geometry.point(circle.center).unwrap().position;
    let label = world.sketch_pixel_of([
        center[0] + circle.radius * 2.2,
        center[1] + circle.radius * 1.4,
    ]);
    click_paired(world, label);
    world.pump(Vec::new());
}

// Scenario 12
#[given("the circle is tangent to the top, left and bottom supports")]
fn circle_tangent_to_three_supports(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1);
    let circle_id = geometry.circles()[0].id;
    let tangents = geometry
        .constraints()
        .iter()
        .filter(|c| {
            matches!(
                c.relation,
                PlanarConstraint::LineTangent { curve, .. } if curve == circle_id
            )
        })
        .count();
    assert_eq!(tangents, 3, "expected 3 line-tangent constraints");
}

#[given("the top and left supports are unfixed")]
fn top_and_left_unfixed(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let edges = rect_edges(&geometry);
    let top_line = geometry.line(edges.top).unwrap();
    let left_line = geometry.line(edges.left).unwrap();
    let fixed_points: Vec<_> = geometry
        .constraints()
        .iter()
        .filter_map(|c| match c.relation {
            PlanarConstraint::Fix { point, .. } => Some(point),
            _ => None,
        })
        .collect();
    assert!(
        !top_line.endpoints.iter().all(|p| fixed_points.contains(p)),
        "top support should not be fixed"
    );
    assert!(
        !left_line.endpoints.iter().all(|p| fixed_points.contains(p)),
        "left support should not be fixed"
    );
    BASELINE_EDGES.set(capture_rect_edge_positions(world));
}

#[given("its baseline measured center is (0.000, 2.786, 36.797) mm")]
fn baseline_measured_center(world: &mut ApplicationWorld) {
    open_measure_select_circle(world);
    world.expect_measure("Center X 0.000 Y 2.786 Z 36.797 mm");
    world.click_text("Done");
    world.pump(Vec::new());
    world.expect_ready();
}

#[when("the user place its diameter dimension")]
fn user_places_diameter_dimension(world: &mut ApplicationWorld) {
    place_circle_diameter_dimension(world);
}

#[then("the dimension editor displays 8.5094283 mm")]
fn editor_displays_baseline_diameter(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Edit Dimension").is_some());
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("8.5094283"),
        "expected 8.5094283 mm in editor, got {text:?}"
    );
}

#[when("the user press 1, then 0, and then Return")]
fn press_one_zero_return(world: &mut ApplicationWorld) {
    world.type_text("10");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[then("the accepted annotation is 10")]
fn accepted_annotation_is_ten(world: &mut ApplicationWorld) {
    world.expect_annotation("10");
}

#[then("the circle grows while the rectangle top and left edges move")]
fn circle_grows_top_left_move(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles()[0];
    assert!(
        (circle.radius - 0.5).abs() < 1e-4,
        "radius {}",
        circle.radius
    );
    let [before_top, _, _, before_unfixed_side] = BASELINE_EDGES.get();
    let [after_top, _, _, after_unfixed_side] = capture_rect_edge_positions(world);
    assert!(
        (after_top[1] - before_top[1]).abs() > 1e-3,
        "expected top edge to move: {before_top:?} -> {after_top:?}"
    );
    assert!(
        (after_unfixed_side[0] - before_unfixed_side[0]).abs() > 1e-3,
        "expected unfixed side edge to move: {before_unfixed_side:?} -> {after_unfixed_side:?}"
    );
}

#[then("the bottom and right rectangle edges appear at their earlier screen positions")]
fn bottom_and_right_unchanged(world: &mut ApplicationWorld) {
    let [_, before_fixed_side, before_bottom, _] = BASELINE_EDGES.get();
    let [_, after_fixed_side, after_bottom, _] = capture_rect_edge_positions(world);
    assert!(
        (after_bottom[1] - before_bottom[1]).abs() < 1e-4,
        "bottom edge moved: {before_bottom:?} -> {after_bottom:?}"
    );
    assert!(
        (after_fixed_side[0] - before_fixed_side[0]).abs() < 1e-4,
        "fixed side edge moved: {before_fixed_side:?} -> {after_fixed_side:?}"
    );
}

#[when("the user press Escape once")]
fn press_escape_once(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("General Dimension still requests geometry to dimension")]
fn dimension_still_requests_geometry(world: &mut ApplicationWorld) {
    assert!(
        world.state().dimension_tool_active,
        "expected General Dimension to remain active"
    );
    world.expect_status("Dimension: select");
}

#[then("Measure reports diameter 10.000 mm and radius 5.000 mm")]
fn measure_reports_ten_mm(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 10.000 mm");
    world.expect_measure("Radius 5.000 mm");
}

#[then("the measured center is (0.000, 3.532, 36.797) mm")]
fn measured_center_after_edit(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 3.532 Z 36.797 mm");
}

#[then("the displayed Y coordinate differs from the baseline")]
fn y_coordinate_differs_from_baseline(world: &mut ApplicationWorld) {
    let center = world
        .edited_geometry()
        .point(world.edited_geometry().circles()[0].center)
        .unwrap()
        .position;
    assert!(
        (center[0] - 0.2786).abs() > 0.05,
        "expected global Y (sketch X) to differ from 2.786 mm, got {} mm",
        center[0] * 10.0
    );
}

// Scenario 13
#[given("the user creates a driving diameter dimension at the measured 8.5094283 mm")]
fn create_baseline_diameter_dimension(world: &mut ApplicationWorld) {
    BASELINE_EDGES.set(capture_rect_edge_positions(world));
    place_circle_diameter_dimension(world);
    editor_displays_baseline_diameter(world);
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    world.expect_annotation("8.509");
}

#[given("the user edits that dimension to 10 mm in this session and closes Measure")]
fn edit_dimension_to_ten_and_close_measure(world: &mut ApplicationWorld) {
    world.open_dimension_label("8.509");
    world.type_text("10");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.expect_annotation("10");
    open_measure_select_circle(world);
    world.expect_measure("Diameter 10.000 mm");
    world.click_text("Done");
    world.pump(Vec::new());
    world.expect_ready();
}

#[when("the user press Undo")]
fn user_presses_undo(world: &mut ApplicationWorld) {
    world.undo();
}

#[then("the retained diameter annotation reads 8.509")]
fn retained_annotation_reads_baseline(world: &mut ApplicationWorld) {
    world.expect_annotation("8.509");
}

#[then("the circle and rectangle return to the earlier visible layout")]
fn circle_and_rect_return_earlier(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let radius = geometry.circles()[0].radius;
    assert!(
        (radius - 0.425471415).abs() < 1e-4,
        "expected baseline radius, got {radius}"
    );
    let [before_top, before_left, before_bottom, before_right] = BASELINE_EDGES.get();
    let [after_top, after_left, after_bottom, after_right] = capture_rect_edge_positions(world);
    for (before, after) in [
        (before_top, after_top),
        (before_left, after_left),
        (before_bottom, after_bottom),
        (before_right, after_right),
    ] {
        assert!(
            (after[0] - before[0]).hypot(after[1] - before[1]) < 1e-4,
            "edge {before:?} != {after:?}"
        );
    }
}

#[when("the user press Redo")]
fn user_presses_redo(world: &mut ApplicationWorld) {
    world.redo();
}

#[then("the annotation reads 10 and the edited layout returns")]
fn annotation_ten_and_edited_layout(world: &mut ApplicationWorld) {
    world.expect_annotation("10");
    let radius = world.edited_geometry().circles()[0].radius;
    assert!(
        (radius - 0.5).abs() < 1e-4,
        "expected 5 mm radius, got {radius}"
    );
}

// Scenario 14
#[given("the tangent circle has a driving diameter dimension of 10 mm")]
fn has_driving_ten_mm_dimension(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 1);
    let radius = world.edited_geometry().circles()[0].radius;
    assert!(
        (radius - 0.5).abs() < 1e-4,
        "expected 5 mm radius, got {radius}"
    );
    world.expect_annotation("10");
    BASELINE_EDGES.set(capture_rect_edge_positions(world));
}

#[when("the user open the diameter dimension and enter 9")]
fn open_ten_mm_enter_nine(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let at = world.exact_run_center("10");
    click_paired(world, at);
    world.type_text("9");
}

#[when("the user press Escape without accepting")]
fn escape_without_accepting(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the visible circle and support layout stay at their prior size")]
fn circle_and_supports_stay_prior_size(world: &mut ApplicationWorld) {
    world.expect_annotation("10");
    let radius = world.edited_geometry().circles()[0].radius;
    assert!((radius - 0.5).abs() < 1e-4, "radius changed to {radius}");
    let [before_top, before_left, before_bottom, before_right] = BASELINE_EDGES.get();
    let [after_top, after_left, after_bottom, after_right] = capture_rect_edge_positions(world);
    for (before, after) in [
        (before_top, after_top),
        (before_left, after_left),
        (before_bottom, after_bottom),
        (before_right, after_right),
    ] {
        assert!(
            (after[0] - before[0]).hypot(after[1] - before[1]) < 1e-4,
            "edge {before:?} != {after:?}"
        );
    }
}

#[when("the user reopen the diameter dimension")]
fn reopen_diameter_dimension(world: &mut ApplicationWorld) {
    let at = world.exact_run_center("10");
    click_paired(world, at);
}

#[then("the stored expression is 10 mm")]
fn stored_expression_is_ten_mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("10mm"),
        "expected 10 mm in editor, got {text:?}"
    );
}

#[when("the user close the editor, exit General Dimension and press F8")]
fn close_editor_exit_and_press_f8(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[then("tangent glyphs are visible at the top, left and bottom supports")]
fn tangent_glyphs_visible_at_supports(world: &mut ApplicationWorld) {
    assert_eq!(tangent_mark_count(world), 3, "expected 3 tangent glyphs");
    world.expect_annotation("T");
}
