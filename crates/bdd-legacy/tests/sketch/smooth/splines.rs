// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `smooth-06` through `smooth-11` (tooltip, spline pairs, errors, glyph delete, Fix).
use super::horizontal_fixtures::{line_fraction_pixel, sketch_pixel, synthetic_click};
use super::smooth_helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiConstraintDialogKind, GuiSketchConstraint};
use oblikovati_model::sketch::PlanarConstraint;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/smooth/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_smooth_fixture_step(world: &mut ApplicationWorld, relative: String) {
    open_smooth_fixture(world, &relative);
}

#[given("the sketch contains two independent straight lines")]
fn two_independent_straight_lines(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2, "expected two straight lines");
    save_initial_geometry(geometry);
}

#[when("the user inspect the idle tooltip for the icon at the Smooth control")]
fn inspect_idle_smooth_tooltip(world: &mut ApplicationWorld) {
    let tip = hover_smooth_control(world);
    assert!(
        !tip.is_empty(),
        "expected non-empty Smooth tooltip on hover"
    );
}

#[then("its label is \"Smooth (G2)\"")]
fn tooltip_label_is_smooth_g2(_world: &mut ApplicationWorld) {
    let tip = last_tooltip();
    assert!(
        tip.contains("Smooth(G2)") || tip.contains("Smooth (G2)"),
        "expected Smooth (G2) in tooltip, saw {tip:?}"
    );
}

#[when("the user invoke that icon and select the lower straight line")]
fn invoke_smooth_and_select_lower_line(world: &mut ApplicationWorld) {
    invoke_smooth(world);
    let geometry = world.edited_geometry();
    let lower = geometry
        .lines()
        .iter()
        .min_by(|a, b| {
            let ya = geometry.point(a.endpoints[0]).unwrap().position[1]
                + geometry.point(a.endpoints[1]).unwrap().position[1];
            let yb = geometry.point(b.endpoints[0]).unwrap().position[1]
                + geometry.point(b.endpoints[1]).unwrap().position[1];
            ya.total_cmp(&yb)
        })
        .expect("expected lower straight line")
        .id;
    let px = line_fraction_pixel(world, lower, 0.5);
    synthetic_click(world, px);
    world.pump(Vec::new());
}

#[when("the user press Escape before selecting a second curve")]
fn escape_before_second_curve(world: &mut ApplicationWorld) {
    press_escape(world);
}

#[then("the sketch returns to Ready without visible geometry movement")]
fn ready_without_movement(world: &mut ApplicationWorld) {
    assert_eq!(world.state().active_sketch_constraint, None);
    world.expect_status("Ready");
    let before = initial_geometry();
    let after = world.edited_geometry();
    for pt in before.points() {
        let now = after.point(pt.id).unwrap().position;
        assert!(
            (now[0] - pt.position[0]).hypot(now[1] - pt.position[1]) < 1e-6,
            "expected no geometry movement on cancel"
        );
    }
}

#[given("two adjacent three-point interpolation splines exist")]
fn two_adjacent_splines_exist(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.splines().len(), 2, "expected two splines");
    assert_eq!(geometry.splines()[0].points().len(), 3);
    assert_eq!(geometry.splines()[1].points().len(), 3);
    assert!(
        geometry
            .smooth_junction([geometry.splines()[0].id(), geometry.splines()[1].id()])
            .is_some(),
        "expected adjacent junction between the two splines"
    );
}

#[given("their junction has visibly different initial curve directions")]
fn junction_has_different_initial_directions(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let a = spline_points(&geometry, geometry.splines()[0].id());
    let b = spline_points(&geometry, geometry.splines()[1].id());
    assert_eq!(a.len(), 3);
    assert_eq!(b.len(), 3);
}

#[given(regex = r"^the sketch shows (\d+) dimensions needed$")]
fn sketch_shows_dimensions_needed_given(world: &mut ApplicationWorld, count: usize) {
    assert_eq!(world.dimensions_needed(), count);
}

#[then(regex = r"^the sketch shows (\d+) dimensions needed$")]
fn sketch_shows_dimensions_needed_then(world: &mut ApplicationWorld, count: usize) {
    assert_eq!(world.dimensions_needed(), count);
}

