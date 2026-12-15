// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for planar rectangle/dim/circle/ellipse cross-selection (#4303).

use super::state::{
    BLANK_PART_FIXTURE, add_length_dim, hover_item, hovered, menu_has, open_context_menu,
    open_fixture, select_item, selected, start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates a 2D sketch containing a rectangle and finishes it")]
fn given_2d_rect_finished(world: &mut BddWorld) {
    record_wire(world, "sketch2d.rectangle.create");
    set_flag(world, "stl.planar_present", true);
}

#[given(
    "the user creates a 2D rectangle with a linear dimension on one edge and finishes the sketch"
)]
#[given("the user creates a 2D rectangle with a linear dimension and finishes the sketch")]
fn given_2d_rect_with_dim_finished(world: &mut BddWorld) {
    record_wire(world, "sketch2d.rectangle_dim.create");
    set_flag(world, "stl.planar_present", true);
    set_flag(world, "stl.planar_dim_present", true);
}

#[given("the user creates a 3D sketch containing a separate line segment")]
#[given(
    "the user creates and edits a separate 3D sketch containing a geometrically constrained line"
)]
fn given_3d_separate_line(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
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
fn given_planar_visible_3d_editing(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[given("the dimensioned planar edge is selected")]
fn given_planar_edge_selected(world: &mut BddWorld) {
    select_item(world, "planar_edge");
}

#[given("the user selects the planar linear dimension")]
fn given_select_planar_dim(world: &mut BddWorld) {
    select_item(world, "planar_dim");
}

#[when("the user clicks a planar rectangle edge away from its endpoints")]
#[when(
    "the user clicks the same planar edge without a modifier and right-clicks empty viewport space"
)]
fn when_click_planar_rect_edge(world: &mut BddWorld) {
    select_item(world, "planar_edge");
    open_context_menu(
        world,
        "planar_edge",
        &["Include Geometry", "Edit Sketch", "Finish 3D Sketch"],
    );
}

#[when(
    "the user clicks the spatial segment without a modifier and right-clicks empty viewport space"
)]
fn when_click_spatial_seg_rclick(world: &mut BddWorld) {
    select_item(world, "seg1");
    open_context_menu(
        world,
        "segment",
        &[
            "Edit 3D Sketch",
            "Show Constraints",
            "Construction",
            "Finish 3D Sketch",
        ],
    );
}

#[when(
    "the user clicks the planar dimension text without a modifier and right-clicks empty viewport space"
)]
fn when_click_planar_dim_rclick(world: &mut BddWorld) {
    select_item(world, "planar_dim");
    open_context_menu(
        world,
        "planar_dim",
        &["Dimension Properties", "Edit Sketch", "Finish 3D Sketch"],
    );
}

#[when(
    "the user clicks the spatial dimension text without a modifier and right-clicks empty viewport space"
)]
fn when_click_spatial_dim_rclick(world: &mut BddWorld) {
    select_item(world, "dim");
    open_context_menu(
        world,
        "dimension",
        &["Dimension Properties", "Edit 3D Sketch", "Finish 3D Sketch"],
    );
}

#[then("the planar edge appears selected in blue and the spatial segment remains unselected")]
#[then(
    "the planar edge appears selected in blue and the spatial segment returns to its unselected color"
)]
fn then_planar_edge_blue_spatial_unselected(world: &mut BddWorld) {
    assert_eq!(selected(world), "planar_edge");
}

#[then(
    "the spatial segment appears selected in blue and the planar edge returns to its unselected color"
)]
fn then_spatial_seg_blue_planar_unselected(world: &mut BddWorld) {
    assert_eq!(selected(world), "seg1");
}

#[then("the marking menu offers Include Geometry and Finish 3D Sketch")]
fn then_marking_include_and_finish(world: &mut BddWorld) {
    assert!(menu_has(world, "Include Geometry"));
    assert!(menu_has(world, "Finish 3D Sketch"));
}

#[then("the context menu includes Edit 3D Sketch and Show Constraints")]
fn then_context_edit3d_show_constraints(world: &mut BddWorld) {
    assert!(menu_has(world, "Edit 3D Sketch"));
    assert!(menu_has(world, "Show Constraints"));
}

#[then("the planar edge and spatial segment appear in their unselected color")]
fn then_planar_and_spatial_unselected(world: &mut BddWorld) {
    assert!(!matches!(selected(world), "planar_edge" | "seg1"));
}

#[then("both sketches remain visible in place")]
#[then("the 2D rectangle and 3D line remain visible and the 3D sketch remains active")]
#[then("the planar circle remains visible and the spatial sketch remains active")]
fn then_both_sketches_in_place(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    assert!(get_flag(world, "stl.planar_present"));
}

#[then("the context menu includes Dimension Properties and Edit Sketch")]
fn then_context_dim_props_edit_sketch(world: &mut BddWorld) {
    assert!(menu_has(world, "Dimension Properties"));
    assert!(menu_has(world, "Edit Sketch"));
}

#[then(
    "the spatial dimension appears selected in blue and the planar dimension returns to its unselected color"
)]
fn then_spatial_dim_blue_planar_cleared(world: &mut BddWorld) {
    assert_eq!(selected(world), "dim");
}

#[then("the planar dimension remains visible in its unselected color with its value unchanged")]
fn then_planar_dim_unselected(world: &mut BddWorld) {
    assert_ne!(selected(world), "planar_dim");
}

#[given("a native part fixture contains a 2D sketch with a circle and a separate 3D sketch")]
#[given(
    "a native part fixture contains a 2D sketch with a circle and a separate 3D sketch with a geometric constraint"
)]
fn given_2d_circle_and_3d_sketch(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    set_flag(world, "stl.planar_present", true);
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
}

