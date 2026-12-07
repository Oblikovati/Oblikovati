// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `smooth-12`, `smooth-13`, and `smooth-14` (line-spline, curvature, arc-spline).
use super::horizontal_fixtures::{line_fraction_pixel, synthetic_click};
use super::smooth_helpers::*;
use super::tangent_fixtures::arc_midpoint_pixel;
use super::*;
use cucumber::{given, then, when};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::{ViewportPhysicalKey, ViewportSketchCurvature};

fn active_curvature(world: &mut ApplicationWorld) -> Option<ViewportSketchCurvature> {
    let scene = world.app().window.native.sketch_scene_status().unwrap();
    scene
        .sketches
        .iter()
        .flat_map(|sketch| &sketch.curvature)
        .next()
        .copied()
}

fn open_spline_context_menu(world: &mut ApplicationWorld) {
    let spline_id = world.edited_geometry().splines()[0].id();
    let px = spline_interior_pixel(world, spline_id, 0.25);
    synthetic_right_click(world, px);
    if !world.shows("Display Curvature") {
        synthetic_right_click(world, px);
    }
    world.run("Display Curvature");
}

#[given("the line and adjoining spline are present")]
fn line_and_adjoining_spline_present(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
    assert_eq!(geometry.splines().len(), 1);
    assert!(
        geometry
            .smooth_junction([geometry.lines()[0].id, geometry.splines()[0].id()])
            .is_some()
    );
}

#[given("their initial visible directions differ at the shared junction")]
fn line_spline_directions_differ(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let pts = spline_points(&geometry, geometry.splines()[0].id());
    assert!(
        pts[1][1].abs() > 0.1,
        "expected spline to bend away from horizontal line"
    );
}

#[when("Smooth selects the line then spline interiors")]
fn smooth_selects_line_then_spline(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line_id = geometry.lines()[0].id;
    let spline_id = geometry.splines()[0].id();
    invoke_smooth(world);
    let line_px = line_fraction_pixel(world, line_id, 0.5);
    let spline_px = spline_interior_pixel(world, spline_id, 0.5);
    synthetic_click(world, line_px);
    synthetic_click(world, spline_px);
    world.pump(Vec::new());
    save_reshaped_geometry(world.edited_geometry());
}

#[then("the spline visibly reshapes and a junction relation glyph appears")]
#[then("the spline visibly reshapes and a junction glyph appears")]
fn spline_visibly_reshapes_and_glyph(world: &mut ApplicationWorld) {
    let before = initial_geometry();
    let after = world.edited_geometry();
    let sp = before.splines()[0].id();
    let delta = max_point_delta(&spline_points(&before, sp), &spline_points(&after, sp));
    assert!(
        delta > 1e-2,
        "expected spline to visibly reshape, delta={delta}"
    );
    let _ = smooth_glyph_pixel(world);
}

#[then("the line stays visibly in place and first-curve selection resumes")]
fn line_stays_and_first_curve_resumes(world: &mut ApplicationWorld) {
    let before = initial_geometry();
    let after = world.edited_geometry();
    let line = &before.lines()[0];
    for ep in line.endpoints {
        let p0 = before.point(ep).unwrap().position;
        let p1 = after.point(ep).unwrap().position;
        assert!(
            (p1[0] - p0[0]).hypot(p1[1] - p0[1]) < 1e-4,
            "expected line to stay in place"
        );
    }
    world.expect_status("Select first curve");
}

#[when("the user press Escape and undo the relation")]
fn escape_and_undo_relation(world: &mut ApplicationWorld) {
    press_escape(world);
    press_shortcut(world, ViewportPhysicalKey::Z);
}

#[then("the original spline form returns and its relation glyph disappears")]
#[then("the earlier spline shape returns")]
fn original_spline_returns_glyph_gone(world: &mut ApplicationWorld) {
    let before = initial_geometry();
    let now = world.edited_geometry();
    let sp = before.splines()[0].id();
    let delta = max_point_delta(&spline_points(&before, sp), &spline_points(&now, sp));
    assert!(delta < 1e-5, "expected original spline form, delta={delta}");
    assert!(
        smooth_constraints(&now).is_empty(),
        "expected Smooth glyph gone after Undo"
    );
}

#[then("the reshaped spline and glyph return")]
#[then("the accepted spline shape and glyph return")]
fn reshaped_spline_and_glyph_return(world: &mut ApplicationWorld) {
    let expected = reshaped_geometry();
    let now = world.edited_geometry();
    let sp = expected.splines()[0].id();
    let delta = max_point_delta(&spline_points(&expected, sp), &spline_points(&now, sp));
    assert!(
        delta < 1e-5,
        "expected reshaped spline to return on Redo, delta={delta}"
    );
    let _ = smooth_glyph_pixel(world);
}

#[given("the user applies Smooth to the line followed by the spline in this session")]
fn apply_smooth_line_spline_in_session(world: &mut ApplicationWorld) {
    smooth_selects_line_then_spline(world);
    press_escape(world);
}

#[given("the accepted line-spline Smooth result is retained")]
fn line_spline_smooth_retained(world: &mut ApplicationWorld) {
    assert!(!smooth_constraints(&world.edited_geometry()).is_empty());
}

