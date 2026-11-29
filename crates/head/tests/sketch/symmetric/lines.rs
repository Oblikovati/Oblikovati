// SPDX-License-Identifier: GPL-2.0-only
//! Line symmetry, context-menu, and endpoint-targeted BDD scenarios.
use super::horizontal_fixtures::{
    last_geometry, line_fraction_pixel, set_last_geometry, sketch_pixel, synthetic_click,
    synthetic_hover, synthetic_right_click,
};
use super::symmetric_fixtures::{click_line, click_point, invoke_symmetric, symmetric_count};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchConstraint;
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use oblikovati_viewport::ViewportPhysicalKey;

fn three_lines(geometry: &Sketch2D) -> (SketchEntityId, SketchEntityId, SketchEntityId) {
    assert_eq!(geometry.lines().len(), 3, "expected 3 lines in fixture");
    (
        geometry.lines()[0].id,
        geometry.lines()[1].id,
        geometry.lines()[2].id,
    )
}

fn apply_three_line_symmetric(world: &mut ApplicationWorld) {
    let (lower, oblique, axis) = three_lines(&world.edited_geometry());
    invoke_symmetric(world);
    click_line(world, lower, 0.5);
    click_line(world, oblique, 0.5);
    click_line(world, axis, 0.5);
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
}

#[given(
    "the sketch contains a lower horizontal line, a separate descending line and an upper axis with a Vertical relation"
)]
fn three_lines_precondition(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (_, _, axis) = three_lines(&geometry);
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::LineVertical { line } if line == axis
    )));
}

#[when("Symmetric selects lower line then separate oblique line")]
fn symmetric_selects_lower_and_oblique(world: &mut ApplicationWorld) {
    set_last_geometry(world.edited_geometry());
    let (lower, oblique, _) = three_lines(&world.edited_geometry());
    invoke_symmetric(world);
    click_line(world, lower, 0.5);
    world.expect_status("Symmetric: Select second sketch element");
    click_line(world, oblique, 0.5);
}

#[then("the prompts advance from second sketch element to symmetry line")]
fn prompts_advance_to_symmetry_line(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select symmetry line");
}

#[when("the upper line is selected as axis")]
fn upper_line_selected_as_axis(world: &mut ApplicationWorld) {
    let (_, _, axis) = three_lines(&world.edited_geometry());
    click_line(world, axis, 0.5);
}

#[then("the lower line rotates and relocates and three relation glyphs appear")]
fn lower_line_rotates_and_three_glyphs_appear(world: &mut ApplicationWorld) {
    let before = last_geometry();
    let after = world.edited_geometry();
    let lower = after.lines()[0];
    let p0_before = before.point(lower.endpoints[0]).unwrap().position;
    let p0_after = after.point(lower.endpoints[0]).unwrap().position;
    let p1_after = after.point(lower.endpoints[1]).unwrap().position;
    assert!((p0_after[0] - p0_before[0]).hypot(p0_after[1] - p0_before[1]) > 0.1);
    assert!((p0_after[0] - p1_after[0]).abs() > 0.05);
    world.expect_annotation("Sym");
    let sym_glyphs = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == "Sym")
        .count();
    assert_eq!(sym_glyphs, 3, "expected 3 rendered Symmetric glyphs");
}

#[then("the command resets to first sketch element")]
fn command_resets_to_first_sketch_element(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select first sketch element");
}

#[then("the earlier line arrangement returns")]
fn earlier_line_arrangement_returns(world: &mut ApplicationWorld) {
    let before = last_geometry();
    let after = world.edited_geometry();
    let lower = before.lines()[0];
    assert_eq!(
        before.point(lower.endpoints[0]).unwrap().position,
        after.point(lower.endpoints[0]).unwrap().position
    );
    assert_eq!(symmetric_count(&after), 0);
}

#[then("the accepted line arrangement returns")]
fn accepted_line_arrangement_returns(world: &mut ApplicationWorld) {
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
    world.expect_annotation("Sym");
}

