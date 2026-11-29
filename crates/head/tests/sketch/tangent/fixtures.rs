// SPDX-License-Identifier: GPL-2.0-only
//! Shared Tangent helpers and midpoint-line, fixed-conflict, and concentric-arc scenarios.
use super::horizontal_fixtures::{
    last_geometry, line_fraction_pixel, open_fixture_with_sketch, set_last_geometry, sketch_pixel,
    synthetic_click,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn invoke_tangent(world: &mut ApplicationWorld) {
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    let ribbon_has_tangent = world
        .window_text("##application-ribbon")
        .contains("Tangent");
    let pos = if ribbon_has_tangent {
        diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Tangent")
                .center(),
        )
    } else {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        diagnostics::pointer_pixels(
            world
                .run_in_window("##ribbon-temporary-panel", "Tangent")
                .center(),
        )
    };
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    synthetic_click(world, pos);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Tangent)
    );
}

pub(super) fn circle_boundary_pixel(
    world: &mut ApplicationWorld,
    circle_id: SketchEntityId,
    angle: f64,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let circle = geometry.circle(circle_id).expect("expected sketch circle");
    let center = geometry.point(circle.center).unwrap().position;
    let at = [
        center[0] + circle.radius * angle.cos(),
        center[1] + circle.radius * angle.sin(),
    ];
    sketch_pixel(world, at)
}

pub(super) fn arc_midpoint_pixel(world: &mut ApplicationWorld, arc_id: SketchEntityId) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let arc = geometry.arc(arc_id).expect("expected sketch arc");
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let end = geometry.point(arc.end).unwrap().position;
    let from = (start[1] - center[1]).atan2(start[0] - center[0]);
    let to = (end[1] - center[1]).atan2(end[0] - center[0]);
    let turn = if arc.counter_clockwise {
        (to - from).rem_euclid(std::f64::consts::TAU)
    } else {
        -(from - to).rem_euclid(std::f64::consts::TAU)
    };
    let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
    let mid = from + turn * 0.5;
    sketch_pixel(
        world,
        [
            center[0] + radius * mid.cos(),
            center[1] + radius * mid.sin(),
        ],
    )
}

pub(super) fn open_measure(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure panel to be open"
    );
}

pub(super) fn close_measure(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_none(),
        "expected Measure panel to be closed"
    );
}

fn segment_circle_gap(
    geometry: &Sketch2D,
    line_id: SketchEntityId,
    circle_id: SketchEntityId,
) -> f64 {
    let line = geometry.line(line_id).unwrap();
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let circle = geometry.circle(circle_id).unwrap();
    let c = geometry.point(circle.center).unwrap().position;
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    let t = (((c[0] - a[0]) * dx + (c[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    let nearest = [a[0] + dx * t, a[1] + dy * t];
    ((nearest[0] - c[0]).hypot(nearest[1] - c[1]) - circle.radius).abs()
}

fn arc_radius(geometry: &Sketch2D, arc_id: SketchEntityId) -> f64 {
    let arc = geometry.arc(arc_id).unwrap();
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    (start[0] - center[0]).hypot(start[1] - center[1])
}

// tangent-01
#[given(
    "a writable copy of `fixtures/cad/tangent/midpoint-line-oblique.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_midpoint_line_oblique(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/tangent/midpoint-line-oblique.opd");
}

#[given(
    "the line has a fixed midpoint and driving 10 mm length, and the circle center and radius are constrained"
)]
fn verify_midpoint_line_and_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
    assert_eq!(geometry.circles().len(), 1);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Midpoint { .. }))
    );
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Radius { .. }))
    );
}

#[when("the user invokes Tangent and select the line then circle")]
fn tangent_select_line_then_circle(world: &mut ApplicationWorld) {
    invoke_tangent(world);
    let geometry = world.edited_geometry();
    let line_id = geometry.lines()[0].id;
    let circle_id = geometry.circles()[0].id;
    let line_px = line_fraction_pixel(world, line_id, 0.25);
    let circle_px = circle_boundary_pixel(world, circle_id, 0.0);
    synthetic_click(world, line_px);
    synthetic_click(world, circle_px);
}

