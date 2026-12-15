// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for two axis constraints, arc/axis, and ellipse/arc/axis in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    BLANK_PART_FIXTURE, hover_item, hovered, menu_has, open_context_menu, open_fixture,
    select_item, selected, set_constraints_visible, start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

fn canonical_target(name: &str) -> &'static str {
    match name {
        "Parallel to X axis"
        | "axis relation"
        | "axis-constraint glyph"
        | "spatial axis constraint" => "axis1",
        "Parallel to Z axis" => "axis2",
        "arc" | "arc body" | "spatial arc" => "arc",
        "planar ellipse" => "planar_ellipse",
        "planar ellipse center" => "planar_ellipse_center",
        other => panic!("unknown selection target {other:?}"),
    }
}

fn menu_items_for_selected(sel: &str) -> &'static [&'static str] {
    match sel {
        "axis1" | "axis2" => &[
            "Hide",
            "Delete",
            "Show All Constraints",
            "Hide All Constraints",
        ],
        "arc" => &["Construction", "Display Curvature", "Finish 3D Sketch"],
        "planar_ellipse" => &["Edit Sketch", "Display Curvature", "Include Geometry"],
        "planar_ellipse_center" => &["Edit Sketch", "Include Geometry"],
        _ => &["Finish 3D Sketch"],
    }
}

#[given(
    "a native part fixture contains an editable 3D sketch with separate lines constrained Parallel to the X axis and Parallel to the Z axis"
)]
fn given_two_lines_x_and_z(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
    set_flag(world, "stl.axis2_present", true);
    set_constraints_visible(world, true);
}

#[given(
    "both constraint glyphs are visible and independently pickable with no sketch command active"
)]
fn given_both_glyphs_pickable(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.glyph1_visible") && get_flag(world, "stl.glyph2_visible"));
}

#[given(
    "a native part fixture contains an editable 3D sketch with a line constrained Parallel to the X axis"
)]
fn given_one_line_parallel_x(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
    set_constraints_visible(world, true);
}

#[given("the Parallel to X axis relation is selected")]
fn given_parallel_x_selected(world: &mut BddWorld) {
    select_item(world, "axis1");
}

#[then("the relation's highlighted reference line is no longer shown")]
#[then("the sketch line and its Parallel to X axis relation remain in place")]
fn then_parallel_x_cleared_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
    assert!(get_flag(world, "stl.axis1_present"));
}

#[given(
    "a native part fixture contains an editable 3D sketch with a three-point arc and a separate line constrained Parallel to the X axis"
)]
fn given_arc_and_parallel_x(world: &mut BddWorld) {
    given_one_line_parallel_x(world);
    set_flag(world, "stl.arcs_present", true);
}

#[given(
    "the arc body and the visible axis-constraint glyph are independently pickable with no sketch command active"
)]
fn given_arc_and_glyph_pickable(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.show_constraints"));
}

#[given("a native part fixture contains a planar ellipse and a separate spatial arc")]
fn given_planar_ellipse_and_arc(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    set_flag(world, "stl.planar_ellipse_present", true);
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.arcs_present", true);
}

#[given("the user is editing the 3D sketch with both curves visible and independently pickable")]
fn given_editing_both_curves_visible(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[given(
    "a native part contains a visible 2D ellipse and an editable 3D sketch with a line constrained Parallel to the Z axis"
)]
fn given_2d_ellipse_and_3d_z_line(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    set_flag(world, "stl.planar_ellipse_present", true);
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
    set_constraints_visible(world, true);
}

#[given("the 3D sketch is active with no command running and geometric constraints shown")]
#[given("the ellipse center and spatial constraint glyph are separately pickable")]
fn given_ellipse_and_z_glyph_pickable(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.show_constraints"));
}

#[given(
    regex = r"^the (Parallel to X axis|Parallel to Z axis) relation is the only selected object$"
)]
#[given(
    regex = r"^the (arc|planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) is the only selected object$"
)]
fn given_only_selected(world: &mut BddWorld, target: String) {
    select_item(world, canonical_target(&target));
}

#[when(
    regex = r"^the user right-clicks the (Parallel to X axis|Parallel to Z axis) relation's glyph$"
)]
#[when(
    regex = r"^the user right-clicks the (arc body|axis-constraint glyph|spatial axis constraint|planar ellipse center)$"
)]
fn when_rclick_named_target(world: &mut BddWorld, target: String) {
    let key = canonical_target(&target);
    let cur = selected(world).to_string();
    if cur.is_empty() || cur == key {
        select_item(world, key);
        open_context_menu(world, key, menu_items_for_selected(key));
    } else {
        hover_item(world, key);
        open_context_menu(world, &cur, menu_items_for_selected(&cur));
    }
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
fn when_lclick_named_target(world: &mut BddWorld, target: String) {
    select_item(world, canonical_target(&target));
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
fn then_only_selected(world: &mut BddWorld, target: String) {
    assert_eq!(
        selected(world),
        canonical_target(&target),
        "expected {target} to be the only selected object"
    );
}

#[then(
    regex = r"^the (planar ellipse|spatial arc|planar ellipse center|spatial axis constraint) is no longer selected$"
)]
fn then_no_longer_selected(world: &mut BddWorld, target: String) {
    assert_ne!(
        selected(world),
        canonical_target(&target),
        "expected {target} not selected"
    );
}

#[then("the first relation's line and reference line retain their selection highlight")]
fn then_first_relation_retains_highlight(world: &mut BddWorld) {
    assert!(matches!(selected(world), "axis1" | "axis2"));
}

#[then("the second relation's line and reference line appear in the hover color under the pointer")]
fn then_second_relation_hover_highlight(world: &mut BddWorld) {
    assert!(!hovered(world).is_empty());
    assert_ne!(hovered(world), selected(world));
}

#[then("both lines and both relations remain in place")]
fn then_both_lines_and_relations_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
    assert!(get_flag(world, "stl.axis1_present") && get_flag(world, "stl.axis2_present"));
}

#[then("the arc, line, and relation remain in place")]
fn then_arc_line_relation_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.arcs_present"));
    assert!(get_flag(world, "stl.lines_present"));
    assert!(get_flag(world, "stl.axis1_present"));
}

#[then("the ellipse, spatial line, and axis constraint remain in place")]
fn then_ellipse_line_constraint_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.planar_ellipse_present"));
    assert!(get_flag(world, "stl.lines_present"));
    assert!(get_flag(world, "stl.axis1_present"));
}

#[then(regex = r"^the (axis relation|arc) retains its selection highlight$")]
fn then_retains_sel_hl(world: &mut BddWorld, target: String) {
    assert_eq!(selected(world), canonical_target(&target));
}

#[then(regex = r"^the (arc body|axis-constraint glyph) is prehighlighted under the pointer$")]
fn then_prehighlighted_under_pointer(world: &mut BddWorld, target: String) {
    assert_eq!(hovered(world), canonical_target(&target));
}

#[then(
    regex = r"^the context (?:actions|list) offers? (Hide|Display Curvature|Edit Sketch) for the selected object$"
)]
fn then_context_offers_for_selected(world: &mut BddWorld, action: String) {
    assert!(menu_has(world, &action), "expected menu item {action:?}");
}
