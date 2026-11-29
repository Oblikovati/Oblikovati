// SPDX-License-Identifier: GPL-2.0-only
//! Fixed line, ellipse axis, duplicate warning, glyph removal, and spline-handle scenarios.
use super::horizontal_fixtures::{
    invoke_horizontal, last_geometry, line_fraction_pixel, line_is_horizontal,
    open_fixture_with_sketch, set_last_geometry, sketch_pixel, synthetic_click, synthetic_hover,
    synthetic_right_click,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, wire::SetSplineHandleArgs};
use oblikovati_model::{
    application_prompts::{ApplicationPrompt, PromptFrequency},
    sketch::PlanarConstraint,
};
use oblikovati_viewport::ViewportPhysicalKey;

// horizontal-02 & horizontal-09
#[given(
    "a writable copy of `fixtures/cad/horizontal/fixed-oblique-line.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_fixed_oblique_line(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/horizontal/fixed-oblique-line.opd");
}

#[given("the independent oblique line has both endpoints fixed")]
fn verify_fixed_oblique_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line = geometry.lines()[0];
    assert!(!line_is_horizontal(&geometry, line.id));
    for endpoint in line.endpoints {
        assert!(geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::Fix { point, .. } if point == endpoint)
        ));
    }
}

#[when("the user invoke Horizontal and select the line interior away from its midpoint")]
fn horizontal_select_fixed_interior(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let line_id = world.edited_geometry().lines()[0].id;
    let pixel = line_fraction_pixel(world, line_id, 0.25);
    synthetic_click(world, pixel);
}

#[then(
    "the constraint dialog reports that reference or fixed geometry cannot be constrained or dimensioned"
)]
#[then(
    "the settled Create Constraint dialog reports Cannot constrain or dimension reference or fixed geometry"
)]
fn fixed_geometry_dialog_shown(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Cannot constrain or dimension reference or fixed geometry");
}

#[when("Horizontal selects near its midpoint")]
fn horizontal_select_midpoint(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let line_id = world.edited_geometry().lines()[0].id;
    let pixel = line_fraction_pixel(world, line_id, 0.5);
    synthetic_click(world, pixel);
}

#[when("Escape cancels and Horizontal selects its interior away from midpoint")]
fn escape_and_select_interior(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    horizontal_select_fixed_interior(world);
}

#[then("the first-selection prompt returns with the line visibly unchanged")]
fn first_prompt_line_unchanged(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_none());
    world.expect_status("Horizontal: Select a line or two points");
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
}

// horizontal-10
#[given("a rotated ellipse has an oblique major axis in the RIGHT view")]
fn verify_rotated_ellipse(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[0];
    assert!(ellipse.major_axis()[1].abs() > 1e-4);
}

fn ellipse_upper_extremity_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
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

#[when("Horizontal hovers its upper extremity")]
fn horizontal_hovers_ellipse(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let tip = ellipse_upper_extremity_pixel(world);
    synthetic_hover(world, tip);
}

#[then("the ellipse highlights green with a dashed major-axis preview")]
fn ellipse_hover_and_axis_preview(world: &mut ApplicationWorld) {
    use crate::HeadSketchWork;
    assert!(
        world.app().owner.sketch_ellipse_axis_preview().is_some(),
        "expected dashed major-axis preview when hovering ellipse"
    );
}

#[when("the ellipse is selected and Escape exits")]
fn select_ellipse_and_escape(world: &mut ApplicationWorld) {
    let tip = ellipse_upper_extremity_pixel(world);
    synthetic_click(world, tip);
    world.escape();
    world.pump(Vec::new());
}

#[then("its major axis appears screen-vertical with an orientation glyph")]
fn ellipse_aligned_with_glyph(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[0];
    assert!(
        ellipse.major_axis()[1].abs() < 1e-5,
        "expected ellipse major axis aligned horizontally in sketch coordinates, got {:?}",
        ellipse.major_axis()
    );
    world.expect_annotation("H");
}

