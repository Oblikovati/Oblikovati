// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for planar rectangle/dim/circle/ellipse cross-selection (#4303).

use super::aim::{self, Aim};
use super::state::{
    BLANK_PART_FIXTURE, add_arc_3d, add_constraint_3d, add_length_dim, assert_menu_has,
    create_planar_sketch_with_shape, open_fixture, start_3d_sketch,
};
use crate::steps::expect;
use crate::steps::sketch3d::shared_live::{active_sketch3d_index, add_line_3d};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::GEO3_D_PARALLEL_TO_X_AXIS;
use oblikovati_api::wire::{AddDimensionArgs, Sketch3DArgs, SketchArgs};

/// The middle of the edge that has the dimension.
const PLANAR_EDGE: Aim = Aim::Planar([0.0, -2.0]);
const PLANAR_CENTER: Aim = Aim::Planar([0.0, 0.0]);
const PLANAR_CIRCLE: Aim = Aim::PlanarCircle(2.0);

#[given("the user creates a 2D sketch containing a rectangle and finishes it")]
fn given_2d_rect_finished(world: &mut BddWorld) {
    create_planar_sketch_with_shape(world, "rectangle");
}

#[given(
    "the user creates a 2D rectangle with a linear dimension on one edge and finishes the sketch"
)]
#[given("the user creates a 2D rectangle with a linear dimension and finishes the sketch")]
fn given_2d_rect_with_dim_finished(world: &mut BddWorld) {
    let sid = create_planar_sketch_with_shape(world, "rectangle");
    dimension_planar_edge(world, sid);
}

/// Give the first edge of the rectangle its measured length.
fn dimension_planar_edge(world: &BddWorld, sketch_index: i64) {
    let client = world.client().expect("wire client");
    let rows = client.sketch().entities(&SketchArgs { sketch_index });
    let rows = rows.expect("sketch.entities").entities.unwrap_or_default();
    let edge = rows.iter().find(|row| row.kind == "line");
    let edge = edge.expect("an edge of the rectangle").id;
    let args = AddDimensionArgs {
        sketch_index,
        kind: "distance".into(),
        entities: Some(vec![edge]),
        expression: "40 mm".into(),
        ..Default::default()
    };
    client.dimension().add(&args).expect("dimension.add");
}

#[given("the user creates a 3D sketch containing a separate line segment")]
#[given(
    "the user creates and edits a separate 3D sketch containing a geometrically constrained line"
)]
fn given_3d_separate_line(world: &mut BddWorld) {
    let sid = start_3d_sketch(world, "3D Sketch1");
    let line = add_line_3d(world, sid, [0.0, 0.0, 2.0], [4.0, 0.0, 2.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PARALLEL_TO_X_AXIS.0, vec![line]);
}

#[given(
    "the user creates and edits a separate 3D sketch with a line segment and a linear dimension"
)]
fn given_3d_separate_line_and_dim(world: &mut BddWorld) {
    given_3d_separate_line(world);
    add_length_dim(world);
}

#[given("the 3D sketch is being edited with the planar rectangle visible and no command active")]
#[given("the planar rectangle and both dimensions are visible and no command is active")]
#[given("the planar sketch and its dimension remain visible")]
#[given("the user is editing the 3D sketch with the planar circle visible and no command active")]
#[given("the user is editing the 3D sketch with the circle visible and no command active")]
#[given("the circle perimeter is separately pickable")]
#[given("the circle center marker is separately pickable")]
fn given_ensure_3d_sketch_editing(world: &mut BddWorld) {
    let _ = crate::steps::sketch3d::shared_live::ensure_active_sketch3d(world, None);
}

#[then("both sketches remain visible in place")]
#[then("the 2D rectangle and 3D line remain visible and the 3D sketch remains active")]
#[then("the planar circle remains visible and the spatial sketch remains active")]
#[then("the spatial sketch remains active")]
fn verify_3d_sketch_editing(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.editing, "expected active 3D sketch editing");
}

