// SPDX-License-Identifier: GPL-2.0-only
//! Parallel ellipse-axis alignment, glyph context highlight, and delete/undo/redo scenarios (09–10).
use super::horizontal_fixtures::{
    line_fraction_pixel, open_fixture_with_sketch, sketch_pixel, synthetic_click, synthetic_hover,
    synthetic_right_click,
};
use super::parallel_fixtures::{
    angle_diff_deg, ellipse_major_angle_deg, expect_parallel_first_prompt, glyph_centers,
    invoke_parallel, line_angle_deg, line_midpoint_pixel, with_scratch,
};
use super::vertical_fixtures::annotation_count;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::PlanarConstraint;

fn ellipse_boundary_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let ellipse = geometry
        .ellipses()
        .first()
        .expect("expected sketch ellipse");
    let center = geometry.point(ellipse.center()).unwrap().position;
    let [u, v] = ellipse.major_axis();
    let r = ellipse.radii()[0];
    sketch_pixel(world, [center[0] + u * r, center[1] + v * r])
}

// parallel-09 & parallel-10
#[given("`fixtures/cad/parallel/fixed-line-ellipse.opd` is open with Sketch1 being edited")]
fn open_fixed_line_ellipse(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/parallel/fixed-line-ellipse.opd");
    let geometry = world.edited_geometry();
    let ellipse_id = geometry.ellipses()[0].id();
    let before = ellipse_major_angle_deg(&geometry, ellipse_id);
    with_scratch(|s| s.ellipse_before_angle = Some(before));
}

#[given("the sketch contains a free rotated ellipse and a fixed line")]
fn verify_rotated_ellipse_and_fixed_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
    assert_eq!(geometry.ellipses().len(), 1);
    let line_angle = line_angle_deg(&geometry, geometry.lines()[0].id);
    let ellipse_angle = ellipse_major_angle_deg(&geometry, geometry.ellipses()[0].id());
    assert!(angle_diff_deg(line_angle, ellipse_angle) > 10.0);
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
    );
}

#[when("the user invoke Parallel and select the fixed line")]
fn parallel_select_fixed_line(world: &mut ApplicationWorld) {
    invoke_parallel(world);
    let line_id = world.edited_geometry().lines()[0].id;
    let pixel = line_fraction_pixel(world, line_id, 0.25);
    synthetic_click(world, pixel);
}

#[when("the user select the ellipse boundary")]
fn parallel_select_ellipse_boundary(world: &mut ApplicationWorld) {
    let pixel = ellipse_boundary_pixel(world);
    synthetic_hover(world, pixel);
    synthetic_click(world, pixel);
}

#[then("the ellipse rotates and paired Parallel glyphs appear")]
fn ellipse_rotates_and_paired_glyphs(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line_angle = line_angle_deg(&geometry, geometry.lines()[0].id);
    let ellipse_angle = ellipse_major_angle_deg(&geometry, geometry.ellipses()[0].id());
    assert!(
        angle_diff_deg(line_angle, ellipse_angle) < 0.1,
        "expected ellipse major axis ({ellipse_angle:.2}) aligned with line ({line_angle:.2})"
    );
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::AxisRelation {
            perpendicular: false,
            ..
        }
    )));
    assert_eq!(annotation_count(world, "//"), 2);
}

#[then("the fixed line remains in place and the command requests its first selection again")]
fn fixed_line_in_place_and_first_prompt(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let line_now = current.lines()[0];
    let line_before = before.lines()[0];
    for i in 0..2 {
        let a = current.point(line_now.endpoints[i]).unwrap().position;
        let b = before.point(line_before.endpoints[i]).unwrap().position;
        assert!((a[0] - b[0]).hypot(a[1] - b[1]) < 1e-6);
    }
    expect_parallel_first_prompt(world);
}

#[then("Ready returns with the relation retained")]
fn ready_returns_with_relation_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::AxisRelation {
            perpendicular: false,
            ..
        }
    )));
}

// parallel-10
#[when("the user invoke Parallel and select the fixed line followed by the ellipse boundary")]
fn parallel_select_fixed_line_then_ellipse(world: &mut ApplicationWorld) {
    parallel_select_fixed_line(world);
    parallel_select_ellipse_boundary(world);
}

#[then("the ellipse major axis aligns with the fixed line and paired glyphs appear")]
fn ellipse_aligns_with_fixed_line_and_paired_glyphs(world: &mut ApplicationWorld) {
    world.expect_ready();
    ellipse_rotates_and_paired_glyphs(world);
    let geometry = world.edited_geometry();
    let after = ellipse_major_angle_deg(&geometry, geometry.ellipses()[0].id());
    with_scratch(|s| s.ellipse_after_angle = Some(after));
}

#[when("the user undo and redo the relation creation")]
fn undo_and_redo_ellipse_parallel_creation(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let undone_geom = world.edited_geometry();
    let undone_angle = ellipse_major_angle_deg(&undone_geom, undone_geom.ellipses()[0].id());
    world.redo();
    world.pump(Vec::new());
    let redone_geom = world.edited_geometry();
    let redone_angle = ellipse_major_angle_deg(&redone_geom, redone_geom.ellipses()[0].id());
    with_scratch(|s| {
        s.undone_ellipse_angle = Some(undone_angle);
        s.redone_ellipse_angle = Some(redone_angle);
    });
}

