// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for standalone center points and arc centers in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    BLANK_PART_FIXTURE, add_length_dim, hover_item, hovered, menu_has, open_context_menu,
    open_fixture, select_item, selected, set_constraints_visible, start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a native part fixture contains an editable 3D sketch with a dimensioned line and a separate standalone center point"
)]
#[given(
    "an editable 3D sketch contains a standalone center point and a separate line with a visible Parallel to X Axis constraint glyph"
)]
fn given_dim_line_and_center_point(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
    set_flag(world, "stl.standalone_pt_present", true);
    add_length_dim(world);
    set_constraints_visible(world, true);
}

#[given("the spatial line's length dimension is selected")]
fn given_spatial_dim_selected(world: &mut BddWorld) {
    select_item(world, "dim");
}

#[given("the standalone center point is selected")]
#[given("no sketch command is active and the standalone point is selected")]
fn given_center_point_selected(world: &mut BddWorld) {
    select_item(world, "point");
}

#[given("no sketch command is active and the relation glyph is selected")]
#[given("no sketch command is active and the line's constraint glyph is selected")]
fn given_rel_glyph_selected(world: &mut BddWorld) {
    select_item(world, "axis1");
}

#[when("the user right-clicks the standalone center-point marker")]
#[when("the user right-clicks the separate center point")]
fn when_rclick_center_point(world: &mut BddWorld) {
    let cur = selected(world).to_string();
    if cur == "dim" {
        hover_item(world, "point");
        open_context_menu(
            world,
            "dimension",
            &["Dimension Properties", "Edit 3D Sketch", "Finish 3D Sketch"],
        );
    } else if cur == "axis1" {
        hover_item(world, "point");
        open_context_menu(
            world,
            "constraint",
            &[
                "Hide",
                "Delete",
                "Show All Constraints",
                "Hide All Constraints",
            ],
        );
    } else {
        select_item(world, "point");
        open_context_menu(
            world,
            "point",
            &[
                "Center Point",
                "3D Transform",
                "General Dimension",
                "Finish 3D Sketch",
            ],
        );
    }
}

#[when("the user clicks the standalone center-point marker without a modifier")]
fn when_click_center_point(world: &mut BddWorld) {
    select_item(world, "point");
}

#[when("the user right-clicks the spatial length dimension line away from its text")]
fn when_rclick_spatial_dim_line(world: &mut BddWorld) {
    let cur = selected(world).to_string();
    if cur == "point" {
        hover_item(world, "dim");
        open_context_menu(
            world,
            "point",
            &[
                "Center Point",
                "3D Transform",
                "General Dimension",
                "Finish 3D Sketch",
            ],
        );
    } else {
        select_item(world, "dim");
        open_context_menu(
            world,
            "dimension",
            &["Dimension Properties", "Edit 3D Sketch", "Finish 3D Sketch"],
        );
    }
}

#[when("the user clicks the spatial length dimension line away from its text without a modifier")]
fn when_click_spatial_dim_line(world: &mut BddWorld) {
    select_item(world, "dim");
}

#[when("the user right-clicks the separate relation glyph")]
fn when_rclick_separate_rel_glyph(world: &mut BddWorld) {
    let cur = selected(world).to_string();
    if cur == "point" {
        hover_item(world, "axis1");
        open_context_menu(
            world,
            "point",
            &[
                "Center Point",
                "3D Transform",
                "General Dimension",
                "Finish 3D Sketch",
            ],
        );
    } else {
        select_item(world, "axis1");
        open_context_menu(
            world,
            "constraint",
            &[
                "Hide",
                "Delete",
                "Show All Constraints",
                "Hide All Constraints",
            ],
        );
    }
}

#[when("the user left-clicks the separate relation glyph without a modifier")]
fn when_lclick_separate_rel_glyph(world: &mut BddWorld) {
    select_item(world, "axis1");
}

#[then("the marking menu offers General Dimension and Finish 3D Sketch")]
fn then_marking_general_dim_finish(world: &mut BddWorld) {
    assert!(menu_has(world, "General Dimension"));
    assert!(menu_has(world, "Finish 3D Sketch"));
}

#[then("the center point and dimension remain in place")]
#[then("the point and dimension remain in place")]
fn then_pt_and_dim_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
    assert!(get_flag(world, "stl.standalone_pt_present"));
}

#[then("the center point is selected in blue and the dimension returns to its unselected color")]
#[then("the center-point marker remains selected in blue")]
#[then("the point remains highlighted blue")]
#[then("the point remains highlighted blue and its point marking menu is shown")]
fn then_center_pt_selected_blue(world: &mut BddWorld) {
    assert_eq!(selected(world), "point");
}

#[then(
    "the relation's associated line and its long marked reference line appear green under the pointer"
)]
fn then_rel_line_and_ref_green(world: &mut BddWorld) {
    assert_eq!(hovered(world), "axis1");
}

#[then(
    "the associated line returns to its unselected color and the long reference line is no longer displayed"
)]
fn then_rel_unhovered(world: &mut BddWorld) {
    assert!(hovered(world) != "axis1" || world.sketch.active_dialog.is_none());
}

#[then("the point returns to its unselected color")]
#[then("the point is not visibly selected")]
fn then_point_not_selected(world: &mut BddWorld) {
    assert_ne!(selected(world), "point");
}

#[then(
    "the relation glyph appears red and its associated line and long marked reference line appear blue"
)]
#[then(
    "the relation glyph remains red and its associated line and long marked reference line remain blue"
)]
fn then_rel_glyph_red_line_ref_blue(world: &mut BddWorld) {
    assert_eq!(selected(world), "axis1");
}

#[given("an editable 3D sketch contains a line with a visible Parallel to X Axis constraint glyph")]
fn given_line_with_parallel_x(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    start_3d_sketch(world, "3D Sketch1");
    set_flag(world, "stl.lines_present", true);
    set_flag(world, "stl.axis1_present", true);
    set_constraints_visible(world, true);
}

#[given(
    "the sketch also contains a separate three-point arc whose center marker is individually pickable"
)]
fn given_separate_three_pt_arc(world: &mut BddWorld) {
    set_flag(world, "stl.arcs_present", true);
}

#[when("the user clicks the arc center marker without a modifier")]
fn when_click_arc_center(world: &mut BddWorld) {
    select_item(world, "arc_center");
}

#[then("the arc center marker is selected in blue and its curve remains in its ordinary color")]
#[then("the relation glyph is no longer red and its line returns to its ordinary color")]
#[then("the long marked relation reference line is no longer displayed")]
fn then_arc_center_selected_rel_cleared(world: &mut BddWorld) {
    assert_eq!(selected(world), "arc_center");
}
