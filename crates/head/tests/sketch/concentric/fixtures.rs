// SPDX-License-Identifier: GPL-2.0-only
//! Shared Concentric helpers, slot-conflict (02), and redundant-constraint (08) scenarios.
use super::horizontal_fixtures::{open_fixture_with_sketch, sketch_pixel, synthetic_click};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_viewport::{ViewportEvent, ViewportInput};

pub(super) fn invoke_concentric(world: &mut ApplicationWorld) {
    let ribbon_has_concentric = world
        .window_text("##application-ribbon")
        .contains("Concentric");
    let pos = if ribbon_has_concentric {
        diagnostics::pointer_pixels(
            world
                .run_in_window("##application-ribbon", "Concentric")
                .center(),
        )
    } else {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        diagnostics::pointer_pixels(
            world
                .run_in_window("##ribbon-temporary-panel", "Concentric")
                .center(),
        )
    };
    synthetic_click(world, pos);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Concentric)
    );
}

pub(super) fn expect_concentric_first_prompt(world: &mut ApplicationWorld) {
    world.expect_status("Concentric: Select first arc, circle, or ellipse");
}

pub(super) fn expect_concentric_second_prompt(world: &mut ApplicationWorld) {
    world.expect_status("Concentric: Select second arc, circle, or ellipse");
}

pub(super) fn circle_edge_pixel(
    world: &mut ApplicationWorld,
    circle_id: SketchEntityId,
    angle: f64,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let circle = geometry.circle(circle_id).expect("expected sketch circle");
    let center = geometry.point(circle.center).unwrap().position;
    sketch_pixel(
        world,
        [
            center[0] + circle.radius * angle.cos(),
            center[1] + circle.radius * angle.sin(),
        ],
    )
}

pub(super) fn arc_midpoint_pixel(world: &mut ApplicationWorld, arc_id: SketchEntityId) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let arc = geometry.arc(arc_id).expect("expected sketch arc");
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    let end = geometry.point(arc.end).unwrap().position;
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    let r = (start[0] - center[0]).hypot(start[1] - center[1]);
    let sweep = if arc.counter_clockwise {
        (a1 - a0).rem_euclid(std::f64::consts::TAU)
    } else {
        -((a0 - a1).rem_euclid(std::f64::consts::TAU))
    };
    let mid = a0 + sweep * 0.5;
    sketch_pixel(
        world,
        [center[0] + r * mid.cos(), center[1] + r * mid.sin()],
    )
}

pub(super) fn ellipse_edge_pixel(
    world: &mut ApplicationWorld,
    ellipse_id: SketchEntityId,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let ellipse = geometry
        .ellipse(ellipse_id)
        .expect("expected sketch ellipse");
    let center = geometry.point(ellipse.center()).unwrap().position;
    let [u, v] = ellipse.major_axis();
    let [major_r, _] = ellipse.radii();
    sketch_pixel(world, [center[0] + u * major_r, center[1] + v * major_r])
}

pub(super) fn zoom_in_at(world: &mut ApplicationWorld, position: [i32; 2], notches: i32) {
    for _ in 0..notches {
        world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
            notches: 1,
            position,
        })]);
    }
    world.pump(Vec::new());
}

pub(super) fn concentric_glyph_count(world: &ApplicationWorld) -> usize {
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == 0 && run.text == "Con")
        .count()
}

pub(super) fn circle_center(geometry: &Sketch2D, circle_id: SketchEntityId) -> [f64; 2] {
    let circle = geometry.circle(circle_id).expect("expected sketch circle");
    geometry.point(circle.center).unwrap().position
}

pub(super) fn centers_coincident(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6
}

// concentric-02
#[given("`fixtures/cad/concentric/slot-conflict.opd` is open with Sketch1 being edited")]
fn open_slot_conflict(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/concentric/slot-conflict.opd");
}

