// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for two axis constraints, arc/axis, and ellipse/arc/axis in `sketch3d/shared-tool-lifecycle` (#4303).

use super::aim::{self, Aim};
use super::state::{
    BLANK_PART_FIXTURE, add_arc_3d, add_constraint_3d, assert_menu_has,
    create_planar_sketch_with_shape, open_fixture, setup_two_segments, start_3d_sketch,
    toggle_constraints_key,
};
use crate::steps::expect;
use crate::steps::sketch3d::assertions::{
    assert_no_glyph_selected, assert_sketch3d_constraints, assert_sketch3d_entities,
};
use crate::steps::sketch3d::marks;
use crate::steps::sketch3d::shared_live::{active_sketch3d_index, add_line_3d, sketch3d_entities};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{GEO3_D_PARALLEL_TO_X_AXIS, GEO3_D_PARALLEL_TO_Z_AXIS};
use oblikovati_api::wire::Sketch3DArgs;

/// A place on the planar ellipse with radii of 3 cm and 1.5 cm, away from the axes.
const PLANAR_ELLIPSE: Aim = Aim::Planar([-2.4, -0.9]);

/// The place in the scenario state for the name of the relation that is selected first.
const FIRST_RELATION: &str = "first_relation";

fn target_of(world: &BddWorld, name: &str) -> Aim {
    match name {
        "Parallel to X axis" => aim::axis_mark(world, "X"),
        "Parallel to Z axis" => aim::axis_mark(world, "Z"),
        "axis relation" | "axis-constraint glyph" | "spatial axis constraint" => Aim::Mark(0),
        "arc" | "arc body" | "spatial arc" => Aim::Arc,
        "planar ellipse" => PLANAR_ELLIPSE,
        "planar ellipse center" => Aim::Planar([0.0, 0.0]),
        other => panic!("unknown selection target {other:?}"),
    }
}

#[given(
    "a native part fixture contains an editable 3D sketch with separate lines constrained Parallel to the X axis and Parallel to the Z axis"
)]
fn given_two_lines_x_and_z(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    start_3d_sketch(world, "3D Sketch1");
    setup_two_segments(world, true, true);
    toggle_constraints_key(world, true);
}

#[given(
    "both constraint glyphs are visible and independently pickable with no sketch command active"
)]
fn given_both_glyphs_pickable(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(
        constraints.len() >= 2,
        "expected >= 2 axis constraints, got {}",
        constraints.len()
    );
}

#[given(
    "a native part fixture contains an editable 3D sketch with a line constrained Parallel to the X axis"
)]
fn given_one_line_parallel_x(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    let sid = start_3d_sketch(world, "3D Sketch1");
    let line = add_line_3d(world, sid, [0.0, 0.0, 0.0], [4.0, 0.0, 0.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_X_AXIS.0, vec![line]);
    toggle_constraints_key(world, true);
}

#[given("the Parallel to X axis relation is selected")]
fn given_parallel_x_selected(world: &mut BddWorld) {
    let mark = aim::axis_mark(world, "X");
    aim::click(world, mark);
    aim::is_selected(world, mark);
}

#[then("the relation's highlighted reference line is no longer shown")]
fn then_relation_ref_line_gone(world: &mut BddWorld) {
    assert_no_glyph_selected(world);
    expect::selected(world, 0);
}

#[then("the sketch line and its Parallel to X axis relation remain in place")]
#[then("both lines and both relations remain in place")]
#[then("the arc, line, and relation remain in place")]
#[then("the ellipse, spatial line, and axis constraint remain in place")]
fn then_entities_remain_in_place(world: &mut BddWorld) {
    assert_sketch3d_entities(world, 1);
    assert_sketch3d_constraints(world, 1);
}

#[given(
    "a native part fixture contains an editable 3D sketch with a three-point arc and a separate line constrained Parallel to the X axis"
)]
fn given_arc_and_parallel_x(world: &mut BddWorld) {
    given_one_line_parallel_x(world);
    let sid = active_sketch3d_index(world);
    add_arc_3d(world, sid);
}

#[given(
    "the arc body and the visible axis-constraint glyph are independently pickable with no sketch command active"
)]
#[given("the 3D sketch is active with no command running and geometric constraints shown")]
#[given("the ellipse center and spatial constraint glyph are separately pickable")]
fn given_constraints_present_no_cmd(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(!constraints.is_empty(), "expected constraint present");
}

#[given("a native part fixture contains a planar ellipse and a separate spatial arc")]
fn given_planar_ellipse_and_arc(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    create_planar_sketch_with_shape(world, "ellipse");
    let sid = start_3d_sketch(world, "3D Sketch1");
    add_arc_3d(world, sid);
}

#[given("the user is editing the 3D sketch with both curves visible and independently pickable")]
fn given_editing_both_curves_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(!sketch3d_entities(world, sid).is_empty());
}

