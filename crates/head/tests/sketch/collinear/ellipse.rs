// SPDX-License-Identifier: GPL-2.0-only
//! Collinear ellipse-axis conflict and glyph-removal scenarios (collinear-09, 10, 11).
use super::collinear_fixtures::invoke_collinear;
use super::horizontal_fixtures::{
    last_geometry, line_fraction_pixel, open_fixture_with_sketch, set_last_geometry, sketch_pixel,
    synthetic_click, synthetic_hover, synthetic_right_click,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::application_prompts::{ApplicationPrompt, PromptFrequency};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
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

fn ellipse_major_axis(geometry: &Sketch2D) -> [f64; 2] {
    geometry.ellipses()[0].major_axis()
}

fn line_endpoints(geometry: &Sketch2D, id: SketchEntityId) -> ([f64; 2], [f64; 2]) {
    let line = geometry.line(id).expect("expected sketch line");
    (
        geometry.point(line.endpoints[0]).unwrap().position,
        geometry.point(line.endpoints[1]).unwrap().position,
    )
}

fn axis_angle(axis: [f64; 2]) -> f64 {
    axis[1].atan2(axis[0])
}

fn mark_pixel(world: &mut ApplicationWorld, text: &str, nearest_to: Option<[f64; 2]>) -> [i32; 2] {
    let Some(target) = nearest_to else {
        return world.exact_run_center(text);
    };
    let target_px = sketch_pixel(world, target);
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == text)
        .map(|run| diagnostics::pointer_pixels(run.center()))
        .min_by_key(|px| {
            let dx = (px[0] - target_px[0]) as i64;
            let dy = (px[1] - target_px[1]) as i64;
            dx * dx + dy * dy
        })
        .unwrap_or_else(|| panic!("expected rendered glyph {text:?} near {target_px:?}"))
}

fn select_fixed_line_then_ellipse(world: &mut ApplicationWorld) {
    invoke_collinear(world);
    let line_id = world.edited_geometry().lines()[0].id;
    let line_px = line_fraction_pixel(world, line_id, 0.25);
    let ellipse_px = ellipse_boundary_pixel(world);
    synthetic_click(world, line_px);
    synthetic_click(world, ellipse_px);
}

// collinear-09
#[given("`fixtures/cad/collinear/ellipse-conflict.opd` is open with Sketch1 being edited")]
fn open_ellipse_conflict(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/ellipse-conflict.opd");
}

#[given("the fixed line is oblique and the ellipse major axis has a Horizontal relation")]
fn verify_ellipse_conflict_fixture(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
    assert_eq!(geometry.ellipses().len(), 1);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
    );
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::EllipseAxisAlignment {
            major_axis: true,
            vertical: false,
            ..
        }
    )));
}

#[when("the user invoke Collinear and select the fixed line then the ellipse boundary")]
fn invoke_collinear_fixed_line_then_ellipse(world: &mut ApplicationWorld) {
    select_fixed_line_then_ellipse(world);
}

#[then("Create Constraint reports that the sketch would be over-constrained")]
fn verify_over_constrained_dialog(world: &mut ApplicationWorld) {
    world.expect_text("Create Constraint");
    world.expect_text("Adding this constraint will over-constrain the sketch");
}

#[when("the user expand Prompts")]
fn expand_prompts_in_constraint_dialog(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(world.run("Prompts >>").center());
    synthetic_hover(world, pos);
    synthetic_click(world, pos);
    // Trigger one ImGui frame after local toggle so always_auto_resize expands the modal.
    synthetic_hover(world, [pos[0] + 1, pos[1]]);
}

#[then("four prompt-frequency choices are visible with Always selected")]
fn verify_four_prompt_frequency_choices(world: &mut ApplicationWorld) {
    world.expect_text("Always show this message");
    world.expect_text("Show once per operation");
    world.expect_text("Suppress for this session");
    world.expect_text("Suppress permanently");
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::OverConstrainedSketch),
        PromptFrequency::AlwaysShow
    );
}