#[then("the line moves and a Tangent glyph appears")]
fn line_moves_with_tangent_glyph(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let line_id = current.lines()[0].id;
    let before_a = before
        .point(before.line(line_id).unwrap().endpoints[0])
        .unwrap()
        .position;
    let after_a = current
        .point(current.line(line_id).unwrap().endpoints[0])
        .unwrap()
        .position;
    assert!(
        (after_a[0] - before_a[0]).hypot(after_a[1] - before_a[1]) > 1e-4,
        "expected line to move: before={before_a:?}, after={after_a:?}"
    );
    assert!(
        current
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineTangent { .. }))
    );
    set_last_geometry(current);
    world.expect_annotation("T");
}

#[then("the command requests its first curve again")]
#[then("Tangent requests its first curve again")]
#[then("Tangent requests the first curve again")]
fn tangent_requests_first_curve(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Tangent)
    );
    world.expect_status("Tangent: Select first curve");
}

#[then("the finite segment does not visibly meet the circle")]
fn finite_segment_does_not_meet_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let gap = segment_circle_gap(&geometry, geometry.lines()[0].id, geometry.circles()[0].id);
    assert!(
        gap > 0.05,
        "expected finite segment to remain separated from circle boundary, got gap {gap}"
    );
}

#[when("the user presses Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    world.undo();
    world.pump(Vec::new());
}

#[then("the earlier line position returns")]
fn earlier_line_position_returns(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let line_id = current.lines()[0].id;
    for ep in current.line(line_id).unwrap().endpoints {
        let a = before.point(ep).unwrap().position;
        let b = current.point(ep).unwrap().position;
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-5);
    }
}

#[then("the constrained line position returns")]
fn constrained_line_position_returns(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let current = world.edited_geometry();
    let accepted = last_geometry();
    let line_id = current.lines()[0].id;
    for ep in current.line(line_id).unwrap().endpoints {
        let a = accepted.point(ep).unwrap().position;
        let b = current.point(ep).unwrap().position;
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-5);
    }
}

// tangent-11
#[given(
    "a writable copy of `fixtures/cad/tangent/grounded-circle-incompatible.opd` is open with Sketch1 being edited"
)]
fn open_grounded_circle_incompatible(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/tangent/grounded-circle-incompatible.opd",
    );
}

#[given(
    "the lower line endpoints and circle center are fixed and the circle radius is driven at 3.6 mm"
)]
fn verify_grounded_circle_and_fixed_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
    assert_eq!(geometry.circles().len(), 1);
    assert!((geometry.circles()[0].radius - 0.36).abs() < 1e-4);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
    );
}

#[given("the line and circle are in incompatible positions")]
fn verify_incompatible_positions(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let gap = segment_circle_gap(&geometry, geometry.lines()[0].id, geometry.circles()[0].id);
    assert!(gap > 0.05, "expected incompatible gap, got {gap}");
}

#[when("the user displays constraints for the circle")]
fn display_constraints_for_circle(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[then("a lock glyph is visible on the circle")]
fn lock_glyph_visible_on_circle(world: &mut ApplicationWorld) {
    world.expect_annotation("Fix");
}

#[then("Create Constraint reports Cannot constrain or dimension reference or fixed geometry")]
fn create_constraint_reports_fixed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Cannot constrain or dimension reference or fixed geometry");
}

#[then("both selected objects are highlighted blue")]
fn both_selected_objects_highlighted_blue(world: &mut ApplicationWorld) {
    let selected = world.state().sketch_selection.entities;
    let geometry = world.edited_geometry();
    let line_id = geometry.lines()[0].id;
    let circle_id = geometry.circles()[0].id;
    assert!(
        selected.iter().any(|(_, id)| *id == line_id),
        "expected line to remain selected/highlighted blue: {selected:?}"
    );
    assert!(
        selected.iter().any(|(_, id)| *id == circle_id),
        "expected circle to remain selected/highlighted blue: {selected:?}"
    );
}