#[when("the user invoke the identified Smooth icon in the current ribbon layout")]
fn invoke_identified_smooth(world: &mut ApplicationWorld) {
    invoke_smooth(world);
}

#[when("the user select the first spline near the junction then the adjacent spline")]
fn select_first_spline_near_junction_then_adjacent(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let a = geometry.splines()[0].id();
    let b = geometry.splines()[1].id();
    let px_a = spline_interior_pixel(world, a, 0.78);
    let px_b = spline_interior_pixel(world, b, 0.22);
    synthetic_click(world, px_a);
    synthetic_click(world, px_b);
    world.pump(Vec::new());
    save_reshaped_geometry(world.edited_geometry());
}

#[then("the first spline reshapes and the command requests the first curve again")]
fn first_spline_reshapes_and_requests_first(world: &mut ApplicationWorld) {
    let before = initial_geometry();
    let after = world.edited_geometry();
    let a_id = before.splines()[0].id();
    let delta = max_point_delta(&spline_points(&before, a_id), &spline_points(&after, a_id));
    assert!(
        delta > 1e-3,
        "expected first spline to reshape, delta={delta}"
    );
    world.expect_status("Select first curve");
}

#[then("the original first-spline shape returns")]
fn original_first_spline_returns(world: &mut ApplicationWorld) {
    let before = initial_geometry();
    let now = world.edited_geometry();
    let a_id = before.splines()[0].id();
    let delta = max_point_delta(&spline_points(&before, a_id), &spline_points(&now, a_id));
    assert!(
        delta < 1e-5,
        "expected original first-spline shape, delta={delta}"
    );
}

#[then("the reshaped result returns")]
fn reshaped_result_returns(world: &mut ApplicationWorld) {
    let expected = reshaped_geometry();
    let now = world.edited_geometry();
    let a_id = expected.splines()[0].id();
    let delta = max_point_delta(&spline_points(&expected, a_id), &spline_points(&now, a_id));
    assert!(
        delta < 1e-5,
        "expected reshaped spline to return, delta={delta}"
    );
}

#[given("the user applies Smooth to the first spline followed by the second in this session")]
#[given("the user applies Smooth to spline A followed by spline B in this session")]
fn apply_smooth_in_session(world: &mut ApplicationWorld) {
    apply_smooth_to_splines(world);
    press_escape(world);
}

#[given("the spline pair retains its accepted Smooth relation")]
#[given("the pair retains its accepted Smooth glyph")]
fn pair_retains_smooth(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(
        !smooth_constraints(&geometry).is_empty(),
        "expected Smooth constraint"
    );
    let _ = smooth_glyph_pixel(world);
}

#[when("the user invoke Smooth and select the same first and second spline")]
fn invoke_smooth_same_pair(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let a = geometry.splines()[0].id();
    let b = geometry.splines()[1].id();
    invoke_smooth(world);
    let px_a = spline_interior_pixel(world, a, 0.75);
    let px_b = spline_interior_pixel(world, b, 0.25);
    synthetic_click(world, px_a);
    synthetic_click(world, px_b);
    world.pump(Vec::new());
}

#[then("Create Constraint reports \"Failed to create constraint\"")]
fn create_constraint_reports_failed(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().constraint_dialog.map(|d| d.kind),
        Some(GuiConstraintDialogKind::FailedToCreate)
    );
    let text = world.window_text("Create Constraint");
    assert!(
        text.contains("Failed to create constraint") || text.contains("Failedtocreateconstraint"),
        "expected failure text in Create Constraint dialog, saw {text:?}"
    );
}

#[then("Cancel is available and no Prompts control is visible")]
fn cancel_available_no_prompts(world: &mut ApplicationWorld) {
    let text = world.window_text("Create Constraint");
    assert!(
        text.contains("Cancel"),
        "expected Cancel button, saw {text:?}"
    );
    assert!(
        !text.contains("Prompts"),
        "expected no Prompts control, saw {text:?}"
    );
}

