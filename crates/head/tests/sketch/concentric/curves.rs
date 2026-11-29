// SPDX-License-Identifier: GPL-2.0-only
//! Concentric ellipse (09), glyph deletion (10), and arc-circle (11) scenarios.
use super::concentric_fixtures::{
    arc_midpoint_pixel, centers_coincident, circle_center, circle_edge_pixel,
    concentric_glyph_count, ellipse_edge_pixel, expect_concentric_first_prompt,
    expect_concentric_second_prompt, invoke_concentric, zoom_in_at,
};
use super::horizontal_fixtures::{
    open_fixture_with_sketch, set_last_geometry, sketch_pixel, synthetic_click,
    synthetic_right_click,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::PlanarConstraint;
use oblikovati_viewport::ViewportPhysicalKey;
use std::cell::RefCell;

#[derive(Default)]
struct ConcentricCurveScratch {
    undone_glyph_count: usize,
    redone_glyph_count: usize,
}

thread_local! {
    static SCRATCH: RefCell<ConcentricCurveScratch> =
        RefCell::new(ConcentricCurveScratch::default());
}

fn horizontal_glyph_count(world: &ApplicationWorld) -> usize {
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == 0 && run.text == "H")
        .count()
}

fn first_concentric_glyph_center(world: &ApplicationWorld) -> [i32; 2] {
    let run = world
        .frame
        .runs
        .iter()
        .find(|run| run.list == 0 && run.text == "Con")
        .expect("expected a visible Concentric glyph");
    diagnostics::pointer_pixels(run.center())
}

// concentric-09
#[given("`fixtures/cad/concentric/ellipse-start.opd` is open with Sketch1 being edited")]
fn open_ellipse_start(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/concentric/ellipse-start.opd");
}

#[given("a free rotated ellipse and separate circle are visible")]
fn verify_ellipse_and_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1);
    assert_eq!(geometry.ellipses().len(), 1);
    let c = circle_center(&geometry, geometry.circles()[0].id);
    let e = geometry
        .point(geometry.ellipses()[0].center())
        .unwrap()
        .position;
    assert!(!centers_coincident(c, e));
}

#[when("the user invoke Concentric and select the circle then ellipse boundary")]
fn concentric_circle_then_ellipse(world: &mut ApplicationWorld) {
    invoke_concentric(world);
    let geometry = world.edited_geometry();
    let circle = geometry.circles()[0].id;
    let ellipse = geometry.ellipses()[0].id();
    let p_circle = circle_edge_pixel(world, circle, 0.0);
    let p_ellipse = ellipse_edge_pixel(world, ellipse);
    synthetic_click(world, p_circle);
    expect_concentric_second_prompt(world);
    synthetic_click(world, p_ellipse);
}

#[then("the circle moves to the ellipse center and paired relation glyphs appear")]
fn expect_circle_at_ellipse_center_with_glyphs(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let c = circle_center(&current, current.circles()[0].id);
    let e = current
        .point(current.ellipses()[0].center())
        .unwrap()
        .position;
    assert!(centers_coincident(c, e));
    assert_eq!(concentric_glyph_count(world), 2);
}

#[then("the ellipse stays in its visible position and orientation")]
fn expect_ellipse_unchanged(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let initial = &world.observed_sketch.as_ref().unwrap().geometry;
    let e_now = &current.ellipses()[0];
    let e_was = &initial.ellipses()[0];
    let c_now = current.point(e_now.center()).unwrap().position;
    let c_was = initial.point(e_was.center()).unwrap().position;
    assert!(centers_coincident(c_now, c_was));
    assert!((e_now.major_axis()[0] - e_was.major_axis()[0]).abs() < 1e-6);
    assert!((e_now.major_axis()[1] - e_was.major_axis()[1]).abs() < 1e-6);
}

#[then("the command requests its first arc, circle, or ellipse again")]
fn expect_first_curve_again(world: &mut ApplicationWorld) {
    expect_concentric_first_prompt(world);
}