#[when("Undo then Redo are used")]
fn undo_then_redo(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
    world.redo();
    world.pump(Vec::new());
}

#[then("its oblique form returns followed by its aligned form and glyph")]
fn ellipse_oblique_then_aligned(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    assert!(undone.ellipses()[0].major_axis()[1].abs() > 1e-4);
    ellipse_aligned_with_glyph(world);
}

// horizontal-11
#[given("an oblique segment in the RIGHT view")]
fn verify_oblique_segment(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(!line_is_horizontal(&geometry, geometry.lines()[0].id));
}

#[when("Horizontal selects its interior")]
fn horizontal_select_line_interior(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
    let line_id = world.edited_geometry().lines()[0].id;
    let pixel = line_fraction_pixel(world, line_id, 0.25);
    synthetic_click(world, pixel);
}

#[then("it reorients screen-vertical with a Horizontal glyph and resets the selection prompt")]
fn line_reorients_and_resets(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(line_is_horizontal(&geometry, geometry.lines()[0].id));
    world.expect_annotation("H");
    world.expect_status("Horizontal: Select a line or two points");
}

#[then("Ready returns and the before and after forms are restored")]
fn ready_before_and_after_restored(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let undone = last_geometry();
    assert!(!line_is_horizontal(&undone, undone.lines()[0].id));
    let redone = world.edited_geometry();
    assert!(line_is_horizontal(&redone, redone.lines()[0].id));
}

#[when("Horizontal selects that aligned line")]
fn horizontal_select_aligned_line(world: &mut ApplicationWorld) {
    horizontal_select_line_interior(world);
}

#[then("Sketch constraint already exists is displayed")]
fn duplicate_constraint_displayed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Sketch constraint already exists");
}

#[when("Prompts is expanded")]
fn expand_prompts(world: &mut ApplicationWorld) {
    let button = world
        .run_in_window("Create Constraint", "Prompts>>")
        .center();
    synthetic_click(world, diagnostics::pointer_pixels(button));
    world.pump(Vec::new());
}

#[then("four warning-frequency choices are visible with Always show this message selected")]
fn four_frequency_choices_always_selected(world: &mut ApplicationWorld) {
    world.expect_text("Always show this message");
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::DuplicateSketchConstraint),
        PromptFrequency::AlwaysShow
    );
}

#[then(
    "the other choices offer once per operation, suppress for this session and suppress permanently"
)]
fn other_frequency_choices_visible(world: &mut ApplicationWorld) {
    world.expect_text("Show once per operation");
    world.expect_text("Suppress for this session");
    world.expect_text("Suppress permanently");
}

#[then("the existing glyph and aligned line remain without changing a preference")]
fn glyph_line_and_preference_unchanged(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert!(line_is_horizontal(&geometry, geometry.lines()[0].id));
    world.expect_annotation("H");
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::DuplicateSketchConstraint),
        PromptFrequency::AlwaysShow
    );
}

// horizontal-12
#[given("the user applies Horizontal to the independent line in this session")]
fn given_apply_horizontal_line(world: &mut ApplicationWorld) {
    horizontal_select_line_interior(world);
    world.escape();
    world.pump(Vec::new());
}

#[given("the independent line retains its Horizontal glyph")]
fn line_retains_glyph(world: &mut ApplicationWorld) {
    world.expect_annotation("H");
}

#[when("the glyph is right-clicked")]
fn right_click_horizontal_glyph(world: &mut ApplicationWorld) {
    let pos = world.exact_run_center("H");
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
}

#[then("the related line highlights blue and glyph red")]
fn glyph_context_highlights_line_and_glyph(world: &mut ApplicationWorld) {
    let context = world
        .state()
        .sketch_context
        .expect("expected glyph context menu to be open");
    assert!(context.glyph.is_some());
    world.expect_text("Delete");
}

#[when("Delete is selected")]
fn select_delete_in_glyph_menu(world: &mut ApplicationWorld) {
    let delete = diagnostics::pointer_pixels(world.run("Delete").center());
    synthetic_click(world, delete);
}

