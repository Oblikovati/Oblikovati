// SPDX-License-Identifier: GPL-2.0-only
//! Point symmetry BDD scenarios: symmetric-01, 02, 04, 05, and 13.
use super::horizontal_fixtures::{last_geometry, set_last_geometry, synthetic_click};
use super::symmetric_fixtures::{
    click_line, click_point, invoke_constraint, invoke_symmetric, isolated_points_pq,
    symmetric_count,
};
use super::tangent_fixtures::{close_measure, open_measure};
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchConstraint;
use oblikovati_model::sketch::PlanarConstraint;
use oblikovati_viewport::ViewportPhysicalKey;

fn apply_fix_pq(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (p, q) = isolated_points_pq(&geometry);
    invoke_constraint(world, GuiSketchConstraint::Fix);
    click_point(world, p);
    click_point(world, q);
    world.escape();
    world.pump(Vec::new());
}

fn select_p_q_axis(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (p, q) = isolated_points_pq(&geometry);
    let axis = geometry.lines()[0].id;
    click_point(world, p);
    click_point(world, q);
    click_line(world, axis, 0.5);
}

#[given("P is free, Q is fixed and the endpoints of the upper symmetry line are fixed")]
fn p_free_q_and_axis_fixed(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (_p, _q) = isolated_points_pq(&geometry);
    assert_eq!(geometry.lines().len(), 1);
    let fix_count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::Fix { .. }))
        .count();
    assert!(fix_count >= 3, "expected Q and axis endpoints fixed");
}

#[when("Symmetric selects P then Q then the upper line")]
#[when("Symmetric selects P then Q then the upper axis")]
fn symmetric_selects_p_q_upper_axis(world: &mut ApplicationWorld) {
    set_last_geometry(world.edited_geometry());
    invoke_symmetric(world);
    select_p_q_axis(world);
}

#[then("the command returns to first element and symmetry glyphs appear")]
fn command_returns_first_element_and_glyphs(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select first sketch element");
    world.expect_annotation("Sym");
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
}

#[then("both points are visible on opposite sides of the supporting axis")]
fn both_points_on_opposite_sides_of_axis(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (p, q) = isolated_points_pq(&geometry);
    let axis = geometry.lines()[0];
    let p_pos = geometry.point(p).unwrap().position;
    let q_pos = geometry.point(q).unwrap().position;
    let a_pos = geometry.point(axis.endpoints[0]).unwrap().position;
    assert!((p_pos[0] - a_pos[0]) * (q_pos[0] - a_pos[0]) < 0.0);
}

#[when("the user measures P and Q")]
fn measure_p_and_q(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (p, q) = isolated_points_pq(&geometry);
    open_measure(world);
    click_point(world, p);
    click_point(world, q);
}

#[then("P is at global 0.000 70.731 62.106 mm")]
fn p_at_global_70_731(world: &mut ApplicationWorld) {
    world.expect_measure("0.000");
    world.expect_measure("70.731");
    world.expect_measure("62.106");
}

#[then("Q is at global 0.000 -26.784 62.106 mm")]
fn q_at_global_neg_26_784(world: &mut ApplicationWorld) {
    world.expect_measure("-26.784");
    world.expect_measure("62.106");
}

#[when("the user measures the two axis endpoints")]
fn measure_two_axis_endpoints(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let [a1, a2] = geometry.lines()[0].endpoints;
    close_measure(world);
    open_measure(world);
    click_point(world, a1);
    click_point(world, a2);
}

#[then("both axis endpoints have global Y 21.973 mm")]
fn axis_endpoints_y_21_973(world: &mut ApplicationWorld) {
    world.expect_measure("21.973");
}

#[then("their global Z coordinates are 47.277 mm and 19.726 mm")]
fn axis_endpoints_z_47_277_and_19_726(world: &mut ApplicationWorld) {
    world.expect_measure("47.277");
    world.expect_measure("19.726");
}

#[then("the arithmetic midpoint of P and Q agrees with the supporting axis within 0.001 mm")]
fn midpoint_p_q_agrees_with_axis(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (p, q) = isolated_points_pq(&geometry);
    let p_pos = geometry.point(p).unwrap().position;
    let q_pos = geometry.point(q).unwrap().position;
    let axis = geometry.lines()[0];
    let a_pos = geometry.point(axis.endpoints[0]).unwrap().position;
    let mid_y_mm = (p_pos[0] + q_pos[0]) * 5.0;
    let axis_y_mm = a_pos[0] * 10.0;
    assert!((mid_y_mm - axis_y_mm).abs() < 0.001);
}

#[given("the user applies Fix separately to points P and Q")]
#[given("the user applies Fix separately to P and Q")]
fn given_fix_p_and_q(world: &mut ApplicationWorld) {
    apply_fix_pq(world);
}

