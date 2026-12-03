// SPDX-License-Identifier: GPL-2.0-only
//! Fixture loading, Fix rejection, and fixed-circle coincidence for `features/sketch/coincident`.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn open_coincident_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::scenario_root().join(relative);
    let name = source.file_name().expect("fixture file name").to_owned();
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("copy fixture {source:?}: {error}"));
    world.open_fixture(&path);
    world.pump(Vec::new());
    let center = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.starts_with("[DOF") || run.text == "Sketch1")
        .expect("expected Sketch1 browser row")
        .center();
    world.double_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.remember_sketch_baseline();
    world.record_initial_sketch();
}

pub(super) fn invoke_fix(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|run| run.text == "Fix") {
        world.click(super::super::ribbon_display::compact_panel_point(
            world,
            "Constrain",
        ));
        world.pump(Vec::new());
    }
    let pos = diagnostics::pointer_pixels(world.run("Fix").center());
    world.click(pos);
}

pub(super) fn free_standalone_points(
    geometry: &Sketch2D,
) -> Vec<oblikovati_model::sketch::SketchPoint2D> {
    let mut points: Vec<_> = geometry
        .points()
        .iter()
        .filter(|point| point.position != [0., 0.])
        .filter(|point| {
            !geometry
                .lines()
                .iter()
                .any(|line| line.endpoints.contains(&point.id))
                && !geometry
                    .circles()
                    .iter()
                    .any(|circle| circle.center == point.id)
                && !geometry.arcs().iter().any(|arc| {
                    arc.center == point.id || arc.start == point.id || arc.end == point.id
                })
        })
        .copied()
        .collect();
    points.sort_by(|a, b| a.position[0].total_cmp(&b.position[0]));
    points
}

#[given(
    regex = r"^`fixtures/cad/coincident/(overlap|overlap-related|points|oblique-separate|oblique-joined|circle-point)\.opd` is open with Sketch1 being edited$"
)]
fn open_named_coincident_fixture(world: &mut ApplicationWorld, fixture_name: String) {
    open_coincident_fixture(
        world,
        &format!("fixtures/cad/coincident/{fixture_name}.opd"),
    );
    if fixture_name == "oblique-joined" {
        super::coincident_segments::invoke_coincident(world);
        world.escape();
        world.pump(Vec::new());
        world.sketch_click([1100, 650]);
        world.key(ViewportPhysicalKey::F8, false);
        world.pump(Vec::new());
        let geometry = world.edited_geometry();
        let joint_id = geometry.lines()[0].endpoints[1];
        let joint = geometry.point(joint_id).expect("joint point").position;
        world.observed_view = Some(world.sketch_pixel_of(joint));
        world.record_initial_sketch();
    }
}

#[given("two separate free points appear in an upper-left and lower-right arrangement")]
#[given("the two separated points are not yet constrained")]
fn verify_two_free_points(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let points = free_standalone_points(&geometry);
    assert_eq!(
        points.len(),
        2,
        "expected two standalone points: {points:?}"
    );
    assert_eq!(geometry.geometric_constraints().count(), 0);
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.record_initial_sketch();
}

#[given("the two oblique segments have separate unconstrained endpoints")]
fn verify_oblique_separate(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    assert_eq!(geometry.geometric_constraints().count(), 0);
    world.record_initial_sketch();
}

#[given("the two oblique line endpoints share a Coincident relation")]
fn verify_oblique_joined(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|item| matches!(item.relation, PlanarConstraint::Coincident { .. })),
        "expected a Coincident relation in oblique-joined.opd"
    );
}

#[when("the user invoke Fix and select each point")]
fn fix_both_points(world: &mut ApplicationWorld) {
    let points = free_standalone_points(&world.edited_geometry());
    assert_eq!(points.len(), 2);
    invoke_fix(world);
    for point in points {
        let pixel = world.sketch_pixel_of(point.position);
        world.sketch_click(pixel);
    }
}

#[then("lock glyphs appear beside both points")]
fn lock_glyphs_appear(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let fixed_count = geometry
        .constraints()
        .iter()
        .filter(|item| matches!(item.relation, PlanarConstraint::Fix { .. }))
        .count();
    assert_eq!(fixed_count, 2, "expected two Fix constraints");
    world.expect_annotation("Fix");
}

#[when("the user exit Fix and invoke Coincident")]
fn exit_fix_and_invoke_coincident(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    super::coincident_segments::invoke_coincident(world);
}