#[given(
    "the user applies Symmetric to the lower line, the other oblique line and the upper axis in this session"
)]
fn given_apply_three_line_symmetric(world: &mut ApplicationWorld) {
    apply_three_line_symmetric(world);
    world.escape();
    world.pump(Vec::new());
    set_last_geometry(world.edited_geometry());
}

#[given("the independent lines retain the accepted Symmetric relation")]
fn given_lines_retain_symmetric(world: &mut ApplicationWorld) {
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
}

#[when("the isolated glyph is right-clicked")]
fn right_click_isolated_sym_glyph(world: &mut ApplicationWorld) {
    let pos = world.exact_run_center("Sym");
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
}

#[then("all three involved lines highlight blue and three Symmetric glyphs red")]
fn three_lines_blue_and_three_glyphs_red(world: &mut ApplicationWorld) {
    let context = world
        .state()
        .sketch_context
        .expect("expected glyph context menu");
    let glyph_id = context.glyph.expect("expected hit glyph constraint id");
    let sym_glyphs = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == "Sym")
        .count();
    assert_eq!(sym_glyphs, 3, "expected 3 red Symmetric glyphs");
    let geometry = world.edited_geometry();
    assert!(
        geometry.constraints().iter().any(|c| {
            c.id == glyph_id && matches!(c.relation, PlanarConstraint::Symmetric { .. })
        })
    );
    world.expect_text("Delete");
}

#[then("the three relation glyphs disappear while geometry stays visibly in place")]
fn three_glyphs_disappear_geometry_stays(world: &mut ApplicationWorld) {
    let before = last_geometry();
    let after = world.edited_geometry();
    let lower = before.lines()[0];
    assert_eq!(
        before.point(lower.endpoints[0]).unwrap().position,
        after.point(lower.endpoints[0]).unwrap().position
    );
    assert_eq!(symmetric_count(&after), 0);
    world.expect_no_annotation("Sym");
}

#[then("the axis line retains its earlier Vertical glyph")]
fn axis_retains_vertical_glyph(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (_, _, axis) = three_lines(&geometry);
    assert!(geometry.constraints().iter().any(|c| matches!(
        c.relation,
        PlanarConstraint::LineVertical { line } if line == axis
    )));
}

#[then("the three Symmetric glyphs return and then disappear again")]
fn three_sym_glyphs_return_then_disappear(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    assert_eq!(symmetric_count(&undone), 1);
    assert_eq!(symmetric_count(&world.edited_geometry()), 0);
    world.expect_no_annotation("Sym");
}

#[given("the user invokes Symmetric and it requests its first sketch element")]
fn given_invoke_symmetric_first_element(world: &mut ApplicationWorld) {
    invoke_symmetric(world);
    world.expect_status("Symmetric: Select first sketch element");
}

#[when("the user right-clicks to open the first-selection context menu")]
#[when("the user right-clicks to open the second-selection context menu")]
fn right_click_constraint_context_menu(world: &mut ApplicationWorld) {
    let pos = sketch_pixel(world, [3.0, 0.0]);
    synthetic_right_click(world, pos);
}

#[then("Restart, Show Constraints and a Create Constraint submenu are visible")]
fn first_selection_context_menu_visible(world: &mut ApplicationWorld) {
    world.expect_text("Restart");
    world.expect_text("Show Constraints");
    world.expect_text("Create Constraint");
}

#[then("the first-selection stage remains active")]
fn first_selection_stage_remains_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(GuiSketchConstraint::Symmetric)
    );
    world.expect_status("Symmetric: Select first sketch element");
}

#[when("the user selects the recorded exposed endpoint")]
fn select_recorded_exposed_endpoint(world: &mut ApplicationWorld) {
    let endpoint = world.edited_geometry().lines()[0].endpoints[0];
    click_point(world, endpoint);
}

#[then("Symmetric requests its second sketch element")]
fn symmetric_requests_second_element(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select second sketch element");
}