#[when("the user press Escape then undo and redo")]
fn escape_then_undo_and_redo(world: &mut ApplicationWorld) {
    world.escape();
    world.expect_ready();
    world.undo();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
    world.redo();
    world.pump(Vec::new());
}

#[then("the separate circle placement and accepted alignment return in turn")]
fn expect_circle_undo_and_redo(world: &mut ApplicationWorld) {
    let undone = super::horizontal_fixtures::last_geometry();
    let initial = &world.observed_sketch.as_ref().unwrap().geometry;
    let c_undone = circle_center(&undone, undone.circles()[0].id);
    let c_init = circle_center(initial, initial.circles()[0].id);
    assert!(centers_coincident(c_undone, c_init));
    let current = world.edited_geometry();
    let c_now = circle_center(&current, current.circles()[0].id);
    let e_now = current
        .point(current.ellipses()[0].center())
        .unwrap()
        .position;
    assert!(centers_coincident(c_now, e_now));
}

// concentric-10
#[given("`fixtures/cad/concentric/ellipse-horizontal-start.opd` is open with Sketch1 being edited")]
fn open_ellipse_horizontal_start(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/concentric/ellipse-horizontal-start.opd",
    );
}

#[given("the user applies Concentric to the circle and ellipse in this session")]
fn apply_concentric_in_session(world: &mut ApplicationWorld) {
    concentric_circle_then_ellipse(world);
    world.escape();
    world.expect_ready();
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the circle and ellipse have a retained Concentric relation")]
fn verify_circle_ellipse_concentric(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Concentric { .. }))
    );
    assert_eq!(concentric_glyph_count(world), 2);
}

#[given("a nearby Horizontal relation glyph is visible")]
fn verify_nearby_horizontal_glyph(world: &mut ApplicationWorld) {
    assert!(
        horizontal_glyph_count(world) >= 1,
        "expected a visible Horizontal glyph"
    );
}

#[when("the user zoom in to separate the nearby glyphs")]
fn zoom_in_to_separate_glyphs(world: &mut ApplicationWorld) {
    let pos = first_concentric_glyph_center(world);
    zoom_in_at(world, pos, 4);
}

#[when("the user right-click the isolated Concentric glyph")]
fn right_click_concentric_glyph(world: &mut ApplicationWorld) {
    let pos = first_concentric_glyph_center(world);
    synthetic_right_click(world, pos);
    world.pump(Vec::new());
}

#[then("the circle and ellipse are highlighted blue")]
fn expect_circle_and_ellipse_blue(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles()[0].id;
    let ellipse = geometry.ellipses()[0].id();
    let hover = world
        .app()
        .window
        .native
        .tool_hover
        .as_ref()
        .expect("expected blue hover highlight on circle and ellipse");
    match hover {
        oblikovati_viewport::ViewportSketchFeedback::Entities(hovered) => {
            assert!(hovered.entities.contains(&circle), "{:?}", hovered.entities);
            assert!(
                hovered.entities.contains(&ellipse),
                "{:?}",
                hovered.entities
            );
        }
        other => panic!("expected Entities highlight, got {other:?}"),
    }
}

#[then("both corresponding Concentric glyphs are highlighted red")]
fn expect_both_concentric_glyphs_red(world: &mut ApplicationWorld) {
    let context_glyph = world
        .state()
        .sketch_context
        .as_ref()
        .and_then(|ctx| ctx.glyph)
        .expect("expected active Concentric glyph context");
    let matching = world
        .app()
        .owner
        .sketch_constraint_marks()
        .iter()
        .filter(|m| m.constraint == context_glyph && m.text == "Con")
        .count();
    assert_eq!(matching, 2, "expected both Concentric glyphs highlighted");
    assert_eq!(concentric_glyph_count(world), 2);
}