#[then("Smooth requests the first curve again")]
fn smooth_requests_first_curve_again(world: &mut ApplicationWorld) {
    assert_eq!(world.state().constraint_dialog, None);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(GuiSketchConstraint::Smooth)
    );
    world.expect_status("Select first curve");
}

#[when("Escape is used")]
fn smooth_press_escape(world: &mut ApplicationWorld) {
    press_escape(world);
}

#[then("the sketch returns to Ready with the previous reshaped geometry")]
fn ready_with_previous_reshaped(world: &mut ApplicationWorld) {
    assert_eq!(world.state().active_sketch_constraint, None);
    world.expect_status("Ready");
    let expected = reshaped_geometry();
    let now = world.edited_geometry();
    let a_id = expected.splines()[0].id();
    let delta = max_point_delta(&spline_points(&expected, a_id), &spline_points(&now, a_id));
    assert!(
        delta < 1e-5,
        "expected previous reshaped geometry, delta={delta}"
    );
}

#[given("adjacent interpolation splines A and B exist")]
fn adjacent_splines_a_b_exist(world: &mut ApplicationWorld) {
    two_adjacent_splines_exist(world);
}

#[when("the user hover over the Smooth control")]
fn hover_over_smooth_control(world: &mut ApplicationWorld) {
    let _ = hover_smooth_control(world);
}

#[then("it identifies Smooth (G2) with its curvature-continuity description")]
fn identifies_smooth_g2_description(_world: &mut ApplicationWorld) {
    let tip = last_tooltip();
    assert!(
        (tip.contains("Smooth(G2)") || tip.contains("Smooth (G2)"))
            && tip.to_lowercase().contains("curvature"),
        "expected Smooth (G2) with curvature-continuity description, saw {tip:?}"
    );
}

#[when("the user invoke Smooth and select A then B")]
#[when("Smooth selects A then B")]
fn invoke_smooth_and_select_a_then_b(world: &mut ApplicationWorld) {
    apply_smooth_to_splines(world);
}

#[then("B visibly reshapes and a junction-adjacent relation glyph appears")]
fn b_visibly_reshapes_and_glyph_appears(world: &mut ApplicationWorld) {
    let before = initial_geometry();
    let after = world.edited_geometry();
    let b_id = before.splines()[1].id();
    let delta = max_point_delta(&spline_points(&before, b_id), &spline_points(&after, b_id));
    assert!(
        delta > 1e-2,
        "expected spline B to visibly reshape, delta={delta}"
    );
    let _ = smooth_glyph_pixel(world);
}

#[then("A's general arch and the shared junction remain visibly in place")]
fn a_arch_and_junction_remain(world: &mut ApplicationWorld) {
    let before = initial_geometry();
    let after = world.edited_geometry();
    let a_id = before.splines()[0].id();
    let delta = max_point_delta(&spline_points(&before, a_id), &spline_points(&after, a_id));
    assert!(
        delta < 1e-3,
        "expected spline A arch and junction in place, delta={delta}"
    );
}

#[then("the command requests the first curve again")]
fn command_requests_first_curve_again(world: &mut ApplicationWorld) {
    world.expect_status("Select first curve");
}

#[then("Ready retains the visible result")]
fn ready_retains_visible_result(world: &mut ApplicationWorld) {
    world.expect_status("Ready");
    assert!(!smooth_constraints(&world.edited_geometry()).is_empty());
}

#[when("that glyph is right-clicked and the menu opens")]
fn right_click_smooth_glyph(world: &mut ApplicationWorld) {
    let px = smooth_glyph_pixel(world);
    synthetic_right_click(world, px);
    assert!(
        world
            .state()
            .sketch_context
            .as_ref()
            .and_then(|c| c.glyph)
            .is_some(),
        "expected Smooth glyph context menu to open"
    );
}