#[given("the upper symmetry line is present")]
fn given_upper_symmetry_line_present(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[then("Ready returns with the point locks and visible positions retained")]
fn ready_returns_with_locks_and_positions(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    assert!(world.state().active_sketch_constraint.is_none());
    let before = last_geometry();
    let after = world.edited_geometry();
    let (p, q) = isolated_points_pq(&after);
    assert_eq!(
        before.point(p).unwrap().position,
        after.point(p).unwrap().position
    );
    assert_eq!(
        before.point(q).unwrap().position,
        after.point(q).unwrap().position
    );
}

#[then("no new Symmetric glyph appears")]
fn no_new_symmetric_glyph(world: &mut ApplicationWorld) {
    assert_eq!(symmetric_count(&world.edited_geometry()), 0);
    world.expect_no_annotation("Sym");
}

#[given(
    "the user applies Symmetric to P, Q and the separate axis in this session and exits the command"
)]
fn given_apply_symmetric_pq_exit(world: &mut ApplicationWorld) {
    set_last_geometry(world.edited_geometry());
    invoke_symmetric(world);
    select_p_q_axis(world);
    world.escape();
    world.pump(Vec::new());
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
}

#[then("P returns to its preceding location and symmetry glyphs disappear")]
fn p_returns_and_glyphs_disappear(world: &mut ApplicationWorld) {
    let before = last_geometry();
    let after = world.edited_geometry();
    let (p, _) = isolated_points_pq(&before);
    assert_eq!(
        before.point(p).unwrap().position,
        after.point(p).unwrap().position
    );
    assert_eq!(symmetric_count(&after), 0);
    world.expect_no_annotation("Sym");
}

#[then("the accepted point positions and relation glyphs return")]
fn accepted_point_positions_and_glyphs_return(world: &mut ApplicationWorld) {
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
    world.expect_annotation("Sym");
}

#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes that relation"
)]
#[given(
    "the user applies Symmetric to P, Q and the axis, exits the command and undoes the relation"
)]
fn given_apply_symmetric_exit_undo(world: &mut ApplicationWorld) {
    given_apply_symmetric_pq_exit(world);
    world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
    world.key(ViewportPhysicalKey::Z, true);
    world.pump(Vec::new());
    assert_eq!(symmetric_count(&world.edited_geometry()), 0);
}

#[given(
    "the user attempts Symmetric on P, Q and the axis, cancels its fixed-geometry warning and exits the command"
)]
fn given_attempt_symmetric_fixed_cancel_exit(world: &mut ApplicationWorld) {
    invoke_symmetric(world);
    select_p_q_axis(world);
    world.expect_text("Cannot constrain or dimension reference or fixed geometry");
    let cancel = diagnostics::pointer_pixels(world.run("Cancel").center());
    synthetic_click(world, cancel);
    world.escape();
    world.pump(Vec::new());
}

#[given("the rejected fixed-point attempt has returned Ready")]
fn given_rejected_fixed_returned_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
}

#[when("two Undo actions remove the locks")]
fn two_undo_actions_remove_locks(world: &mut ApplicationWorld) {
    for _ in 0..2 {
        world.pump(vec![oblikovati_viewport::ViewportEvent::Focus(true)]);
        world.key(ViewportPhysicalKey::Z, true);
        world.pump(Vec::new());
    }
    let fix_count = world
        .edited_geometry()
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::Fix { .. }))
        .count();
    assert_eq!(fix_count, 0, "expected both Fix locks undone");
}

#[then("the earlier symmetric point arrangement and glyphs return visibly")]
fn earlier_symmetric_points_and_glyphs_return(world: &mut ApplicationWorld) {
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
    world.expect_annotation("Sym");
}

#[then("the command requests the first element for another operation")]
fn command_requests_first_element(world: &mut ApplicationWorld) {
    world.expect_status("Symmetric: Select first sketch element");
}

#[given("the user reapplies Symmetric to P, Q and the axis and the command remains active")]
fn given_reapply_symmetric_stays_active(world: &mut ApplicationWorld) {
    invoke_symmetric(world);
    select_p_q_axis(world);
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
    assert_eq!(
        world.state().active_sketch_constraint,
        Some(GuiSketchConstraint::Symmetric)
    );
}

#[when("P then Q are selected again")]
fn p_then_q_selected_again(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let (p, q) = isolated_points_pq(&geometry);
    click_point(world, p);
    click_point(world, q);
}

#[then("the duplicate warning appears before another axis click")]
fn duplicate_warning_before_axis_click(world: &mut ApplicationWorld) {
    world.expect_text("Sketch constraint already exists");
}

#[then("Always show this message is selected among four displayed choices")]
fn always_show_selected_among_four(world: &mut ApplicationWorld) {
    world.expect_text("Always show this message");
}

#[then("Ready retains the accepted point relation")]
fn ready_retains_accepted_point_relation(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    assert_eq!(symmetric_count(&world.edited_geometry()), 1);
}