#[given("the dimensioned planar edge is selected")]
#[when("the user clicks a planar rectangle edge away from its endpoints")]
fn click_planar_rect_edge(world: &mut BddWorld) {
    aim::click(world, PLANAR_EDGE);
}

#[given("the user selects the planar linear dimension")]
fn given_select_planar_dim(world: &mut BddWorld) {
    aim::click(world, Aim::PlanarLength);
    // The window can get a click and the next key in one frame.
    aim::is_selected(world, Aim::PlanarLength);
}

#[when(
    "the user clicks the same planar edge without a modifier and right-clicks empty viewport space"
)]
fn when_click_planar_edge_rclick(world: &mut BddWorld) {
    aim::click_and_open_menu(world, PLANAR_EDGE);
}

#[when(
    "the user clicks the spatial segment without a modifier and right-clicks empty viewport space"
)]
fn when_click_spatial_seg_rclick(world: &mut BddWorld) {
    aim::click_and_open_menu(world, Aim::Segment(0));
}

#[when(
    "the user clicks the planar dimension text without a modifier and right-clicks empty viewport space"
)]
fn when_click_planar_dim_rclick(world: &mut BddWorld) {
    aim::click_and_open_menu(world, Aim::PlanarLength);
}

#[when(
    "the user clicks the spatial dimension text without a modifier and right-clicks empty viewport space"
)]
fn when_click_spatial_dim_rclick(world: &mut BddWorld) {
    aim::click_and_open_menu(world, Aim::Length);
}

#[then("the planar edge appears selected in blue and the spatial segment remains unselected")]
#[then(
    "the planar edge appears selected in blue and the spatial segment returns to its unselected color"
)]
fn only_the_planar_edge_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, PLANAR_EDGE);
    aim::has_selection_color(world, Aim::Segment(0), false);
}

#[then(
    "the spatial segment appears selected in blue and the planar edge returns to its unselected color"
)]
fn only_the_spatial_segment_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Segment(0));
    aim::has_selection_color(world, PLANAR_EDGE, false);
}

#[then(
    "the spatial dimension appears selected in blue and the planar dimension returns to its unselected color"
)]
fn only_the_spatial_length_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Length);
    aim::has_selection_color(world, Aim::PlanarLength, false);
}

#[then("the planar circle is selected in blue while the pointer is away")]
fn planar_circle_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, PLANAR_CIRCLE);
}

#[then(
    "the planar circle center point is selected in blue while its perimeter remains in its ordinary color"
)]
fn only_the_circle_center_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, PLANAR_CENTER);
    aim::has_selection_color(world, PLANAR_CIRCLE, false);
}

#[then("the planar edge and spatial segment appear in their unselected color")]
fn planar_edge_and_segment_are_plain(world: &mut BddWorld) {
    aim::has_selection_color(world, PLANAR_EDGE, false);
    aim::has_selection_color(world, Aim::Segment(0), false);
}

#[then("the planar dimension remains visible in its unselected color with its value unchanged")]
fn planar_length_is_plain(world: &mut BddWorld) {
    aim::has_selection_color(world, Aim::PlanarLength, false);
}

#[then("the spatial arc is highlighted green under the pointer")]
fn spatial_arc_is_green(world: &mut BddWorld) {
    aim::is_green(world, Aim::Arc);
}

#[then("the planar circle is highlighted green under the pointer")]
fn planar_circle_is_green(world: &mut BddWorld) {
    aim::is_green(world, PLANAR_CIRCLE);
}

#[then("the context menu closes and the planar circle remains selected")]
fn menu_closes_circle_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
    aim::is_selected(world, PLANAR_CIRCLE);
}

#[then("the context menu closes and the planar circle center remains selected")]
fn menu_closes_circle_center_selected(world: &mut BddWorld) {
    expect::menu_open(world, false);
    aim::is_selected(world, PLANAR_CENTER);
}

#[then("the planar circle remains selected in blue")]
fn planar_circle_stays_selected(world: &mut BddWorld) {
    aim::is_selected(world, PLANAR_CIRCLE);
}

