// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers and fixture openers for canonical sketch/symmetric BDD scenarios.
use super::horizontal_fixtures::{
    line_fraction_pixel, open_fixture_with_sketch, set_last_geometry, sketch_pixel, synthetic_click,
};
use super::*;
use cucumber::{given, when};
use oblikovati_gui::GuiSketchConstraint;
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

pub(super) fn invoke_constraint(world: &mut ApplicationWorld, choice: GuiSketchConstraint) {
    let label = choice.label();
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    let ribbon_has_button = world.window_text("##application-ribbon").contains(label);
    let pos = if ribbon_has_button {
        diagnostics::pointer_pixels(world.run_in_window("##application-ribbon", label).center())
    } else {
        let point = super::super::ribbon_display::compact_panel_point(world, "Constrain");
        synthetic_click(world, point);
        diagnostics::pointer_pixels(
            world
                .run_in_window("##ribbon-temporary-panel", label)
                .center(),
        )
    };
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    synthetic_click(world, pos);
    assert_eq!(world.state().active_sketch_constraint, Some(choice));
}

pub(super) fn invoke_symmetric(world: &mut ApplicationWorld) {
    invoke_constraint(world, GuiSketchConstraint::Symmetric);
}

pub(super) fn click_point(world: &mut ApplicationWorld, id: SketchEntityId) {
    let geometry = world.edited_geometry();
    let pos = geometry.point(id).expect("expected sketch point").position;
    let pixel = sketch_pixel(world, pos);
    synthetic_click(world, pixel);
}

pub(super) fn click_line(world: &mut ApplicationWorld, id: SketchEntityId, t: f64) {
    let pixel = line_fraction_pixel(world, id, t);
    synthetic_click(world, pixel);
}

pub(super) fn symmetric_count(geometry: &Sketch2D) -> usize {
    geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::Symmetric { .. }))
        .count()
}

pub(super) fn isolated_points_pq(geometry: &Sketch2D) -> (SketchEntityId, SketchEntityId) {
    let mut isolated: Vec<_> = geometry
        .points()
        .iter()
        .filter(|p| {
            p.id.0 != 1
                && !geometry.lines().iter().any(|l| l.endpoints.contains(&p.id))
                && !geometry.circles().iter().any(|c| c.center == p.id)
        })
        .collect();
    isolated.sort_by(|a, b| b.position[0].total_cmp(&a.position[0]));
    assert!(
        isolated.len() >= 2,
        "expected at least 2 isolated points P and Q"
    );
    (isolated[0].id, isolated[1].id)
}

#[given(
    regex = r"^a writable copy of `(fixtures/cad/symmetric/[^`]+\.opd)` is open with Sketch1 being edited in RIGHT view$"
)]
fn open_symmetric_fixture(world: &mut ApplicationWorld, fixture: String) {
    open_fixture_with_sketch(world, &fixture);
    set_last_geometry(world.edited_geometry());
}

#[when("Undo is used")]
fn symmetric_undo_used(world: &mut ApplicationWorld) {
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

#[when("Redo is used")]
fn symmetric_redo_used(world: &mut ApplicationWorld) {
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::Y, true);
    world.pump(Vec::new());
}

#[when("the user clicks Cancel and press Escape")]
fn symmetric_cancel_and_escape(world: &mut ApplicationWorld) {
    let cancel = diagnostics::pointer_pixels(world.run("Cancel").center());
    synthetic_click(world, cancel);
    world.escape();
    world.pump(Vec::new());
}

#[when("the user presses Escape and zoom out")]
fn symmetric_escape_and_zoom_out(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}