#[when("Display Curvature is chosen from the spline menu")]
fn choose_display_curvature_from_spline_menu(world: &mut ApplicationWorld) {
    open_spline_context_menu(world);
    world.click_text("Display Curvature");
    world.pump(Vec::new());
}

#[then("a green curvature diagram appears alongside the spline")]
fn green_curvature_diagram_appears(world: &mut ApplicationWorld) {
    let comb = active_curvature(world).expect("expected active curvature comb overlay");
    let spline_id = world.edited_geometry().splines()[0].id();
    assert_eq!(comb.entity, spline_id);
}

#[when("its menu is reopened")]
fn reopen_spline_menu(world: &mut ApplicationWorld) {
    open_spline_context_menu(world);
}

#[when("Setup Curvature Display opens")]
fn open_setup_curvature_display(world: &mut ApplicationWorld) {
    world.click_text("Setup Curvature Display");
    world.pump(Vec::new());
    assert!(world.state().curvature_settings.is_some());
}

#[then("Curvature Settings shows two graphical sliders near Minimum")]
fn curvature_settings_two_sliders_near_minimum(world: &mut ApplicationWorld) {
    let settings = world
        .state()
        .curvature_settings
        .expect("expected Curvature Settings dialog");
    assert!(settings.preview.density < 50 && settings.preview.scale < 50);
    let minima = world
        .frame
        .runs
        .iter()
        .filter(|r| r.text == "Minimum")
        .count();
    let maxima = world
        .frame
        .runs
        .iter()
        .filter(|r| r.text == "Maximum")
        .count();
    assert_eq!((minima, maxima), (2, 2));
}

#[then("no numeric slider readouts are visible and OK and Apply appear disabled")]
fn no_numeric_readouts_ok_apply_disabled(world: &mut ApplicationWorld) {
    let text = world.window_text("Curvature Settings");
    let has_number = text
        .split_whitespace()
        .filter(|token| *token != "G2")
        .any(|token| token.chars().any(|c| c.is_ascii_digit()));
    assert!(
        !has_number,
        "expected no numeric slider readouts, saw {text:?}"
    );
    let settings = world.state().curvature_settings.unwrap();
    assert_eq!(settings.applied, settings.preview);
}

#[when("Cancel is used")]
fn curvature_cancel_is_used(world: &mut ApplicationWorld) {
    let pos =
        diagnostics::pointer_pixels(world.run_in_window("Curvature Settings", "Cancel").center());
    synthetic_click(world, pos);
    world.pump(Vec::new());
}

#[then("the window closes and the curvature diagram remains displayed")]
fn window_closes_curvature_remains(world: &mut ApplicationWorld) {
    assert!(world.state().curvature_settings.is_none());
    assert!(active_curvature(world).is_some());
}

#[then("the spline is selected blue")]
fn spline_is_selected_blue(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let spline_id = world.edited_geometry().splines()[0].id();
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .selected_sketch_picks(edit.sketch);
    assert!(
        picks
            .iter()
            .any(|p| p.target() == SketchPickTarget::Entity(spline_id)),
        "expected spline {spline_id:?} to be selected, got {picks:?}"
    );
}

#[given("the separate arc and interpolation spline meet at a shared junction")]
fn arc_and_spline_meet_at_junction(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 1);
    assert_eq!(geometry.splines().len(), 1);
    assert!(
        geometry
            .smooth_junction([geometry.arcs()[0].id, geometry.splines()[0].id()])
            .is_some()
    );
}

#[when("Smooth selects the arc")]
fn smooth_selects_arc(world: &mut ApplicationWorld) {
    let arc_id = world.edited_geometry().arcs()[0].id;
    invoke_smooth(world);
    let px = arc_midpoint_pixel(world, arc_id);
    synthetic_click(world, px);
    world.pump(Vec::new());
}

#[then("the arc is highlighted blue and the command requests the second curve")]
fn arc_highlighted_and_second_curve(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let arc_id = world.edited_geometry().arcs()[0].id;
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .selected_sketch_picks(edit.sketch);
    assert!(
        picks
            .iter()
            .any(|p| p.target() == SketchPickTarget::Entity(arc_id)),
        "expected arc highlighted blue"
    );
    world.expect_status("Select second curve");
}

#[when("the adjacent spline is selected")]
fn adjacent_spline_selected(world: &mut ApplicationWorld) {
    let spline_id = world.edited_geometry().splines()[0].id();
    let px = spline_interior_pixel(world, spline_id, 0.5);
    synthetic_click(world, px);
    world.pump(Vec::new());
    save_reshaped_geometry(world.edited_geometry());
}

#[then("the arc remains visibly in place")]
fn arc_remains_visibly_in_place(world: &mut ApplicationWorld) {
    let before = initial_geometry();
    let after = world.edited_geometry();
    let arc = &before.arcs()[0];
    for id in [arc.center, arc.start, arc.end] {
        let p0 = before.point(id).unwrap().position;
        let p1 = after.point(id).unwrap().position;
        assert!(
            (p1[0] - p0[0]).hypot(p1[1] - p0[1]) < 1e-4,
            "expected arc to stay in place"
        );
    }
}