#[then("the glyph disappears while the line remains visibly in place")]
fn glyph_disappears_line_remains(world: &mut ApplicationWorld) {
    world.expect_no_annotation("H");
    let geometry = world.edited_geometry();
    assert!(line_is_horizontal(&geometry, geometry.lines()[0].id));
    assert!(geometry.constraints().is_empty());
}

#[then("the glyph returns and then disappears")]
fn glyph_returns_then_disappears(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    assert_eq!(undone.constraints().len(), 1);
    assert!(world.edited_geometry().constraints().is_empty());
    world.expect_no_annotation("H");
}

// Preselected interpolation spline handle
#[given(
    "a writable copy of `fixtures/cad/spline-interpolation/three-fit-points.opd` is open with Sketch1 being edited"
)]
fn open_spline_three_fit_points(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(
        world,
        "fixtures/cad/spline-interpolation/three-fit-points.opd",
    );
}

#[given("the user activates an oblique endpoint handle of the interpolation spline")]
fn activate_oblique_spline_handle(world: &mut ApplicationWorld) {
    let spline = world.edited_geometry().splines()[0].id();
    Client::new(world.app().owner.document_host())
        .sketch()
        .set_spline_handle(&SetSplineHandleArgs {
            sketch_index: 0,
            spline: spline.0,
            fit_point_index: 0,
            active: true,
            tangent: Some(vec![1.0, 0.5]),
            ..Default::default()
        })
        .expect("expected spline handle activation");
    world.pump(Vec::new());
    world.record_initial_sketch();
}

#[given("no sketch command is active and the handle is the only selected object")]
fn select_only_spline_handle(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    let handle = geometry.spline_handles()[0];
    let end_pos = geometry.point(handle.end()).unwrap().position;
    let pixel = sketch_pixel(world, end_pos);
    synthetic_click(world, pixel);
    let selection = world.state().sketch_selection.entities;
    assert_eq!(selection.len(), 1);
    assert_eq!(selection[0].1, handle.end());
}

#[when("the user invokes Horizontal")]
fn invoke_horizontal_command(world: &mut ApplicationWorld) {
    invoke_horizontal(world);
}

#[then("the handle becomes horizontal and the spline visibly changes shape")]
fn handle_becomes_horizontal(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let handle = geometry.spline_handles()[0];
    let spline = geometry.spline(handle.parent()).unwrap();
    let fit = geometry
        .point(spline.points()[handle.fit_index()])
        .unwrap()
        .position;
    let end = geometry.point(handle.end()).unwrap().position;
    assert!(
        (fit[1] - end[1]).abs() < 1e-6,
        "expected handle to become horizontal: fit={fit:?}, end={end:?}"
    );
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(!geometry.same_recipe(before));
}

#[then("a Horizontal constraint glyph appears at the handle")]
fn horizontal_glyph_at_handle(world: &mut ApplicationWorld) {
    world.expect_annotation("H");
}

#[when("the user exits the command and shows geometric constraints")]
fn exit_and_show_constraints(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[when("the user selects the new glyph")]
fn select_new_horizontal_glyph(world: &mut ApplicationWorld) {
    let pos = world.exact_run_center("H");
    synthetic_hover(world, pos);
    synthetic_click(world, pos);
}

#[then("the Horizontal constraint is the only selected object")]
fn horizontal_constraint_sole_selection(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .selected_sketch_picks(edit.sketch);
    assert_eq!(picks.len(), 1);
    let geometry = world.edited_geometry();
    let constraint_id = geometry
        .constraints()
        .iter()
        .find(|c| {
            matches!(
                c.relation,
                PlanarConstraint::Horizontal { .. }
                    | PlanarConstraint::EllipseAxisAlignment {
                        vertical: false,
                        ..
                    }
            )
        })
        .expect("expected Horizontal constraint")
        .id;
    assert_eq!(
        picks[0].target(),
        oblikovati_session::selection::SketchPickTarget::GeometricConstraint(constraint_id)
    );
}