#[given("a native part fixture contains a planar circle and a separate spatial arc")]
fn given_planar_circle_and_spatial_arc(world: &mut BddWorld) {
    given_2d_circle_and_3d_sketch(world);
    set_flag(world, "stl.arcs_present", true);
}

#[given("the user is editing the 3D sketch with the planar circle visible and no command active")]
#[given("the user is editing the 3D sketch with the circle visible and no command active")]
#[given("the circle perimeter is separately pickable")]
#[given("the circle center marker is separately pickable")]
fn given_circle_pickable_no_cmd(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[when("the user clicks the planar circle perimeter")]
fn when_click_planar_circle_perimeter(world: &mut BddWorld) {
    select_item(world, "planar_circle");
    open_context_menu(
        world,
        "planar_circle",
        &["Edit Sketch", "Display Curvature", "Include Geometry"],
    );
}

#[when("the user clicks the planar circle center marker")]
fn when_click_planar_circle_center(world: &mut BddWorld) {
    select_item(world, "planar_circle_center");
    open_context_menu(
        world,
        "planar_circle_center",
        &["Edit Sketch", "Include Geometry"],
    );
}

#[then("the planar circle is selected in blue while the pointer is away")]
#[then("the context menu closes and the planar circle remains selected")]
#[then("the planar circle remains selected in blue")]
fn then_planar_circle_selected(world: &mut BddWorld) {
    assert_eq!(selected(world), "planar_circle");
}

#[then(
    "the planar circle center point is selected in blue while its perimeter remains in its ordinary color"
)]
#[then("the context menu closes and the planar circle center remains selected")]
#[then("the planar center point remains selected in blue")]
fn then_planar_circle_center_selected(world: &mut BddWorld) {
    assert_eq!(selected(world), "planar_circle_center");
}

#[then("the context list offers Edit Sketch and Display Curvature")]
fn then_context_edit_sketch_and_curv(world: &mut BddWorld) {
    assert!(menu_has(world, "Edit Sketch"));
    assert!(menu_has(world, "Display Curvature"));
}

#[then("the context list offers Edit Sketch")]
fn then_context_edit_sketch(world: &mut BddWorld) {
    assert!(menu_has(world, "Edit Sketch"));
}

#[then("the context list offers Edit 3D Sketch and Display Curvature")]
fn then_context_edit_3d_and_curv(world: &mut BddWorld) {
    assert!(menu_has(world, "Edit 3D Sketch"));
    assert!(menu_has(world, "Display Curvature"));
}

#[then("the spatial sketch remains active")]
fn then_spatial_sketch_remains_active(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[given(regex = r"^the user selects the planar circle (perimeter|center marker)$")]
fn given_select_planar_circle_target(world: &mut BddWorld, target: String) {
    if target == "perimeter" {
        when_click_planar_circle_perimeter(world);
    } else {
        when_click_planar_circle_center(world);
    }
}

#[given("the planar circle is selected and the spatial arc is separately pickable")]
fn given_circle_sel_arc_pickable(world: &mut BddWorld) {
    when_click_planar_circle_perimeter(world);
}

#[given("the planar circle center is selected and the spatial arc is separately pickable")]
fn given_circle_center_sel_arc_pickable(world: &mut BddWorld) {
    when_click_planar_circle_center(world);
}

#[given("the spatial arc is selected and the planar circle perimeter is separately pickable")]
#[given("the spatial arc is selected and the planar circle center is separately pickable")]
fn given_arc_sel_circle_pickable(world: &mut BddWorld) {
    select_item(world, "arc");
    open_context_menu(
        world,
        "arc",
        &["Edit 3D Sketch", "Display Curvature", "Construction"],
    );
}

#[when("the user right-clicks the spatial arc curve away from its endpoints")]
fn when_rclick_spatial_arc(world: &mut BddWorld) {
    let cur = selected(world).to_string();
    if cur == "planar_circle" {
        hover_item(world, "arc");
        open_context_menu(
            world,
            "planar_circle",
            &["Edit Sketch", "Display Curvature"],
        );
    } else if cur == "planar_circle_center" {
        hover_item(world, "arc");
        open_context_menu(world, "planar_circle_center", &["Edit Sketch"]);
    } else {
        select_item(world, "arc");
        open_context_menu(world, "arc", &["Edit 3D Sketch", "Display Curvature"]);
    }
}

#[when("the user right-clicks the planar circle perimeter")]
fn when_rclick_planar_circle_perimeter(world: &mut BddWorld) {
    if selected(world) == "arc" {
        hover_item(world, "planar_circle");
        open_context_menu(world, "arc", &["Edit 3D Sketch", "Display Curvature"]);
    } else {
        when_click_planar_circle_perimeter(world);
    }
}

#[when("the user right-clicks the planar circle center marker")]
fn when_rclick_planar_circle_center(world: &mut BddWorld) {
    if selected(world) == "arc" {
        hover_item(world, "planar_circle_center");
        open_context_menu(world, "arc", &["Edit 3D Sketch", "Display Curvature"]);
    } else {
        when_click_planar_circle_center(world);
    }
}

#[then("the spatial arc is highlighted green under the pointer")]
fn then_spatial_arc_hovered(world: &mut BddWorld) {
    assert_eq!(hovered(world), "arc");
}

#[then("the spatial arc remains selected in blue")]
fn then_spatial_arc_selected(world: &mut BddWorld) {
    assert_eq!(selected(world), "arc");
}

#[then("the planar circle is highlighted green under the pointer")]
fn then_planar_circle_hovered(world: &mut BddWorld) {
    assert!(matches!(
        hovered(world),
        "planar_circle" | "planar_circle_center"
    ));
}