#[then("the preceding and accepted ellipse orientations return in turn")]
fn preceding_and_accepted_orientations_return(world: &mut ApplicationWorld) {
    let (before, after, undone, redone) = with_scratch(|s| {
        (
            s.ellipse_before_angle.expect("expected initial angle"),
            s.ellipse_after_angle.expect("expected aligned angle"),
            s.undone_ellipse_angle.expect("expected undone angle"),
            s.redone_ellipse_angle.expect("expected redone angle"),
        )
    });
    assert!(
        angle_diff_deg(undone, before) < 0.1,
        "expected undone angle {undone:.2} to match before {before:.2}"
    );
    assert!(
        angle_diff_deg(redone, after) < 0.1,
        "expected redone angle {redone:.2} to match after {after:.2}"
    );
    assert_eq!(annotation_count(world, "//"), 2);
}

#[when("the user right-click the isolated glyph beside the fixed line")]
fn right_click_glyph_beside_fixed_line(world: &mut ApplicationWorld) {
    let line_id = world.edited_geometry().lines()[0].id;
    let mid = line_midpoint_pixel(world, line_id);
    let centers = glyph_centers(world, "//");
    assert_eq!(centers.len(), 2, "expected two Parallel glyphs");
    let target = centers
        .into_iter()
        .min_by_key(|pos| {
            let dx = (pos[0] - mid[0]) as i64;
            let dy = (pos[1] - mid[1]) as i64;
            dx * dx + dy * dy
        })
        .expect("expected glyph beside fixed line");
    synthetic_hover(world, target);
    synthetic_right_click(world, target);
}

#[then("the fixed line and ellipse highlight blue and their corresponding glyphs highlight red")]
fn fixed_line_ellipse_blue_and_glyphs_red(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line_id = geometry.lines()[0].id;
    let ellipse_id = geometry.ellipses()[0].id();
    let glyph = world
        .state()
        .sketch_context
        .as_ref()
        .expect("expected glyph context menu open")
        .glyph
        .expect("expected isolated Parallel glyph");
    let marks = world.app().owner.sketch_constraint_marks();
    let matching: Vec<_> = marks.iter().filter(|m| m.constraint == glyph).collect();
    assert_eq!(
        matching.len(),
        2,
        "expected both paired glyphs to match context glyph (highlight red)"
    );
    for mark in matching {
        assert!(mark.related.contains(&line_id));
        assert!(mark.related.contains(&ellipse_id));
    }
    let hover = world.app().window.native.tool_hover.as_ref();
    assert!(
        matches!(
            hover,
            Some(oblikovati_viewport::ViewportSketchFeedback::Entities(h))
                if h.entities.contains(&line_id) && h.entities.contains(&ellipse_id)
        ),
        "expected fixed line and ellipse highlighted blue, got {hover:?}"
    );
}

#[then("the ellipse axis is displayed")]
fn ellipse_axis_is_displayed(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.sketch_ellipse_axis_preview().is_some(),
        "expected ellipse axis preview to be displayed"
    );
}

#[when("the user choose Delete")]
fn choose_delete_from_glyph_context(world: &mut ApplicationWorld) {
    let delete_pos = diagnostics::pointer_pixels(world.run("Delete").center());
    synthetic_click(world, delete_pos);
}

#[then("both Parallel glyphs disappear without visible geometry movement")]
fn both_parallel_glyphs_disappear_without_movement(world: &mut ApplicationWorld) {
    assert_eq!(annotation_count(world, "//"), 0);
    let geometry = world.edited_geometry();
    assert!(!geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::AxisRelation {
            perpendicular: false,
            ..
        }
    )));
    let after = with_scratch(|s| s.ellipse_after_angle.expect("expected aligned angle"));
    let now = ellipse_major_angle_deg(&geometry, geometry.ellipses()[0].id());
    assert!(angle_diff_deg(now, after) < 0.1);
}

#[then("the fixed-line lock remains visible")]
fn fixed_line_lock_remains_visible(world: &mut ApplicationWorld) {
    world.expect_annotation("Fix");
    let geometry = world.edited_geometry();
    assert!(
        geometry
            .constraints()
            .iter()
            .any(|c| matches!(c.relation, PlanarConstraint::Ground { .. }))
    );
}

#[when("the user undo and redo deletion")]
fn undo_and_redo_glyph_deletion(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let after_undo = annotation_count(world, "//");
    world.redo();
    world.pump(Vec::new());
    let after_redo = annotation_count(world, "//");
    with_scratch(|s| {
        s.undone_glyph_count = after_undo;
        s.redone_glyph_count = after_redo;
    });
}

#[then("both glyphs return and disappear in turn")]
fn both_glyphs_return_and_disappear(world: &mut ApplicationWorld) {
    let (undone, redone) = with_scratch(|s| (s.undone_glyph_count, s.redone_glyph_count));
    assert_eq!(undone, 2, "expected both Parallel glyphs to return on undo");
    assert_eq!(
        redone, 0,
        "expected both Parallel glyphs to disappear on redo"
    );
    assert_eq!(annotation_count(world, "//"), 0);
}
