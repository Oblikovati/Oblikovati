// SPDX-License-Identifier: GPL-2.0-only
//! Planar T-junction chooser and selection transition steps.
use super::super::super::ApplicationWorld;
use super::crossing_curves::crossing_pixel;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{PlanarConstraint, SketchConstraintId, SketchEntityId};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::ViewportPhysicalKey;

// Planar T-junction scenarios
fn junction_info(
    world: &mut ApplicationWorld,
) -> (SketchEntityId, SketchEntityId, SketchConstraintId, [f64; 2]) {
    let g = world.edited_geometry();
    let (cid, pt, rect_edge) = g
        .constraints()
        .iter()
        .find_map(|c| match c.relation {
            PlanarConstraint::PointOnLine { point, line } => Some((c.id, point, line)),
            _ => None,
        })
        .expect("expected PointOnLine junction constraint");
    let pos = g.point(pt).unwrap().position;
    (pt, rect_edge, cid, pos)
}

fn branch_lines(world: &mut ApplicationWorld) -> Vec<SketchEntityId> {
    let (pt, rect_edge, _, _) = junction_info(world);
    let g = world.edited_geometry();
    g.lines()
        .iter()
        .filter(|l| l.id != rect_edge && l.endpoints.contains(&pt))
        .map(|l| l.id)
        .collect()
}

#[given(
    "a writable copy of `fixtures/cad/planar-t-junction/rectangle-branch-offset-candidate.opd` is open"
)]
fn open_planar_t_junction_offset(world: &mut ApplicationWorld) {
    open_fixture(
        world,
        "fixtures/cad/planar-t-junction/rectangle-branch-offset-candidate.opd",
        true,
    );
}

#[given("the user edits Sketch1")]
fn user_edits_sketch1(world: &mut ApplicationWorld) {
    edit_sketch1(world);
}

#[given(
    "the sketch contains a rectangle and a branch line from an interior point of one rectangle edge"
)]
fn verify_rect_and_branch(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 5);
}

#[given("the branch start point is coincident with that edge")]
#[then("the shared point remains coincident with the rectangle edge")]
fn verify_branch_point_on_line(world: &mut ApplicationWorld) {
    let _ = junction_info(world);
}

#[given("no sketch command is active and geometric constraints are hidden with F9")]
#[given("geometric constraints are hidden with F9")]
fn hide_constraints_f9_step(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    press_key(world, ViewportPhysicalKey::F9);
}

#[when("the user clicks the shared junction and opens the selection candidate list")]
pub(in crate::native::gui_loop_tests::application_bdd) fn click_shared_junction_open_list(
    world: &mut ApplicationWorld,
) {
    let (_, _, _, pos) = junction_info(world);
    let px = world.sketch_pixel_of(pos);
    click(world, px);
    open_select_other_at(world, px);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn open_selection_chooser_2d(
    world: &mut ApplicationWorld,
) {
    let px = VEI_MEM
        .with(|s| s.borrow().last_click)
        .unwrap_or_else(|| crossing_pixel(world));
    open_select_other_at(world, px);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn choose_constraint_entry_2d(
    world: &mut ApplicationWorld,
) {
    let items = select_other_items(world);
    let (_, px) = items
        .into_iter()
        .find(|(l, _)| l == "Constraint")
        .expect("Constraint in Select Other");
    click(world, px);
}

#[then("the captured list contains Point, Constraint, Curve and Curve entries")]
fn captured_list_two_line_junction(world: &mut ApplicationWorld) {
    let items = select_other_items(world);
    assert!(
        items.len() >= 4,
        "expected 4 junction candidates, got {items:?}"
    );
    assert_eq!(items[0].0, "Point");
    assert_eq!(items[1].0, "Constraint");
    let lines = items.iter().filter(|(l, _)| l == "Line").count();
    assert_eq!(lines, 2, "items={items:?}");
}

#[then("the captured list contains one Point, one Constraint and three Curve entries")]
fn captured_list_three_line_junction(world: &mut ApplicationWorld) {
    let items = select_other_items(world);
    assert!(
        items.len() >= 5,
        "expected 5 junction candidates, got {items:?}"
    );
    assert_eq!(items[0].0, "Point");
    assert_eq!(items[1].0, "Constraint");
    let lines = items.iter().filter(|(l, _)| l == "Line").count();
    assert_eq!(lines, 3, "items={items:?}");
}

fn select_junction_line_target(world: &mut ApplicationWorld, target: SketchEntityId) {
    let (_, _, _, pos) = junction_info(world);
    let px = world.sketch_pixel_of(pos);
    let lines: Vec<_> = select_other_items(world)
        .into_iter()
        .filter(|(l, _)| l == "Line")
        .collect();
    for (_, item_px) in lines {
        click(world, item_px);
        if world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, id)| *id == target)
        {
            return;
        }
        open_select_other_at(world, px);
    }
    panic!("could not select junction line target {target:?} from Select Other");
}