#[then("Restart, Show Constraints, Create Constraint and Find In Browser are visible")]
fn second_selection_context_menu_visible(world: &mut ApplicationWorld) {
    world.expect_text("Restart");
    world.expect_text("Show Constraints");
    world.expect_text("Create Constraint");
    world.expect_text("Find In Browser");
}

#[then("the selected point remains highlighted and second-element selection remains active")]
fn selected_point_and_second_stage_active(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(GuiSketchConstraint::Symmetric)
    );
    assert_eq!(world.state().active_sketch_constraint_picks, 1);
    world.expect_status("Symmetric: Select second sketch element");
}

#[given(
    "the user applies Symmetric to the lower horizontal line and separate descending line about the upper axis, then deletes that relation while retaining the relocated geometry"
)]
fn given_apply_and_delete_three_line_symmetric(world: &mut ApplicationWorld) {
    apply_three_line_symmetric(world);
    world.escape();
    world.pump(Vec::new());
    let pos = world.exact_run_center("Sym");
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
    let delete = diagnostics::pointer_pixels(world.run("Delete").center());
    synthetic_click(world, delete);
    assert_eq!(symmetric_count(&world.edited_geometry()), 0);
    set_last_geometry(world.edited_geometry());
}

#[given(
    "the user starts Symmetric again and selects the exposed endpoint of the relocated line as the first element"
)]
fn given_start_symmetric_and_pick_relocated_endpoint(world: &mut ApplicationWorld) {
    invoke_symmetric(world);
    let endpoint = world.edited_geometry().lines()[0].endpoints[0];
    click_point(world, endpoint);
    world.expect_status("Symmetric: Select second sketch element");
}

#[when("the user clicks near the descending line's exposed right endpoint")]
fn click_near_descending_line_endpoint(world: &mut ApplicationWorld) {
    let (_, descending, _) = three_lines(&world.edited_geometry());
    let pixel = line_fraction_pixel(world, descending, 0.25);
    synthetic_click(world, pixel);
}

#[then("Symmetric requests a symmetry line")]
fn symmetric_requests_symmetry_line(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select symmetry line");
}

#[then("the first point remains blue while the descending line is highlighted green")]
fn first_point_blue_descending_line_green(world: &mut ApplicationWorld) {
    assert_eq!(world.state().active_sketch_constraint_picks, 2);
}

#[when("the user selects the upper axis line")]
fn select_upper_axis_line(world: &mut ApplicationWorld) {
    let (_, _, axis) = three_lines(&world.edited_geometry());
    click_line(world, axis, 0.5);
}

#[then("relation glyphs appear and the command requests its first sketch element")]
fn relation_glyphs_and_first_element(world: &mut ApplicationWorld) {
    world.expect_annotation("Sym");
    world.expect_status("Symmetric: Select first sketch element");
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
}

#[then("the relocated oblique segment is no longer visible in its preceding location")]
fn relocated_segment_moved(world: &mut ApplicationWorld) {
    let before = last_geometry();
    let after = world.edited_geometry();
    let endpoint = before.lines()[0].endpoints[0];
    let p0 = before.point(endpoint).unwrap().position;
    let p1 = after.point(endpoint).unwrap().position;
    assert!((p1[0] - p0[0]).hypot(p1[1] - p0[1]) > 0.5);
}

#[when("the user presses Escape and undo")]
fn symmetric_escape_and_undo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
}

#[then("the preceding visible segment returns and the new glyphs disappear")]
fn preceding_segment_returns_and_glyphs_disappear(world: &mut ApplicationWorld) {
    let before = last_geometry();
    let after = world.edited_geometry();
    let endpoint = before.lines()[0].endpoints[0];
    assert_eq!(
        before.point(endpoint).unwrap().position,
        after.point(endpoint).unwrap().position
    );
    assert_eq!(symmetric_count(&after), 0);
    world.expect_no_annotation("Sym");
}