#[given("the straight slot cap centers are dimensioned 10 mm apart")]
fn verify_slot_cap_dimension(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(geometry.arcs().len() >= 4, "expected two slot contours");
    let c0 = geometry.arcs()[0].center;
    let c1 = geometry.arcs()[1].center;
    let p0 = geometry.point(c0).unwrap().position;
    let p1 = geometry.point(c1).unwrap().position;
    assert!(((p0[0] - p1[0]).hypot(p0[1] - p1[1]) - 1.0).abs() < 1e-3);
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::Distance { points, .. } if points == [c0, c1] || points == [c1, c0]
    )));
}

#[given("a separate wide arc-slot contour is present")]
fn verify_wide_slot_present(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 4);
    assert_eq!(geometry.lines().len(), 4);
}

#[when("the user invoke Concentric and select the lower then upper straight-slot cap")]
fn concentric_select_slot_caps(world: &mut ApplicationWorld) {
    invoke_concentric(world);
    let geometry = world.edited_geometry();
    let first = geometry.arcs()[0].id;
    let second = geometry.arcs()[1].id;
    let p0 = arc_midpoint_pixel(world, first);
    let p1 = arc_midpoint_pixel(world, second);
    synthetic_click(world, p0);
    expect_concentric_second_prompt(world);
    synthetic_click(world, p1);
}

#[then("Create Constraint reports that adding the relation would over-constrain the sketch")]
fn expect_over_constrained_dialog(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().constraint_dialog.map(|d| d.kind),
        Some(oblikovati_gui::GuiConstraintDialogKind::OverConstrained)
    );
    world.expect_text("Create Constraint");
    world.expect_text("Adding this constraint will over-constrain the sketch");
}

#[then("Prompts and Cancel are available")]
fn expect_prompts_and_cancel(world: &mut ApplicationWorld) {
    world.expect_text("Prompts >>");
    world.expect_text("Cancel");
}

#[then("the dialog closes and the command requests the first arc, circle, or ellipse")]
fn dialog_closed_requests_first_curve(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(world.state().constraint_dialog.is_none());
    expect_concentric_first_prompt(world);
}

#[then("Ready returns with the visible contours unchanged")]
fn ready_returns_contours_unchanged(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let initial = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.arcs().len(), initial.arcs().len());
    assert_eq!(current.lines().len(), initial.lines().len());
    assert!(
        !current
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Concentric { .. }))
    );
}

// concentric-08 (shares unequal-related fixture with concentric-05)
#[given("`fixtures/cad/concentric/unequal-related.opd` is open with Sketch1 being edited")]
fn open_unequal_related(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/concentric/unequal-related.opd");
}

#[when("the user invoke Concentric and select the inner then outer circle edge")]
fn concentric_select_inner_then_outer(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 2);
    let inner = geometry.circles()[0].id;
    let outer = geometry.circles()[1].id;
    let center_px = sketch_pixel(world, circle_center(&geometry, inner));
    zoom_in_at(world, center_px, 8);
    invoke_concentric(world);
    let p_inner = circle_edge_pixel(world, inner, 0.0);
    let p_outer = circle_edge_pixel(world, outer, std::f64::consts::PI);
    synthetic_click(world, p_inner);
    expect_concentric_second_prompt(world);
    synthetic_click(world, p_outer);
}

#[then("Create Constraint reports that the sketch constraint already exists")]
fn expect_already_exists_dialog(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().constraint_dialog.map(|d| d.kind),
        Some(oblikovati_gui::GuiConstraintDialogKind::AlreadyExists)
    );
    world.expect_text("Create Constraint");
    world.expect_text("Sketch constraint already exists");
}

#[then("the dialog closes and Concentric requests its first arc, circle, or ellipse")]
fn dialog_closed_concentric_requests_first(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(world.state().constraint_dialog.is_none());
    expect_concentric_first_prompt(world);
}

#[then("Ready returns with the existing geometry visible")]
fn ready_returns_existing_geometry(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 2);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Concentric { .. }))
    );
}
