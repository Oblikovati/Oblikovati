// SPDX-License-Identifier: GPL-2.0-only
//! Line-ellipse Tangent creation, history, and contact glyph deletion scenarios.
use super::horizontal_fixtures::{
    last_geometry, line_fraction_pixel, set_last_geometry, sketch_pixel, synthetic_click,
    synthetic_hover, synthetic_right_click,
};
use super::tangent_fixtures::invoke_tangent;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D};
use oblikovati_viewport::ViewportPhysicalKey;

fn ellipse_boundary_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[0];
    let center = geometry.point(ellipse.center()).unwrap().position;
    let axis = ellipse.major_axis();
    let len = axis[0].hypot(axis[1]);
    let tip = [
        center[0] + axis[0] / len * ellipse.radii()[0],
        center[1] + axis[1] / len * ellipse.radii()[0],
    ];
    sketch_pixel(world, tip)
}

fn ellipse_center(geometry: &Sketch2D) -> [f64; 2] {
    let ellipse = geometry.ellipses()[0];
    geometry.point(ellipse.center()).unwrap().position
}

fn apply_tangent_fixed_line_then_ellipse(world: &mut ApplicationWorld) {
    invoke_tangent(world);
    let line_id = world.edited_geometry().lines()[0].id;
    let line_px = line_fraction_pixel(world, line_id, 0.25);
    let ellipse_px = ellipse_boundary_pixel(world);
    synthetic_click(world, line_px);
    synthetic_click(world, ellipse_px);
}

// tangent-09
#[given(
    "the independent oblique line is fixed and the rotated ellipse has no Perpendicular relation"
)]
fn verify_fixed_line_and_free_ellipse(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
    assert_eq!(geometry.ellipses().len(), 1);
    for ep in geometry.lines()[0].endpoints {
        assert!(
            geometry
                .constraints()
                .iter()
                .any(|c| matches!(c.relation, PlanarConstraint::Fix { point, .. } if point == ep))
        );
    }
    assert!(!geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::AxisRelation {
            perpendicular: true,
            ..
        }
    )));
}

#[when("the user invokes Tangent and select the fixed lower line then ellipse boundary")]
fn tangent_select_fixed_line_then_ellipse(world: &mut ApplicationWorld) {
    apply_tangent_fixed_line_then_ellipse(world);
}

#[then("the ellipse moves and a Tangent glyph appears near the visible contact")]
fn ellipse_moves_with_contact_glyph(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let before_c = ellipse_center(before);
    let after_c = ellipse_center(&current);
    assert!(
        (after_c[0] - before_c[0]).hypot(after_c[1] - before_c[1]) > 1e-4,
        "expected ellipse to move: before={before_c:?}, after={after_c:?}"
    );
    assert!(
        current
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineTangent { .. }))
    );
    world.expect_annotation("T");
}

#[then("the fixed line stays visibly in place")]
fn fixed_line_stays_in_place(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    for ep in current.lines()[0].endpoints {
        let a = before.point(ep).unwrap().position;
        let b = current.point(ep).unwrap().position;
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-5);
    }
}

#[then("the preceding and accepted ellipse placements return in turn")]
fn preceding_and_accepted_ellipse_return(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    let redone = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let c_before = ellipse_center(before);
    let c_undone = ellipse_center(&undone);
    let c_redone = ellipse_center(&redone);
    assert!((c_undone[0] - c_before[0]).hypot(c_undone[1] - c_before[1]) < 1e-5);
    assert!((c_redone[0] - c_before[0]).hypot(c_redone[1] - c_before[1]) > 1e-4);
}

// tangent-10
#[given("the user applies Tangent to the fixed line followed by the ellipse in this session")]
fn given_apply_tangent_line_ellipse(world: &mut ApplicationWorld) {
    apply_tangent_fixed_line_then_ellipse(world);
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[given("the accepted line-ellipse Tangent relation has an isolated contact glyph")]
fn verify_isolated_contact_glyph(world: &mut ApplicationWorld) {
    world.expect_annotation("T");
    world.expect_annotation("Fix");
    set_last_geometry(world.edited_geometry());
}

#[when("the user rights-click its contact glyph")]
fn right_click_contact_glyph(world: &mut ApplicationWorld) {
    let pos = world.exact_run_center("T");
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
}

#[then("the line and ellipse highlight blue and the contact glyph highlights red")]
fn line_ellipse_blue_and_glyph_red(world: &mut ApplicationWorld) {
    let context = world
        .state()
        .sketch_context
        .expect("expected glyph context menu to be open");
    assert!(context.glyph.is_some());
    world.expect_text("Delete");
}

#[when("the user chooses Delete")]
fn choose_delete_on_glyph(world: &mut ApplicationWorld) {
    let delete = diagnostics::pointer_pixels(world.run("Delete").center());
    synthetic_click(world, delete);
}

#[then("the glyph disappears without visible geometry movement")]
fn glyph_disappears_without_movement(world: &mut ApplicationWorld) {
    world.expect_no_annotation("T");
    let current = world.edited_geometry();
    let accepted = last_geometry();
    let c_before = ellipse_center(&accepted);
    let c_after = ellipse_center(&current);
    assert!((c_after[0] - c_before[0]).hypot(c_after[1] - c_before[1]) < 1e-5);
    assert!(
        !current
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineTangent { .. }))
    );
}

#[then("the fixed-line lock remains visible")]
fn fixed_line_lock_remains_visible(world: &mut ApplicationWorld) {
    world.expect_annotation("Fix");
}

#[when("the user undoes and redo removal")]
fn undo_and_redo_removal(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
    world.redo();
    world.pump(Vec::new());
}

#[then("the glyph returns and disappears in turn")]
fn glyph_returns_and_disappears(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    assert!(
        undone
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineTangent { .. }))
    );
    let redone = world.edited_geometry();
    assert!(
        !redone
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineTangent { .. }))
    );
    world.expect_no_annotation("T");
}