#[when("the user remove the ellipse major-axis Horizontal relation")]
fn remove_ellipse_horizontal_relation(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    let pos = mark_pixel(world, "H", None);
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
    let delete = diagnostics::pointer_pixels(world.run("Delete").center());
    synthetic_click(world, delete);
    assert!(!world.edited_geometry().constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::EllipseAxisAlignment {
                major_axis: true,
                vertical: false,
                ..
            }
        )
    }));
}

#[when("the user repeat the fixed-line and ellipse selection")]
fn repeat_fixed_line_and_ellipse_selection(world: &mut ApplicationWorld) {
    select_fixed_line_then_ellipse(world);
}

#[then("the ellipse rotates and Collinear glyphs appear")]
fn verify_ellipse_rotates_and_collinear_glyphs(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let before_angle = axis_angle(ellipse_major_axis(before));
    let after_angle = axis_angle(ellipse_major_axis(&current));
    assert!(
        (after_angle - before_angle).abs() > 0.1,
        "expected ellipse major axis to rotate: before={before_angle}, after={after_angle}"
    );
    assert!(
        current
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::AxisCollinear { .. }))
    );
    let col_marks: Vec<_> = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.text == "Col")
        .collect();
    assert_eq!(col_marks.len(), 2, "expected paired Collinear glyphs");
    world.expect_annotation("Col");
}

#[then("the fixed line remains in place")]
fn verify_fixed_line_in_place(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let id = current.lines()[0].id;
    let (ba, bb) = line_endpoints(before, id);
    let (ca, cb) = line_endpoints(&current, id);
    assert!((ca[0] - ba[0]).hypot(ca[1] - ba[1]) < 1e-5);
    assert!((cb[0] - bb[0]).hypot(cb[1] - bb[1]) < 1e-5);
}

#[when("the user exit and undo then redo")]
fn exit_and_undo_then_redo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
    world.redo();
    world.pump(Vec::new());
}

#[then("the preceding ellipse orientation and accepted Collinear alignment return in turn")]
fn verify_ellipse_undo_redo_alignment(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    let redone = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let a_before = axis_angle(ellipse_major_axis(before));
    let a_undone = axis_angle(ellipse_major_axis(&undone));
    let a_redone = axis_angle(ellipse_major_axis(&redone));
    assert!(
        (a_undone - a_before).abs() < 1e-4,
        "expected undone orientation {a_undone} to match initial {a_before}"
    );
    assert!(
        (a_redone - a_before).abs() > 0.1,
        "expected redone orientation {a_redone} to restore collinear alignment"
    );
    assert!(
        redone
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::AxisCollinear { .. }))
    );
}

// collinear-10 & collinear-11
#[given("`fixtures/cad/collinear/ellipse-related.opd` is open with Sketch1 being edited")]
fn open_ellipse_related(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/collinear/ellipse-related.opd");
}

#[given("the fixed line and ellipse major axis have a retained Collinear relation")]
fn verify_retained_collinear_relation(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::AxisCollinear { .. }))
    );
}

#[given("a nearby Horizontal relation glyph is visible")]
#[given("the ellipse major-axis Collinear relation and nearby Horizontal glyph are visible")]
fn show_all_constraints_for_ellipse_related(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    world.expect_annotation("H");
    world.expect_annotation("Col");
    world.expect_annotation("Fix");
    set_last_geometry(world.edited_geometry());
}

#[when("the user right-click the isolated Collinear glyph on the fixed line")]
fn right_click_isolated_collinear_glyph_on_fixed_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (a, b) = line_endpoints(&geometry, geometry.lines()[0].id);
    let target = [a[0] + (b[0] - a[0]) * 0.25, a[1] + (b[1] - a[1]) * 0.25];
    let pos = mark_pixel(world, "Col", Some(target));
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
}