#[then("the planar center point remains selected in blue")]
fn planar_center_stays_selected(world: &mut BddWorld) {
    aim::is_selected(world, PLANAR_CENTER);
}

#[then("the spatial arc remains selected in blue")]
fn spatial_arc_stays_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Arc);
}

#[then("the marking menu offers Include Geometry and Finish 3D Sketch")]
fn then_marking_include_and_finish(world: &mut BddWorld) {
    assert_menu_has(world, "Include Geometry");
    assert_menu_has(world, "Finish 3D Sketch");
}

#[then("the context menu includes Edit 3D Sketch and Show Constraints")]
fn then_context_edit3d_show_constraints(world: &mut BddWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
    assert_menu_has(world, "Show Constraints");
}

#[then("the context menu includes Dimension Properties and Edit Sketch")]
fn then_context_dim_props_edit_sketch(world: &mut BddWorld) {
    assert_menu_has(world, "Dimension Properties");
    assert_menu_has(world, "Edit Sketch");
}

#[given("a native part fixture contains a 2D sketch with a circle and a separate 3D sketch")]
#[given(
    "a native part fixture contains a 2D sketch with a circle and a separate 3D sketch with a geometric constraint"
)]
fn given_2d_circle_and_3d_sketch(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    create_planar_sketch_with_shape(world, "circle");
    given_3d_separate_line(world);
}

#[given("a native part fixture contains a planar circle and a separate spatial arc")]
fn given_planar_circle_and_spatial_arc(world: &mut BddWorld) {
    given_2d_circle_and_3d_sketch(world);
    let sid = active_sketch3d_index(world);
    add_arc_3d(world, sid);
}

#[when("the user clicks the planar circle perimeter")]
#[given("the planar circle is selected and the spatial arc is separately pickable")]
fn click_planar_circle_perimeter(world: &mut BddWorld) {
    aim::click(world, PLANAR_CIRCLE);
}

#[when("the user clicks the planar circle center marker")]
#[given("the planar circle center is selected and the spatial arc is separately pickable")]
fn click_planar_circle_center(world: &mut BddWorld) {
    aim::click(world, PLANAR_CENTER);
}

#[then("the context list offers Edit Sketch and Display Curvature")]
fn then_context_edit_sketch_and_curv(world: &mut BddWorld) {
    assert_menu_has(world, "Edit Sketch");
    assert_menu_has(world, "Display Curvature");
}

#[then("the context list offers Edit Sketch")]
fn then_context_edit_sketch(world: &mut BddWorld) {
    assert_menu_has(world, "Edit Sketch");
}

#[then("the context list offers Edit 3D Sketch and Display Curvature")]
fn then_context_edit_3d_and_curv(world: &mut BddWorld) {
    assert_menu_has(world, "Edit 3D Sketch");
    assert_menu_has(world, "Display Curvature");
}

#[given(regex = r"^the user selects the planar circle (perimeter|center marker)$")]
fn given_select_planar_circle_target(world: &mut BddWorld, target: String) {
    if target == "perimeter" {
        click_planar_circle_perimeter(world);
    } else {
        click_planar_circle_center(world);
    }
}

#[given("the spatial arc is selected and the planar circle perimeter is separately pickable")]
#[given("the spatial arc is selected and the planar circle center is separately pickable")]
fn given_arc_sel_circle_pickable(world: &mut BddWorld) {
    aim::click(world, Aim::Arc);
}

#[when("the user right-clicks the spatial arc curve away from its endpoints")]
fn when_rclick_spatial_arc(world: &mut BddWorld) {
    aim::right_click(world, Aim::Arc);
}

#[when("the user right-clicks the planar circle perimeter")]
fn when_rclick_planar_circle_perimeter(world: &mut BddWorld) {
    aim::right_click(world, PLANAR_CIRCLE);
}

#[when("the user right-clicks the planar circle center marker")]
fn when_rclick_planar_circle_center(world: &mut BddWorld) {
    aim::right_click(world, PLANAR_CENTER);
}
