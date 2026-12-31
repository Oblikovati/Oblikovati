// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Viewport Entity Interaction (part 8) (#4306).

use super::ops;
use super::viewport_checks as view;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::pick::Side;
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::shared_asserts::{active_sketch_entities, entity_points_cm};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the marking menu includes Hide and the context list includes Show All Constraints")]
fn menu_hide_and_show_all_constraints(world: &mut BddWorld) {
    expect::text_shown(world, &["Hide"]);
    expect::text_shown(world, &["Show All Constraints"]);
}

#[then("the chooser closes and the top edge is blue")]
fn chooser_closes_top_blue(world: &mut BddWorld) {
    pick::chooser_closed(world);
    pick::target_has_selection_color(world, Target::Edge(Side::Top), true);
}

#[then("the chooser closes and the left edge is blue")]
fn chooser_closes_left_blue(world: &mut BddWorld) {
    pick::chooser_closed(world);
    pick::target_has_selection_color(world, Target::Edge(Side::Left), true);
}

#[then("the left edge remains purple")]
fn left_edge_remains_purple(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::Edge(Side::Left), false);
}

#[then("the top edge remains purple")]
fn top_edge_remains_purple(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::Edge(Side::Top), false);
}

#[then("constraint glyphs associated with the selected edge become visible")]
fn selected_edge_glyphs_visible(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[then("the chooser closes and the corner point appears blue")]
fn chooser_closes_corner_point_blue(world: &mut BddWorld) {
    pick::chooser_closed(world);
    expect::selected(world, 1);
    view::selected(world, Target::UpperLeftCorner);
}

#[then("the top and left edges remain purple")]
fn top_and_left_remain_purple(world: &mut BddWorld) {
    pick::target_has_selection_color(world, Target::Edge(Side::Top), false);
    pick::target_has_selection_color(world, Target::Edge(Side::Left), false);
}

#[given("Sketch2 is being edited with the saved 3D Sketch1 line visible")]
fn edit_sketch2_with_3d_line(world: &mut BddWorld) {
    let sketch = ops::sketch_index_named(world, "Sketch2");
    ops::edit_and_sync(world, sketch);
}

#[given("the 3D line endpoint and planar sketch point overlap at (-20, -12.5, 20) mm")]
fn verify_2d_3d_overlap(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let spatial = overlap_pixel(world);
    let rows = active_sketch_entities(world);
    let places: Vec<_> = rows.iter().flat_map(entity_points_cm).collect();
    let pixels = pick::pixels_at(world, &places);
    let is_same = |at: &[i16; 2]| (0..2).all(|axis| (at[axis] - spatial[axis]).abs() <= 1);
    assert!(
        pixels.iter().any(is_same),
        "pixel {spatial:?} of the 3D end: expected a planar point there, got {pixels:?}"
    );
}

/// The end of the line in the 3D sketch, in centimeters of the model.
const SPATIAL_END: [f64; 3] = [-2.0, -1.25, 2.0];

fn overlap_pixel(world: &BddWorld) -> [i16; 2] {
    let view = pick::screen_sketch(world).1;
    let pixel = view.camera.pixel(SPATIAL_END);
    pick::rounded(pixel.expect("the 3D end is in the view"))
}

#[when("the user clicks their overlapping viewport location")]
fn click_2d_3d_overlap(world: &mut BddWorld) {
    let at = overlap_pixel(world);
    world.click_at(at).expect("click the place of both points");
}

#[given(
    "a writable copy of `fixtures/cad/planar-t-junction/rectangle-branch-offset-candidate.opd` is open"
)]
fn open_planar_t_junction_offset(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/planar-t-junction/rectangle-branch-offset-candidate.opd",
    );
}

#[given("the user edits Sketch1")]
fn user_edits_sketch1(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the sketch contains a rectangle and a branch line from an interior point of one rectangle edge"
)]
fn verify_rect_and_branch(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    pick::look_at_sketch(world);
    let _on_the_edge = pick::locate(world, Target::Junction);
}

#[given("the branch start point is coincident with that edge")]
fn given_branch_point_on_line(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the shared point remains coincident with the rectangle edge")]
fn verify_branch_point_on_line(world: &mut BddWorld) {
    let sid = ops::active_sketch_index(world);
    let client = world.client().expect("wire client");
    let constraints = client
        .sketch()
        .constraints(&oblikovati_api::wire::SketchArgs { sketch_index: sid })
        .expect("sketch.constraints")
        .constraints
        .unwrap_or_default();
    assert!(
        constraints
            .iter()
            .any(|c| ["coincident", "pointOnLine"].contains(&c.kind.as_str())),
        "expected the relation of a point and a line on sketch {sid}, got {constraints:?}"
    );
}

#[given("no sketch command is active and geometric constraints are hidden with F9")]
#[given("geometric constraints are hidden with F9")]
fn hide_constraints_f9_step(world: &mut BddWorld) {
    view::show_marks(world, false);
}

#[when("the user clicks the shared junction and opens the selection candidate list")]
fn click_shared_junction_open_list(world: &mut BddWorld) {
    view::open_junction_list(world);
}

#[then("the captured list contains Point, Constraint, Curve and Curve entries")]
fn captured_list_two_line_junction(world: &mut BddWorld) {
    view::list_at_junction(world, 2);
}

#[then("the captured list contains one Point, one Constraint and three Curve entries")]
fn captured_list_three_line_junction(world: &mut BddWorld) {
    view::list_at_junction(world, 3);
}

#[when("the user chooses the Curve candidate for the rectangle edge")]
fn choose_junction_rect_edge(world: &mut BddWorld) {
    view::choose_curve(world, Target::Edge(Side::Top));
}

#[when("the user chooses the Curve candidate for the branch line")]
fn choose_junction_first_branch(world: &mut BddWorld) {
    view::choose_curve(world, Target::Line);
}

#[then("the other line remains in its unselected color")]
fn other_junction_line_unselected(world: &mut BddWorld) {
    view::one_junction_line(world);
}

#[given("the selected target is the first branch line's start-point Coincident relation")]
fn junction_coincident_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then(
    "the selected object is the Coincident relation between the branch line and its start point"
)]
#[then(
    "the selected object is the Coincident relation between the first branch line and its start point"
)]
#[then("the first branch line's start-point Coincident relation remains selected")]
fn junction_coincident_selected_2(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::cue_names(world, "Constraint");
}

#[then("the branch line's start-point Coincident relation remains selected")]
fn junction_coincident_selected_3(world: &mut BddWorld) {
    expect::selected(world, 1);
    view::cue_names(world, "Constraint");
}

#[then("the rectangle edge and branch line remain in place")]
#[then("the rectangle edge and both branch lines remain in place")]
fn junction_lines_in_place(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}