#[when("the user select the first point followed by the second")]
fn select_both_fixed_points(world: &mut ApplicationWorld) {
    let before = world.observed_sketch.as_ref().expect("recorded sketch");
    let points = free_standalone_points(&before.geometry);
    assert_eq!(points.len(), 2);
    for point in points {
        let pixel = world.sketch_pixel_of(point.position);
        world.sketch_click(pixel);
    }
}

#[then("both points remain separate")]
fn both_points_remain_separate(world: &mut ApplicationWorld) {
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    let ids: Vec<_> = free_standalone_points(before)
        .into_iter()
        .map(|p| p.id)
        .collect();
    assert_eq!(ids.len(), 2);
    let current = world.edited_geometry();
    let p0 = current.point(ids[0]).expect("first point").position;
    let p1 = current.point(ids[1]).expect("second point").position;
    assert!((p0[0] - p1[0]).hypot(p0[1] - p1[1]) > 0.1);
}

#[when("the user click Cancel in the feedback window")]
fn cancel_feedback_window(world: &mut ApplicationWorld) {
    let cancel = world.run_in_window("Create Constraint", "Cancel").center();
    world.click(diagnostics::pointer_pixels(cancel));
    world.pump(Vec::new());
}

#[then("Coincident returns to its first-selection prompt")]
fn coincident_returns_to_first_prompt(world: &mut ApplicationWorld) {
    world.expect_status("Coincident: Select first curve or point");
    assert!(!world.state().sketch_at_ready);
}

#[then("Ready returns and the separate points remain")]
fn ready_returns_with_separate_points(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    both_points_remain_separate(world);
}

#[given("the user applies Fix to the circle")]
fn apply_fix_to_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().first().copied().expect("fixture circle");
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    let rim = [center[0] + circle.radius, center[1]];
    invoke_fix(world);
    let pixel = world.sketch_pixel_of(rim);
    world.sketch_click(pixel);
    world.escape();
    world.pump(Vec::new());
    world.record_initial_sketch();
}

#[given("the circle is fixed and its center is a separate selectable point")]
fn verify_fixed_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|item| matches!(item.relation, PlanarConstraint::FixCircle { .. })),
        "expected FixCircle constraint"
    );
}

#[given("one free sketch point is away from that center")]
fn verify_free_point_away_from_center(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let free = free_standalone_points(&geometry);
    assert_eq!(free.len(), 1, "expected one free point");
    let circle = geometry.circles()[0];
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    assert!((free[0].position[0] - center[0]).hypot(free[0].position[1] - center[1]) > 0.1);
}

#[when("the user invoke Coincident and select the free point")]
fn invoke_coincident_select_free_point(world: &mut ApplicationWorld) {
    let free = free_standalone_points(&world.edited_geometry());
    assert_eq!(free.len(), 1);
    super::coincident_segments::invoke_coincident(world);
    let pixel = world.sketch_pixel_of(free[0].position);
    world.sketch_click(pixel);
}

#[when("the user select the fixed circle center")]
fn select_fixed_circle_center(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let center = geometry
        .point(geometry.circles()[0].center)
        .expect("circle center")
        .position;
    let pixel = world.sketch_pixel_of(center);
    world.sketch_click(pixel);
}

#[then("the free point moves onto the center")]
#[then("the free point returns to the fixed circle center")]
fn free_point_at_circle_center(world: &mut ApplicationWorld) {
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    let free_id = free_standalone_points(before)[0].id;
    let current = world.edited_geometry();
    let circle = current.circles()[0];
    let center = current
        .point(circle.center)
        .expect("circle center")
        .position;
    let free = current.point(free_id).expect("free point").position;
    assert!(
        (free[0] - center[0]).hypot(free[1] - center[1]) < 1e-6,
        "expected free point {free:?} at circle center {center:?}"
    );
}

#[then("the first-selection prompt remains in the recorded state")]
fn first_selection_or_ready(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_at_ready
            || world.status_shows("Coincident: Select first curve or point"),
        "unexpected status after Escape: {:?}",
        world.status_text()
    );
}

#[then("the free point returns to its earlier position")]
fn free_point_returns_to_earlier_position(world: &mut ApplicationWorld) {
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    let initial = free_standalone_points(before)[0];
    let current = world.edited_geometry();
    let now = current.point(initial.id).expect("free point").position;
    assert!(
        (now[0] - initial.position[0]).hypot(now[1] - initial.position[1]) < 1e-6,
        "expected free point {now:?} at initial {:?}",
        initial.position
    );
}