#[when("the user choose Delete")]
fn choose_delete_from_glyph_menu(world: &mut ApplicationWorld) {
    set_last_geometry(world.edited_geometry());
    let pos = diagnostics::pointer_pixels(world.run("Delete").center());
    synthetic_click(world, pos);
    world.pump(Vec::new());
}

#[then("both Concentric glyphs disappear without visible geometry displacement")]
fn expect_concentric_glyphs_gone_no_move(world: &mut ApplicationWorld) {
    assert_eq!(concentric_glyph_count(world), 0);
    let current = world.edited_geometry();
    let before = super::horizontal_fixtures::last_geometry();
    assert!(centers_coincident(
        circle_center(&current, current.circles()[0].id),
        circle_center(&before, before.circles()[0].id)
    ));
}

#[then("the nearby Horizontal glyph remains visible")]
fn expect_horizontal_glyph_remains(world: &mut ApplicationWorld) {
    assert!(
        horizontal_glyph_count(world) >= 1,
        "expected Horizontal glyph to remain visible"
    );
}

#[when("the user undo then redo")]
fn undo_then_redo_glyphs(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    world.pump(Vec::new());
    let undone_count = concentric_glyph_count(world);
    world.redo();
    world.pump(Vec::new());
    world.pump(Vec::new());
    let redone_count = concentric_glyph_count(world);
    SCRATCH.with(|cell| {
        let mut s = cell.borrow_mut();
        s.undone_glyph_count = undone_count;
        s.redone_glyph_count = redone_count;
    });
}

#[then("both Concentric glyphs return and disappear in turn")]
fn expect_glyphs_return_and_disappear(_world: &mut ApplicationWorld) {
    SCRATCH.with(|cell| {
        let s = cell.borrow();
        assert_eq!(s.undone_glyph_count, 2);
        assert_eq!(s.redone_glyph_count, 0);
    });
}

// concentric-11
#[given("`fixtures/cad/concentric/arc-circle.opd` is open with Sketch1 being edited")]
fn open_arc_circle(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/concentric/arc-circle.opd");
}

#[given("an independent three-point arc and separate circle are present")]
fn verify_arc_and_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 1);
    assert_eq!(geometry.circles().len(), 1);
    let a = geometry.point(geometry.arcs()[0].center).unwrap().position;
    let c = circle_center(&geometry, geometry.circles()[0].id);
    assert!(!centers_coincident(a, c));
}

#[when("the user invoke Concentric and select the arc followed by the circle")]
fn concentric_arc_then_circle(world: &mut ApplicationWorld) {
    invoke_concentric(world);
    let geometry = world.edited_geometry();
    let arc = geometry.arcs()[0].id;
    let circle = geometry.circles()[0].id;
    let p_arc = arc_midpoint_pixel(world, arc);
    let p_circle = circle_edge_pixel(world, circle, 0.0);
    synthetic_click(world, p_arc);
    expect_concentric_second_prompt(world);
    synthetic_click(world, p_circle);
}

#[then("the arc moves onto the circle center and paired Concentric glyphs appear")]
fn expect_arc_at_circle_center_with_glyphs(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let a = current.point(current.arcs()[0].center).unwrap().position;
    let c = circle_center(&current, current.circles()[0].id);
    assert!(centers_coincident(a, c));
    assert_eq!(concentric_glyph_count(world), 2);
}

#[then("the circle stays in its visible position")]
fn expect_circle_unchanged(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let initial = &world.observed_sketch.as_ref().unwrap().geometry;
    let c_now = circle_center(&current, current.circles()[0].id);
    let c_was = circle_center(initial, initial.circles()[0].id);
    assert!(centers_coincident(c_now, c_was));
    let _ = sketch_pixel(world, c_now);
}

#[then("Ready returns and the relation remains visible")]
fn expect_ready_relation_visible(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    assert!(
        current
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Concentric { .. }))
    );
    assert_eq!(concentric_glyph_count(world), 2);
}