#[then("Ready returns with both fixed objects in their preceding placement")]
fn ready_returns_both_fixed_unchanged(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
}

// tangent-13
#[given(
    "a writable copy of `fixtures/cad/tangent/concentric-arc-line-candidate.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_concentric_arc_line(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/tangent/concentric-arc-line-candidate.opd",
    );
}

#[given(
    "the upper arc retains Concentric to the outer circle whose center and radius are constrained"
)]
fn verify_concentric_arc(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 1);
    assert_eq!(geometry.circles().len(), 1);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Concentric { .. }))
    );
}

#[given("the lower line is fixed at both endpoints")]
fn verify_lower_line_fixed(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line = geometry.lines()[0];
    for ep in line.endpoints {
        assert!(
            geometry
                .constraints()
                .iter()
                .any(|c| matches!(c.relation, PlanarConstraint::Fix { point, .. } if point == ep))
        );
    }
}

#[when("the user invokes Tangent and select that arc then the fixed lower line")]
fn tangent_select_arc_then_line(world: &mut ApplicationWorld) {
    invoke_tangent(world);
    let geometry = world.edited_geometry();
    let arc_id = geometry.arcs()[0].id;
    let line_id = geometry.lines()[0].id;
    let arc_px = arc_midpoint_pixel(world, arc_id);
    let line_px = line_fraction_pixel(world, line_id, 0.5);
    synthetic_click(world, arc_px);
    synthetic_click(world, line_px);
}

#[then("the arc expands around its visible center and Tangent glyphs appear")]
fn arc_expands_with_tangent_glyph(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let arc_id = current.arcs()[0].id;
    let before_r = arc_radius(before, arc_id);
    let after_r = arc_radius(&current, arc_id);
    assert!(
        after_r > before_r + 0.05,
        "expected arc to expand: before={before_r}, after={after_r}"
    );
    let before_c = before
        .point(before.arc(arc_id).unwrap().center)
        .unwrap()
        .position;
    let after_c = current
        .point(current.arc(arc_id).unwrap().center)
        .unwrap()
        .position;
    assert!((before_c[0] - after_c[0]).hypot(before_c[1] - after_c[1]) < 1e-5);
    world.expect_annotation("T");
}

#[then("the line stays in place and the command requests its first curve again")]
fn line_stays_and_first_curve_requested(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let line = current.lines()[0];
    for ep in line.endpoints {
        let a = before.point(ep).unwrap().position;
        let b = current.point(ep).unwrap().position;
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-5);
    }
    tangent_requests_first_curve(world);
}

#[then("the displayed finite arc and line do not visibly meet")]
fn finite_arc_and_line_do_not_meet(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let arc = geometry.arcs()[0];
    let line = geometry.lines()[0];
    let y_line = geometry.point(line.endpoints[0]).unwrap().position[1];
    let y_start = geometry.point(arc.start).unwrap().position[1];
    let y_end = geometry.point(arc.end).unwrap().position[1];
    assert!(
        y_start > y_line + 0.05 && y_end > y_line + 0.05,
        "expected upper arc endpoints above lower line: y_start={y_start}, y_end={y_end}, y_line={y_line}"
    );
}

#[when("the user presses Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    world.undo();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
    world.redo();
    world.pump(Vec::new());
}

#[then("the smaller and accepted larger arc states return in turn")]
fn smaller_and_larger_arc_return(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    let redone = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let arc_id = redone.arcs()[0].id;
    let r_before = arc_radius(before, arc_id);
    let r_undone = arc_radius(&undone, arc_id);
    let r_redone = arc_radius(&redone, arc_id);
    assert!((r_undone - r_before).abs() < 1e-5);
    assert!(r_redone > r_before + 0.05);
}