#[then("the fixed line and ellipse are highlighted blue")]
fn verify_fixed_line_and_ellipse_highlighted(world: &mut ApplicationWorld) {
    let context = world
        .state()
        .sketch_context
        .expect("expected glyph context menu to be open");
    let glyph = context.glyph.expect("expected glyph id in context menu");
    let marks = world.app().owner.sketch_constraint_marks();
    let mark = marks
        .iter()
        .find(|m| m.constraint == glyph)
        .expect("expected matching Collinear mark");
    let geometry = world.edited_geometry();
    assert!(mark.related.contains(&geometry.lines()[0].id));
    assert!(mark.related.contains(&geometry.ellipses()[0].id()));
}

#[then("the two corresponding Collinear glyphs are highlighted red")]
fn verify_both_collinear_glyphs_highlighted_red(world: &mut ApplicationWorld) {
    let glyph = world
        .state()
        .sketch_context
        .and_then(|ctx| ctx.glyph)
        .expect("expected active glyph context");
    let matching = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.constraint == glyph && m.text == "Col")
        .count();
    assert_eq!(
        matching, 2,
        "expected two paired Collinear glyphs highlighted"
    );
    world.expect_text("Delete");
}

#[when("the user choose Delete")]
fn choose_delete_from_context_menu(world: &mut ApplicationWorld) {
    let delete = diagnostics::pointer_pixels(world.run("Delete").center());
    synthetic_click(world, delete);
}

#[then("both Collinear glyphs disappear without visible geometry movement")]
fn verify_collinear_glyphs_deleted_without_movement(world: &mut ApplicationWorld) {
    let before = last_geometry();
    let current = world.edited_geometry();
    assert!(
        !current
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::AxisCollinear { .. }))
    );
    assert!(
        !world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.text == "Col")
    );
    let a_before = axis_angle(ellipse_major_axis(&before));
    let a_after = axis_angle(ellipse_major_axis(&current));
    assert!((a_after - a_before).abs() < 1e-5);
}

#[then("the neighboring Horizontal glyph and fixed-line lock remain visible")]
fn verify_neighboring_horizontal_and_fix_remain(world: &mut ApplicationWorld) {
    world.expect_annotation("H");
    world.expect_annotation("Fix");
}

#[when("the user undo then redo removal")]
fn undo_then_redo_removal(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
    world.redo();
    world.pump(Vec::new());
}

#[then("the Collinear glyphs return and disappear in turn")]
fn verify_collinear_glyphs_undo_redo(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    let redone = world.edited_geometry();
    assert!(
        undone
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::AxisCollinear { .. }))
    );
    assert!(
        !redone
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::AxisCollinear { .. }))
    );
    assert!(
        !world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.text == "Col")
    );
}

// collinear-11
#[when("the user right-click the nearby Horizontal glyph and choose Delete")]
fn right_click_nearby_horizontal_and_delete(world: &mut ApplicationWorld) {
    let pos = mark_pixel(world, "H", None);
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
    let delete = diagnostics::pointer_pixels(world.run("Delete").center());
    synthetic_click(world, delete);
}

#[then("the Horizontal glyph disappears while the ellipse remains aligned")]
fn verify_horizontal_removed_ellipse_aligned(world: &mut ApplicationWorld) {
    let before = last_geometry();
    let current = world.edited_geometry();
    assert!(
        !current
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineHorizontal { .. }))
    );
    assert!(
        !world
            .app()
            .owner
            .sketch_constraint_marks()
            .iter()
            .any(|m| m.text == "H")
    );
    let a_before = axis_angle(ellipse_major_axis(&before));
    let a_after = axis_angle(ellipse_major_axis(&current));
    assert!((a_after - a_before).abs() < 1e-5);
}

#[then("the intended Collinear glyph remains visible")]
fn verify_collinear_glyph_remains_visible(world: &mut ApplicationWorld) {
    world.expect_annotation("Col");
    assert!(
        world
            .edited_geometry()
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::AxisCollinear { .. }))
    );
}

#[then("the Horizontal glyph returns and the Collinear relation remains visible")]
fn verify_horizontal_returns_and_collinear_remains(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.expect_annotation("H");
    world.expect_annotation("Col");
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::LineHorizontal { .. }))
    );
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::AxisCollinear { .. }))
    );
}
