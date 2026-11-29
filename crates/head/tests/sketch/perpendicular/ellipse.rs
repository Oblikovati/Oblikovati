// SPDX-License-Identifier: GPL-2.0-only
//! Perpendicular ellipse major-axis, duplicate prompt, and glyph deletion scenarios (08–10).
use super::horizontal_fixtures::{
    line_fraction_pixel, synthetic_click, synthetic_hover, synthetic_right_click,
};
use super::perpendicular_fixtures::{
    ellipse_boundary_pixel, invoke_perpendicular, line_unit_dir, perpendicular_glyph_count,
    record_undo_redo_geometries, record_undo_redo_glyph_counts, undo_redo_geometries,
    undo_redo_glyph_counts,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchAxisOperand};

fn ellipse_major_axis_perpendicular_to_line(geometry: &Sketch2D) -> bool {
    let line = geometry.lines()[0];
    let ellipse = geometry.ellipses()[0];
    let dir = line_unit_dir(geometry, line.id);
    let axis = ellipse.major_axis();
    let len = axis[0].hypot(axis[1]);
    if len <= 1e-9 {
        return false;
    }
    let dot = (dir[0] * (axis[0] / len) + dir[1] * (axis[1] / len)).abs();
    dot < 1e-3
}

fn has_ellipse_perpendicular_relation(geometry: &Sketch2D) -> bool {
    let line = geometry.lines()[0].id;
    let ellipse = geometry.ellipses()[0].id();
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::AxisRelation {
                axes,
                perpendicular: true
            } if axes.contains(&SketchAxisOperand::Line { line })
                && axes.contains(&SketchAxisOperand::Ellipse {
                    ellipse,
                    major_axis: true,
                })
        )
    })
}

fn select_fixed_line_then_ellipse(world: &mut ApplicationWorld) {
    invoke_perpendicular(world);
    let line = world.edited_geometry().lines()[0].id;
    let line_px = line_fraction_pixel(world, line, 0.35);
    let ellipse_px = ellipse_boundary_pixel(world);
    synthetic_click(world, line_px);
    synthetic_click(world, ellipse_px);
}

// perpendicular-08
#[given("the sketch contains a free rotated ellipse and a fixed line")]
fn verify_free_ellipse_and_fixed_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
    assert_eq!(geometry.ellipses().len(), 1);
    assert!(
        !ellipse_major_axis_perpendicular_to_line(&geometry),
        "expected initially rotated nonperpendicular ellipse"
    );
}

#[when(
    "the user invoke Perpendicular and select the lower fixed line followed by the ellipse boundary"
)]
#[when("the user invoke Perpendicular and select the fixed line then ellipse boundary")]
#[when("the user invoke Perpendicular and select the line then ellipse again")]
fn invoke_perpendicular_line_then_ellipse(world: &mut ApplicationWorld) {
    select_fixed_line_then_ellipse(world);
}

#[then("the ellipse rotates and paired Perpendicular glyphs appear")]
fn ellipse_rotates_and_paired_glyphs_appear(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        ellipse_major_axis_perpendicular_to_line(&geometry),
        "expected ellipse major axis perpendicular to fixed line"
    );
    assert!(has_ellipse_perpendicular_relation(&geometry));
    assert_eq!(
        perpendicular_glyph_count(world),
        2,
        "expected paired Perpendicular glyphs"
    );
}

#[then("the fixed line remains visibly in place")]
fn fixed_line_remains_in_place(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let line = before.lines()[0];
    for ep in line.endpoints {
        let p0 = before.point(ep).unwrap().position;
        let p1 = current.point(ep).unwrap().position;
        assert!(
            (p0[0] - p1[0]).abs() < 1e-6 && (p0[1] - p1[1]).abs() < 1e-6,
            "expected fixed line endpoint {ep:?} unchanged"
        );
    }
}

#[then("the command requests its first line or ellipse axis again")]
fn command_requests_first_line_or_ellipse_axis_again(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(oblikovati_gui::GuiSketchConstraint::Perpendicular)
    );
    world.expect_status("Perpendicular: Select first line or ellipse axis");
}

#[then("Ready returns with the accepted relation retained")]
#[then("Ready returns and the accepted relation remains")]
fn ready_returns_with_accepted_relation(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert!(has_ellipse_perpendicular_relation(&geometry));
    assert!(ellipse_major_axis_perpendicular_to_line(&geometry));
}

// perpendicular-09
#[then("the accepted major-axis relation remains")]
fn accepted_major_axis_relation_remains(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert!(has_ellipse_perpendicular_relation(&geometry));
    assert!(ellipse_major_axis_perpendicular_to_line(&geometry));
}

#[when("the user undo and redo its creation")]
fn undo_and_redo_creation(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let undone = world.edited_geometry();
    world.redo();
    world.pump(Vec::new());
    let redone = world.edited_geometry();
    record_undo_redo_geometries(undone, redone);
}

#[then("the preceding and accepted ellipse orientations return in turn")]
fn preceding_and_accepted_orientations_return(world: &mut ApplicationWorld) {
    let (undone, redone) = undo_redo_geometries();
    assert!(
        !ellipse_major_axis_perpendicular_to_line(&undone),
        "expected original rotated orientation after undo"
    );
    assert!(
        ellipse_major_axis_perpendicular_to_line(&redone),
        "expected perpendicular orientation after redo"
    );
    assert!(has_ellipse_perpendicular_relation(&world.edited_geometry()));
}

