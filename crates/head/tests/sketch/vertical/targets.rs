// SPDX-License-Identifier: GPL-2.0-only
//! Ellipse major-axis Vertical, FRONT-view line, over-constraint conflict, and persistence (10, 12–14).
use super::horizontal_fixtures::{
    last_geometry, line_fraction_pixel, line_is_horizontal, saved_path, sketch_pixel,
    synthetic_click, synthetic_hover,
};
use super::vertical_fixtures::{invoke_vertical, line_is_vertical, set_target_line, target_line};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchPointInput, SketchPrimitiveCreation};
use oblikovati_viewport::ViewportPhysicalKey;

fn ellipse_first_axis_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[0];
    let center = geometry.point(ellipse.center()).unwrap().position;
    let axis = ellipse.major_axis();
    let len = axis[0].hypot(axis[1]);
    let ux = axis[0] / len;
    let uy = axis[1] / len;
    let r = ellipse.radii()[0];
    let tip = [center[0] + ux * r, center[1] + uy * r];
    sketch_pixel(world, tip)
}

fn create_independent_oblique_line(
    world: &mut ApplicationWorld,
) -> oblikovati_model::sketch::SketchEntityId {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let line = world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::New([3.5, -1.5]),
                    SketchPointInput::New([5.0, 0.5]),
                ],
                construction: false,
                centerline: false,
            },
        )
        .expect("expected independent oblique line creation")
        .entity;
    world.pump(Vec::new());
    set_target_line(line);
    line
}

// vertical-10
#[given("the independent ellipse is oblique")]
fn verify_independent_ellipse_oblique(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[0];
    assert!(
        ellipse.major_axis()[0].abs() > 1e-4 && ellipse.major_axis()[1].abs() > 1e-4,
        "expected oblique ellipse major axis, got {:?}",
        ellipse.major_axis()
    );
}

#[when("Vertical hovers near its first axis endpoint")]
fn vertical_hovers_ellipse_axis(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let tip = ellipse_first_axis_pixel(world);
    synthetic_hover(world, tip);
}

#[when("that preview is selected and Escape exits")]
fn select_preview_and_escape(world: &mut ApplicationWorld) {
    let tip = ellipse_first_axis_pixel(world);
    synthetic_click(world, tip);
    world.escape();
    world.pump(Vec::new());
}

#[then("the major axis appears screen-horizontal with a Vertical glyph")]
fn ellipse_major_axis_vertical_with_glyph(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[0];
    assert!(
        ellipse.major_axis()[0].abs() < 1e-5,
        "expected ellipse major axis vertical in sketch coordinates, got {:?}",
        ellipse.major_axis()
    );
    world.expect_annotation("V");
}

#[then("Ready returns with the result retained")]
fn ready_with_ellipse_result_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    ellipse_major_axis_vertical_with_glyph(world);
}

#[then("the oblique form returns followed by the aligned form and glyph")]
fn ellipse_oblique_then_vertical_aligned(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    assert!(undone.ellipses()[0].major_axis()[0].abs() > 1e-4);
    ellipse_major_axis_vertical_with_glyph(world);
}

// vertical-12
#[given("it contains two Horizontal-constrained lines")]
fn verify_two_horizontal_front_lines(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    let count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineHorizontal { .. }))
        .count();
    assert_eq!(count, 2);
}

#[when("an independent oblique line is created")]
fn when_create_independent_oblique_line(world: &mut ApplicationWorld) {
    let line = create_independent_oblique_line(world);
    let geometry = world.edited_geometry();
    assert!(!line_is_vertical(&geometry, line));
    assert!(!line_is_horizontal(&geometry, line));
}

#[then("that line becomes screen-vertical with a Vertical glyph")]
fn created_line_becomes_vertical_with_glyph(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line = target_line(world);
    assert!(line_is_vertical(&geometry, line));
    world.expect_annotation("V");
}

#[then("the line returns oblique and then becomes vertical again")]
fn line_returns_oblique_then_vertical(world: &mut ApplicationWorld) {
    let line = target_line(world);
    let undone = last_geometry();
    assert!(!line_is_vertical(&undone, line));
    let redone = world.edited_geometry();
    assert!(line_is_vertical(&redone, line));
}

#[then("the existing Horizontal lines remain in place")]
fn existing_horizontal_lines_remain(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(line_is_horizontal(&geometry, geometry.lines()[0].id));
    assert!(line_is_horizontal(&geometry, geometry.lines()[1].id));
}

// vertical-13
#[given("the upper line already has Horizontal")]
fn verify_upper_line_has_horizontal(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let upper = geometry.lines()[0].id;
    set_target_line(upper);
    assert!(
        geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::LineHorizontal { line } if line == upper)
        )
    );
}

#[then("Adding this constraint will over-constrain the sketch is displayed")]
fn over_constrain_dialog_displayed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Adding this constraint will over-constrain the sketch");
}

#[then("Ready returns with the prior geometry retained")]
fn ready_returns_prior_geometry_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
}

// vertical-14
#[given("the user creates an independent oblique line and applies Vertical to it")]
fn given_create_oblique_line_and_apply_vertical(world: &mut ApplicationWorld) {
    let line = create_independent_oblique_line(world);
    invoke_vertical(world);
    let pixel = line_fraction_pixel(world, line, 0.25);
    synthetic_click(world, pixel);
    world.escape();
    world.pump(Vec::new());
}

#[given(
    "the sketch contains two Horizontal-constrained lines and the new line with a Vertical relation"
)]
fn verify_two_horizontal_and_one_vertical(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 3);
    let h_count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineHorizontal { .. }))
        .count();
    let v_count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineVertical { .. }))
        .count();
    assert_eq!(h_count, 2);
    assert_eq!(v_count, 1);
}

#[when("the sketch is finished and the document is saved")]
fn finish_sketch_and_save_document(world: &mut ApplicationWorld) {
    world.finish_sketch();
    world.key(ViewportPhysicalKey::S, true);
    world.pump(Vec::new());
}

#[when("the document is closed and reopened in the same session")]
fn close_and_reopen_same_session(world: &mut ApplicationWorld) {
    let path = saved_path();
    let file =
        diagnostics::pointer_pixels(world.run_in_window("##application-ribbon", "File").center());
    synthetic_click(world, file);
    let close = diagnostics::pointer_pixels(world.run("Close").center());
    synthetic_click(world, close);
    world.open_fixture(&path);
}

#[then("the new line remains vertical in FRONT view")]
fn reopened_new_line_remains_vertical(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 3);
    let new_line = geometry.lines()[2].id;
    set_target_line(new_line);
    assert!(line_is_vertical(&geometry, new_line));
    assert!(geometry.constraints().iter().any(
        |c| matches!(c.relation, PlanarConstraint::LineVertical { line } if line == new_line)
    ));
}

#[when("Vertical selects that line")]
fn vertical_selects_reopened_line(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let line = target_line(world);
    let pixel = line_fraction_pixel(world, line, 0.25);
    synthetic_click(world, pixel);
}

#[then("the sketch returns Ready with all three lines retained")]
fn sketch_returns_ready_three_lines(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 3);
    assert!(line_is_horizontal(&geometry, geometry.lines()[0].id));
    assert!(line_is_horizontal(&geometry, geometry.lines()[1].id));
    assert!(line_is_vertical(&geometry, geometry.lines()[2].id));
}
