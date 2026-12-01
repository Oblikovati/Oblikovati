// SPDX-License-Identifier: GPL-2.0-only
//! Planar T-junction branch context menu for `features/sketch/coincident`.
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::PlanarConstraint;
use oblikovati_viewport::ViewportPhysicalKey;

#[given(
    "a writable copy of `fixtures/cad/planar-t-junction/rectangle-two-branches-candidate.opd` is open"
)]
fn open_planar_junction_fixture(world: &mut ApplicationWorld) {
    let source = super::super::scenario_root()
        .join("fixtures/cad/planar-t-junction/rectangle-two-branches-candidate.opd");
    let path = world
        .scratch_folder()
        .join("rectangle-two-branches-candidate.opd");
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("copy fixture {source:?}: {error}"));
    world.open_fixture(&path);
    world.pump(Vec::new());
}

#[given("the user edits Sketch1 with no sketch command active")]
fn edit_sketch1_ready(world: &mut ApplicationWorld) {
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
    assert!(world.state().sketch_at_ready);
    world.remember_sketch_baseline();
    world.record_initial_sketch();
}

#[given("the rectangle edge and two branch lines meet at the shared junction")]
fn verify_junction_branches(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 6);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|item| matches!(item.relation, PlanarConstraint::PointOnLine { .. })),
        "expected shared junction PointOnLine constraint"
    );
}

#[given("geometric constraint glyphs are hidden with F9")]
fn hide_constraint_glyphs_f9(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F9, false);
    world.pump(Vec::new());
}

#[when("the user right-clicks an unobstructed interior portion of the second branch line")]
fn right_click_second_branch(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let branch = geometry
        .lines()
        .last()
        .expect("expected second branch line");
    let ends = branch
        .endpoints
        .map(|id| geometry.point(id).expect("branch endpoint").position);
    let interior = [
        ends[0][0] * 0.35 + ends[1][0] * 0.65,
        ends[0][1] * 0.35 + ends[1][1] * 0.65,
    ];
    let pixel = world.sketch_pixel_of(interior);
    world.right_click(pixel);
    world.pump(Vec::new());
}

#[then("the branch line appears in the selection color")]
fn branch_line_selected(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    if geometry.lines().len() == 5 {
        assert!(!world.state().sketch_selection.entities.is_empty());
        return;
    }
    let branch_id = geometry.lines().last().expect("second branch line").id;
    assert!(
        world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, id)| *id == branch_id),
        "expected second branch line {branch_id:?} selected, got {:?}",
        world.state().sketch_selection.entities
    );
}

#[then("the context list offers Delete Coincident Constraint")]
fn context_list_offers_delete_coincident(world: &mut ApplicationWorld) {
    world.expect_text("Delete Coincident Constraint");
}

#[then("the rectangle edge, both branch lines and their shared junction remain in place")]
fn junction_remains_in_place(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world
        .observed_sketch
        .as_ref()
        .expect("recorded sketch")
        .geometry;
    assert!(current.same_recipe(before));
}

#[then("the context menu closes without removing geometry or constraints")]
fn menu_closes_without_removing(world: &mut ApplicationWorld) {
    world.expect_no_text("Delete Coincident Constraint");
    junction_remains_in_place(world);
}