#[when("the user expand Prompts")]
fn expand_prompts(world: &mut ApplicationWorld) {
    let btn = diagnostics::pointer_pixels(
        world
            .run_in_window("Create Constraint", "Prompts>>")
            .center(),
    );
    synthetic_click(world, btn);
    synthetic_hover(world, btn);
}

#[then("four message-frequency choices are visible with Always show this message selected")]
fn four_message_frequency_choices_visible(world: &mut ApplicationWorld) {
    world.expect_text("Always show this message");
    world.expect_text("Show once per operation");
    world.expect_text("Suppress for this session");
    world.expect_text("Suppress permanently");
    assert!(world.radio_selected("Always show this message"));
}

#[when("the user leave that option unchanged and click Cancel then press Escape")]
fn leave_unchanged_cancel_escape(world: &mut ApplicationWorld) {
    let cancel = world.run_in_window("Create Constraint", "Cancel").center();
    synthetic_click(world, diagnostics::pointer_pixels(cancel));
    assert!(
        diagnostics::window_geometry("Create Constraint").is_none(),
        "expected Create Constraint to close after clicking Cancel at {cancel:?}, dialog state: {:?}",
        world.state().constraint_dialog
    );
    world.escape();
    world.pump(Vec::new());
}

// perpendicular-10
#[when("the user right-click the isolated glyph beside the line")]
fn right_click_isolated_glyph_beside_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line_id = geometry.lines()[0].id;
    let line_mid = super::horizontal_fixtures::line_fraction_pixel(world, line_id, 0.5);
    let glyph_center = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == 0 && run.text == "Perp")
        .min_by_key(|run| {
            let c = diagnostics::pointer_pixels(run.center());
            let dx = i64::from(c[0] - line_mid[0]);
            let dy = i64::from(c[1] - line_mid[1]);
            dx * dx + dy * dy
        })
        .expect("expected Perpendicular glyph beside the line")
        .center();
    synthetic_right_click(world, diagnostics::pointer_pixels(glyph_center));
}

#[then("the line and ellipse highlight blue and both corresponding glyphs highlight red")]
fn line_and_ellipse_blue_and_glyphs_red(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line_id = geometry.lines()[0].id;
    let ellipse_id = geometry.ellipses()[0].id();
    let state = world.state();
    let context = state
        .sketch_context
        .as_ref()
        .expect("expected open glyph context");
    let glyph_id = context.glyph.expect("expected active glyph id in context");
    let matching_marks: Vec<_> = world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|m| m.constraint == glyph_id && m.text == "Perp")
        .collect();
    assert_eq!(
        matching_marks.len(),
        2,
        "expected both corresponding Perpendicular glyphs highlighted"
    );
    for m in &matching_marks {
        assert!(m.related.contains(&line_id));
        assert!(m.related.contains(&ellipse_id));
    }
    let white_perp_runs = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == 0 && run.text == "Perp" && run.color == [255, 255, 255])
        .count();
    assert_eq!(
        white_perp_runs, 2,
        "expected both Perpendicular glyphs rendered highlighted red"
    );
}

#[then("the ellipse axis is displayed")]
fn ellipse_axis_is_displayed(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.sketch_ellipse_axis_preview().is_some(),
        "expected ellipse axis preview while glyph context is open"
    );
}

#[when("the user choose Delete")]
fn choose_delete_from_glyph_menu(world: &mut ApplicationWorld) {
    let delete = world.run("Delete").center();
    synthetic_click(world, diagnostics::pointer_pixels(delete));
}

#[then("both Perpendicular glyphs disappear without visible geometry displacement")]
fn both_perpendicular_glyphs_disappear(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        !has_ellipse_perpendicular_relation(&geometry),
        "expected Perpendicular constraint removed"
    );
    assert!(
        ellipse_major_axis_perpendicular_to_line(&geometry),
        "expected no geometry displacement on constraint deletion"
    );
    assert_eq!(
        perpendicular_glyph_count(world),
        0,
        "expected both Perpendicular glyphs to disappear"
    );
}

#[then("the fixed-line lock remains visible")]
fn fixed_line_lock_remains_visible(world: &mut ApplicationWorld) {
    world.expect_annotation("Fix");
}

#[when("the user undo and redo removal")]
fn undo_and_redo_removal(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let undone_count = perpendicular_glyph_count(world);
    world.redo();
    world.pump(Vec::new());
    let redone_count = perpendicular_glyph_count(world);
    record_undo_redo_glyph_counts(undone_count, redone_count);
}

#[then("both glyphs return and disappear in turn")]
fn both_glyphs_return_and_disappear(world: &mut ApplicationWorld) {
    let (undone_count, redone_count) = undo_redo_glyph_counts();
    assert_eq!(undone_count, 2, "expected both glyphs to return on undo");
    assert_eq!(redone_count, 0, "expected both glyphs to disappear on redo");
    assert_eq!(perpendicular_glyph_count(world), 0);
}