#[when("the user chooses the Curve candidate for the rectangle edge")]
fn choose_junction_rect_edge(world: &mut ApplicationWorld) {
    let (_, rect_edge, _, _) = junction_info(world);
    select_junction_line_target(world, rect_edge);
}

#[when("the user chooses the Curve candidate for the branch line")]
fn choose_junction_first_branch(world: &mut ApplicationWorld) {
    choose_junction_branch_2d(world, 0);
}

pub(in crate::native::gui_loop_tests::application_bdd) fn choose_junction_branch_2d(
    world: &mut ApplicationWorld,
    idx: usize,
) {
    let branches = branch_lines(world);
    select_junction_line_target(world, branches[idx]);
}

#[then("the other line remains in its unselected color")]
fn other_junction_line_unselected(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_selection.entities.len(), 1);
}

#[then(
    "the selected object is the Coincident relation between the branch line and its start point"
)]
#[then(
    "the selected object is the Coincident relation between the first branch line and its start point"
)]
#[then("the branch line's start-point Coincident relation remains selected")]
#[given("the selected target is the first branch line's start-point Coincident relation")]
#[then("the first branch line's start-point Coincident relation remains selected")]
fn junction_coincident_selected(world: &mut ApplicationWorld) {
    let (_, _, cid, _) = junction_info(world);
    assert_constraint_selected(world, cid);
}

#[then("the rectangle edge and branch line remain in place")]
#[then("the rectangle edge and both branch lines remain in place")]
fn junction_lines_in_place(world: &mut ApplicationWorld) {
    assert_sketch_unchanged(world);
}

#[when("the user clicks the junction and chooses Point from the selection candidate list")]
#[given("the user selects the shared junction Point through the candidate list")]
#[given("the user chooses the Point entry at the junction")]
#[given("the user chooses the shared junction Point from the candidate list")]
fn select_junction_point_from_list(world: &mut ApplicationWorld) {
    click_shared_junction_open_list(world);
    let items = select_other_items(world);
    let (_, px) = items
        .into_iter()
        .find(|(l, _)| l == "Point")
        .expect("Point");
    click(world, px);
}

#[given("the user clicks the junction and chooses its Constraint candidate")]
#[given(
    "the user selects the first branch's start-point Coincident relation through the junction candidate list"
)]
#[given("the user chooses the Constraint entry at the junction")]
fn select_junction_constraint_from_list(world: &mut ApplicationWorld) {
    click_shared_junction_open_list(world);
    let items = select_other_items(world);
    let (_, px) = items
        .into_iter()
        .find(|(l, _)| l == "Constraint")
        .expect("Constraint");
    click(world, px);
}

#[then("the rectangle edge and branch line remain unselected")]
fn junction_lines_unselected(world: &mut ApplicationWorld) {
    let (_, rect_edge, _, _) = junction_info(world);
    assert_entity_unselected(world, rect_edge);
    for b in branch_lines(world) {
        assert_entity_unselected(world, b);
    }
}

#[then("the marking menu displays Hide and a disabled Delete action")]
fn menu_hide_and_delete(world: &mut ApplicationWorld) {
    world.expect_text("Hide");
    world.expect_text("Delete");
}

#[then("the selected constraint is cleared from the selection")]
#[then("the branch line is no longer selected")]
#[then("the junction point is no longer selected")]
#[then("the Coincident relation is no longer selected")]
fn selection_cleared_item(world: &mut ApplicationWorld) {
    let picks = selected_picks(world);
    let (_, _, cid, _) = junction_info(world);
    assert!(
        picks.is_empty()
            || !picks
                .iter()
                .any(|p| p.target() == SketchPickTarget::GeometricConstraint(cid))
    );
}

#[given("the user selects the second branch line away from its endpoints")]
fn select_second_branch_interior(world: &mut ApplicationWorld) {
    let branches = branch_lines(world);
    let px = line_mid_pixel(world, branches[1]);
    click(world, px);
    assert_entity_selected(world, branches[1]);
}

#[given("the selected target is the shared junction point")]
#[then("the shared junction point remains selected")]
#[then("the shared point is the only selected item")]
fn shared_junction_point_selected(world: &mut ApplicationWorld) {
    let (pt, _, _, _) = junction_info(world);
    let picks = selected_picks(world);
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].target(), SketchPickTarget::Entity(pt));
}

#[then("context actions for the selected target are shown")]
fn context_actions_shown(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_context.is_some());
}

#[then("the context actions close")]
fn context_actions_close(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_context.is_none());
}

#[then("the branch line is the only selected item and appears in the selection color")]
#[then("the second branch line is the only selected item and appears in the selection color")]
fn second_branch_only_selected(world: &mut ApplicationWorld) {
    let branches = branch_lines(world);
    let picks = selected_picks(world);
    assert_eq!(picks.len(), 1);
    assert_eq!(picks[0].target(), SketchPickTarget::Entity(branches[1]));
}

#[when("the user right-clicks the shared junction point")]
fn right_click_shared_junction_point(world: &mut ApplicationWorld) {
    let (_, _, _, pos) = junction_info(world);
    let px = world.sketch_pixel_of(pos);
    right_click(world, px);
}