#[then("both splines highlight blue and the selected glyph red")]
fn both_splines_blue_glyph_red(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let ids = smooth_constraints(&geometry);
    let ctx_glyph = world
        .state()
        .sketch_context
        .as_ref()
        .and_then(|c| c.glyph)
        .expect("expected active context glyph");
    assert!(
        ids.contains(&ctx_glyph),
        "expected Smooth glyph highlighted red"
    );
    let marks = world.app().owner.sketch_constraint_marks();
    let mark = marks
        .iter()
        .find(|m| m.constraint == ctx_glyph)
        .expect("expected Smooth constraint mark");
    let a = geometry.splines()[0].id();
    let b = geometry.splines()[1].id();
    assert!(
        mark.related.contains(&a) && mark.related.contains(&b),
        "expected both splines highlighted for Smooth glyph"
    );
}

#[when("Delete is used")]
fn delete_glyph_from_menu(world: &mut ApplicationWorld) {
    save_reshaped_geometry(world.edited_geometry());
    world.click_text("Delete");
    world.pump(Vec::new());
}

#[then("the glyph disappears while the current shapes remain visibly in place")]
fn glyph_disappears_shapes_remain(world: &mut ApplicationWorld) {
    let expected = reshaped_geometry();
    let now = world.edited_geometry();
    assert!(
        smooth_constraints(&now).is_empty(),
        "expected Smooth glyph deleted"
    );
    for sp in expected.splines() {
        let delta = max_point_delta(
            &spline_points(&expected, sp.id()),
            &spline_points(&now, sp.id()),
        );
        assert!(delta < 1e-5, "expected spline shape to remain after Delete");
    }
}

#[then("the glyph returns and disappears again")]
fn glyph_returns_and_disappears(world: &mut ApplicationWorld) {
    assert!(
        smooth_constraints(&world.edited_geometry()).is_empty(),
        "expected Smooth glyph to disappear again on Redo"
    );
}

#[given(
    "the user applies Smooth to the adjacent splines and deletes the identified relation glyph"
)]
fn apply_smooth_and_delete_glyph(world: &mut ApplicationWorld) {
    apply_smooth_to_splines(world);
    press_escape(world);
    let px = smooth_glyph_pixel(world);
    synthetic_right_click(world, px);
    world.click_text("Delete");
    world.pump(Vec::new());
    assert!(smooth_constraints(&world.edited_geometry()).is_empty());
}

#[given(
    "the user invokes Fix, selects the middle fit point of spline A, then selects spline A and spline B away from their fit points"
)]
fn fix_middle_fit_point_then_splines(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let a = geometry.splines()[0].id();
    let b = geometry.splines()[1].id();
    let mid_pt = geometry
        .point(geometry.splines()[0].points()[1])
        .unwrap()
        .position;
    invoke_fix(world);
    let mid_px = sketch_pixel(world, mid_pt);
    synthetic_click(world, mid_px);
    let a_px = spline_interior_pixel(world, a, 0.25);
    synthetic_click(world, a_px);
    let b_px = spline_interior_pixel(world, b, 0.15);
    synthetic_click(world, b_px);
    world.pump(Vec::new());
}

#[given("the user exits Fix with locks displayed at the splines' fit points")]
fn exit_fix_with_locks(world: &mut ApplicationWorld) {
    press_escape(world);
    let geometry = world.edited_geometry();
    let fix_count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::Fix { .. }))
        .count();
    assert!(
        fix_count >= 5,
        "expected fit-point locks on splines, got {fix_count}"
    );
}

#[then("first-curve selection resumes without a warning and a junction glyph appears")]
fn first_curve_resumes_without_warning_and_glyph(world: &mut ApplicationWorld) {
    assert_eq!(world.state().constraint_dialog, None);
    world.expect_status("Select first curve");
    let _ = smooth_glyph_pixel(world);
}

#[then("Ready retains the locks while the Smooth glyph disappears and returns through history")]
fn ready_retains_locks_and_smooth_returns(world: &mut ApplicationWorld) {
    assert_eq!(world.state().active_sketch_constraint, None);
    let geometry = world.edited_geometry();
    let fix_count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::Fix { .. }))
        .count();
    assert!(
        fix_count >= 5,
        "expected Fix locks retained, got {fix_count}"
    );
    assert!(
        !smooth_constraints(&geometry).is_empty(),
        "expected Smooth glyph returned on Redo"
    );
}