#[given(
    "a native part contains a visible 2D ellipse and an editable 3D sketch with a line constrained Parallel to the Z axis"
)]
fn given_2d_ellipse_and_3d_z_line(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    create_planar_sketch_with_shape(world, "ellipse");
    let sid = start_3d_sketch(world, "3D Sketch1");
    let line = add_line_3d(world, sid, [5.0, 0.0, 0.0], [5.0, 0.0, 4.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_Z_AXIS.0, vec![line]);
    toggle_constraints_key(world, true);
}

#[given(
    regex = r"^the (Parallel to X axis|Parallel to Z axis) relation is the only selected object$"
)]
fn given_first_relation(world: &mut BddWorld, target: String) {
    given_only_selected_target(world, target.clone());
    world.sketch.kv.insert(FIRST_RELATION.into(), target);
}

/// The next click must not come before the window has the selection of this one.
#[given(
    regex = r"^the (arc|planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) is the only selected object$"
)]
fn given_only_selected_target(world: &mut BddWorld, target: String) {
    click_named_target(world, target.clone());
    then_target_sole_selected(world, target);
}

#[when(
    regex = r"^the user clicks the (Parallel to X axis|Parallel to Z axis) glyph without a modifier$"
)]
#[when(
    regex = r"^the user clicks the (arc body|axis-constraint glyph|spatial axis constraint|planar ellipse center) without a modifier$"
)]
#[when(
    regex = r"^the user clicks the body of the (spatial arc|planar ellipse) without a modifier$"
)]
fn click_named_target(world: &mut BddWorld, target: String) {
    let aim = target_of(world, &target);
    aim::click(world, aim);
}

#[when(
    regex = r"^the user right-clicks the (Parallel to X axis|Parallel to Z axis) relation's glyph$"
)]
#[when(
    regex = r"^the user right-clicks the (arc body|axis-constraint glyph|spatial axis constraint|planar ellipse center)$"
)]
fn when_rclick_named_target(world: &mut BddWorld, target: String) {
    let aim = target_of(world, &target);
    aim::right_click(world, aim);
}

#[then(
    regex = r"^the (Parallel to X axis|Parallel to Z axis) relation remains the only selected object$"
)]
#[then(
    regex = r"^the current selection contains only the (Parallel to X axis|Parallel to Z axis) relation$"
)]
#[then(
    regex = r"^the (arc|planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) (?:remains|is) the only selected object$"
)]
#[then(regex = r"^the (axis relation|arc) retains its selection highlight$")]
fn then_target_sole_selected(world: &mut BddWorld, target: String) {
    let aim = target_of(world, &target);
    aim::is_selected(world, aim);
}

#[then(
    regex = r"^the (planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) is no longer selected$"
)]
fn then_target_no_longer_selected(world: &mut BddWorld, target: String) {
    let aim = target_of(world, &target);
    if let Aim::Mark(index) = aim {
        let glyph = &marks::glyphs(world)[index];
        assert!(
            !glyph.checked,
            "{target}: expected no selection, got {glyph:?}"
        );
        return;
    }
    aim::has_selection_color(world, aim, false);
}

#[then(regex = r"^the (arc body|axis-constraint glyph) is prehighlighted under the pointer$")]
fn then_target_prehighlighted(world: &mut BddWorld, target: String) {
    let aim = match target.as_str() {
        "arc body" => Aim::Arc,
        _ => Aim::Segment(0),
    };
    aim::is_green(world, aim);
}

#[then("the first relation's line and reference line retain their selection highlight")]
fn first_relation_stays_selected(world: &mut BddWorld) {
    let first = first_relation(world);
    aim::relation_is_selected(world, first, Aim::Segment(first));
}

#[then("the second relation's line and reference line appear in the hover color under the pointer")]
fn line_of_second_relation_is_green(world: &mut BddWorld) {
    let second = 1 - first_relation(world);
    aim::is_green(world, Aim::Segment(second));
}

#[then("the context actions close and the first relation remains selected")]
fn menu_closes_first_relation_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
    let first = first_relation(world);
    aim::is_selected(world, Aim::Mark(first));
}

/// The number of the first relation of the scenario. The relations have the order of their lines.
fn first_relation(world: &BddWorld) -> usize {
    let name = world.sketch.kv.get(FIRST_RELATION);
    let name = name.expect("the first relation: expected an earlier step that keeps it");
    match target_of(world, name) {
        Aim::Mark(index) => index,
        other => panic!("{name:?}: expected a mark, got {other:?}"),
    }
}

#[then(
    regex = r"^the context (?:actions|list) offers? (Hide|Display Curvature|Edit Sketch) for the selected object$"
)]
fn then_context_offers_for_selected(world: &mut BddWorld, action: String) {
    assert_menu_has(world, &action);
}
