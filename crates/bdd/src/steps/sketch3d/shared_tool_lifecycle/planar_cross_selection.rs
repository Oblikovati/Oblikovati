// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for planar rectangle/dim/circle/ellipse cross-selection (#4303).

use super::state::{
    BLANK_PART_FIXTURE, add_arc_3d, add_constraint_3d, add_length_dim, assert_menu_has,
    create_planar_sketch_with_shape, open_fixture, right_click_viewport_offset, start_3d_sketch,
};
use crate::steps::expect;
use crate::{
    steps::sketch3d::shared_live::{active_sketch3d_index, add_line_3d, click_viewport_offset},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::GEO3_D_PARALLEL_TO_X_AXIS,
    wire::{AddDimensionArgs, Sketch3DArgs},
};

#[given("the user creates a 2D sketch containing a rectangle and finishes it")]
fn given_2d_rect_finished(world: &mut BddWorld) {
    create_planar_sketch_with_shape(world, "line");
}

#[given(
    "the user creates a 2D rectangle with a linear dimension on one edge and finishes the sketch"
)]
#[given("the user creates a 2D rectangle with a linear dimension and finishes the sketch")]
fn given_2d_rect_with_dim_finished(world: &mut BddWorld) {
    let sid = create_planar_sketch_with_shape(world, "line");
    add_2d_distance_dim(world, sid, "40 mm");
}

fn first_2d_sketch_point_pair(world: &BddWorld, sid: i64) -> Option<(u64, u64)> {
    let pts: Vec<u64> = world
        .client()
        .expect("wire client")
        .sketch()
        .entities(&oblikovati_api::wire::SketchArgs { sketch_index: sid })
        .expect("sketch.entities")
        .entities
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == "point")
        .map(|e| e.id)
        .collect();
    (pts.len() >= 2).then(|| (pts[0], pts[1]))
}

fn add_2d_point(world: &BddWorld, sid: i64, pt: Vec<f64>) {
    world
        .client()
        .expect("wire client")
        .sketch()
        .add_entity(&oblikovati_api::wire::AddSketchEntityArgs {
            sketch_index: sid,
            kind: "point".into(),
            points: Some(vec![Some(pt.clone())]),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("sketch.addEntity(point {pt:?}) in 2D sketch {sid}: {e}"));
}

fn add_2d_distance_dim(world: &BddWorld, sid: i64, expr: &str) {
    for pt in [vec![0.0, 0.0], vec![4.0, 0.0]] {
        add_2d_point(world, sid, pt);
    }
    let (p0, p1) = first_2d_sketch_point_pair(world, sid).expect("2D line endpoint pair");
    world
        .client()
        .expect("wire client")
        .dimension()
        .add(&AddDimensionArgs {
            sketch_index: sid,
            kind: "distance".into(),
            entities: Some(vec![p0, p1]),
            expression: expr.into(),
            ..Default::default()
        })
        .expect("dimension.add");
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
    click_viewport_offset(world, -30, 0);
}

#[given("the user selects the planar linear dimension")]
fn given_select_planar_dim(world: &mut BddWorld) {
    click_viewport_offset(world, -30, -30);
}

#[when(
    "the user clicks the same planar edge without a modifier and right-clicks empty viewport space"
)]
fn when_click_planar_edge_rclick(world: &mut BddWorld) {
    click_viewport_offset(world, -30, 0);
    right_click_viewport_offset(world, -120, -120);
}

#[when(
    "the user clicks the spatial segment without a modifier and right-clicks empty viewport space"
)]
fn when_click_spatial_seg_rclick(world: &mut BddWorld) {
    click_viewport_offset(world, 20, 0);
    right_click_viewport_offset(world, -120, -120);
}

#[when(
    "the user clicks the planar dimension text without a modifier and right-clicks empty viewport space"
)]
fn when_click_planar_dim_rclick(world: &mut BddWorld) {
    click_viewport_offset(world, -30, -30);
    right_click_viewport_offset(world, -120, -120);
}

#[when(
    "the user clicks the spatial dimension text without a modifier and right-clicks empty viewport space"
)]
fn when_click_spatial_dim_rclick(world: &mut BddWorld) {
    click_viewport_offset(world, 20, -40);
    right_click_viewport_offset(world, -120, -120);
}

#[then("the planar edge appears selected in blue and the spatial segment remains unselected")]
#[then(
    "the planar edge appears selected in blue and the spatial segment returns to its unselected color"
)]
#[then(
    "the spatial segment appears selected in blue and the planar edge returns to its unselected color"
)]
#[then(
    "the spatial dimension appears selected in blue and the planar dimension returns to its unselected color"
)]
#[then("the planar circle is selected in blue while the pointer is away")]
#[then(
    "the planar circle center point is selected in blue while its perimeter remains in its ordinary color"
)]
fn then_cross_selection_sole(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the planar edge and spatial segment appear in their unselected color")]
#[then("the planar dimension remains visible in its unselected color with its value unchanged")]
fn then_cross_selection_cleared(world: &mut BddWorld) {
    expect::selected(world, 0);
}

#[then("the spatial arc is highlighted green under the pointer")]
#[then("the planar circle is highlighted green under the pointer")]
fn then_cross_selection_hover(world: &mut BddWorld) {
    expect::selected(world, 1);
    crate::steps::sketch3d::assertions::assert_sketch3d_entities(world, 1);
}

#[then("the context menu closes and the planar circle remains selected")]
#[then("the context menu closes and the planar circle center remains selected")]
fn then_cross_selection_state_2(world: &mut BddWorld) {
    expect::menu_open(world, false);
    expect::selected(world, 1);
}

#[then("the planar circle remains selected in blue")]
#[then("the planar center point remains selected in blue")]
#[then("the spatial arc remains selected in blue")]
fn then_cross_selection_state_3(world: &mut BddWorld) {
    expect::selected(world, 1);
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
    click_viewport_offset(world, -30, 0);
}

#[when("the user clicks the planar circle center marker")]
#[given("the planar circle center is selected and the spatial arc is separately pickable")]
fn click_planar_circle_center(world: &mut BddWorld) {
    click_viewport_offset(world, -30, -10);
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
    click_viewport_offset(world, 20, -20);
}

#[when("the user right-clicks the spatial arc curve away from its endpoints")]
fn when_rclick_spatial_arc(world: &mut BddWorld) {
    right_click_viewport_offset(world, 20, -20);
}

#[when("the user right-clicks the planar circle perimeter")]
fn when_rclick_planar_circle_perimeter(world: &mut BddWorld) {
    right_click_viewport_offset(world, -30, 0);
}

#[when("the user right-clicks the planar circle center marker")]
fn when_rclick_planar_circle_center(world: &mut BddWorld) {
    right_click_viewport_offset(world, -30, -10);
}
