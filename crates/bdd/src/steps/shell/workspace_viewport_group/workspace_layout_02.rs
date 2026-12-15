// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_02` (#4307).

use crate::steps::shell::helpers::{set_kv, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I right-click Solid Bodies")]
#[when("the user right-clicks Solid Bodies")]
fn when_browser_feature_right_click_bodies(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.right_click_bodies",
    );
}

#[then("its context menu offers Visibility, Expand All Children and Collapse All Children")]
fn then_browser_feature_bodies_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.bodies_rows");
}

#[then("the folder displays the body row")]
#[then("the body row remains visible beneath the folder")]
fn then_browser_feature_body_shown(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.body_shown");
}

#[then("the body displays its extrusion and underlying sketch as nested rows")]
fn then_browser_feature_body_nests(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.body_nests");
}

#[when("I right-click Solid Bodies and choose Collapse All Children")]
#[when("the user right-clicks Solid Bodies and chooses Collapse All Children")]
fn when_browser_feature_collapse_bodies(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_feature.collapse_bodies");
}

#[then("the extrusion and sketch rows beneath that body are hidden")]
fn then_browser_feature_body_hides(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.body_hides");
}

#[given("the Origin branch is collapsed in the model browser")]
fn given_browser_origin_origin_collapsed(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_origin.origin_collapsed");
}

#[when("I right-click Origin")]
#[when("the user right-clicks Origin")]
fn when_browser_origin_right_click_origin(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_origin.right_click_origin",
    );
}

#[when("I choose Expand All Children")]
#[when("the user chooses Expand All Children")]
fn when_browser_origin_choose_expand(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_origin.choose_expand");
}

#[then("Origin displays its plane, axis and center-point child rows")]
#[then("the direct plane, axis and center-point rows remain visible under Origin")]
fn then_browser_origin_origin_children(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.origin_children");
}

#[when("I right-click Origin and choose Collapse All Children")]
#[when("the user right-clicks Origin and chooses Collapse All Children")]
fn when_browser_origin_collapse_origin(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_origin.collapse_origin");
}

#[given("Auto-Resize is enabled for the YZ Plane in the captured session")]
fn given_browser_origin_enable_plane_auto_resize(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_origin.enable_plane_auto_resize",
    );
}

#[given("Auto-Resize is enabled for the Y Axis in the captured session")]
fn given_browser_origin_enable_axis_auto_resize(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_origin.enable_axis_auto_resize",
    );
}

#[then("Auto-Resize is checked in this session")]
fn then_browser_origin_auto_resize_checked(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_origin.auto_resize_checked",
    );
}

#[when("I right-click the YZ Plane row")]
#[when("the user right-clicks the YZ Plane row")]
fn when_browser_origin_right_click_plane(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_origin.right_click_plane",
    );
}

#[then("a context menu opens beside the plane row")]
fn then_browser_origin_plane_menu_beside(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_origin.plane_menu_beside",
    );
}

#[then("the menu offers New Sketch, Measure, Visibility and Auto-Resize")]
fn then_browser_origin_plane_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.plane_rows");
}

#[then("the plane row is highlighted")]
fn then_browser_origin_plane_row(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.plane_row");
}

#[then("the corresponding plane is highlighted as a translucent surface in the viewport")]
#[then("the corresponding plane is highlighted as a blue translucent surface in the viewport")]
fn then_browser_origin_plane_surface(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.plane_surface");
}

#[then("the plane row and translucent plane remain highlighted")]
fn then_browser_origin_plane_remains(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.plane_remains");
}

#[then("the plane selection is cleared")]
fn then_browser_origin_plane_cleared(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.plane_cleared");
}

#[then("the highlighted plane is no longer displayed")]
fn then_browser_origin_plane_gone(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.plane_gone");
}

#[when("I right-click the Y Axis row")]
#[when("the user right-clicks the Y Axis row")]
fn when_browser_origin_right_click_axis(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_origin.right_click_axis");
}

#[then("a context menu opens beside the axis row")]
fn then_browser_origin_axis_menu_beside(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.axis_menu_beside");
}

#[then("the menu offers Copy, Measure, Visibility and Auto-Resize")]
fn then_browser_origin_axis_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.axis_rows");
}

#[then("the axis row is highlighted")]
fn then_browser_origin_axis_row(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.axis_row");
}

#[then("the corresponding axis is highlighted in the viewport")]
fn then_browser_origin_axis_shown(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.axis_shown");
}

#[then("the axis row and axis remain highlighted")]
fn then_browser_origin_axis_remains(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.axis_remains");
}

#[then("the axis is no longer highlighted in the viewport")]
fn then_browser_origin_axis_gone(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.axis_gone");
}

#[then("the axis row no longer has the filled selection highlight")]
fn then_browser_origin_axis_plain(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.axis_plain");
}

#[when("I right-click the Center Point row")]
#[when("the user right-clicks the Center Point row")]
fn when_browser_origin_right_click_point(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_origin.right_click_point",
    );
}

#[then("a context menu opens beside the point row")]
fn then_browser_origin_point_menu_beside(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_origin.point_menu_beside",
    );
}

#[then("the menu offers Copy, Measure, Create Note, Visibility and Relationships")]
fn then_browser_origin_point_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.point_rows");
}

#[then("the Center Point row is highlighted")]
fn then_browser_origin_point_row(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.point_row");
}

#[then("the Center Point row remains highlighted")]
fn then_browser_origin_point_remains(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.point_remains");
}

#[then("the Center Point row no longer has the filled selection highlight")]
fn then_browser_origin_point_plain(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_origin.point_plain");
}

#[given("its model browser contains X Axis, Y Axis and Z Axis under Origin")]
#[given("the model browser contains X Axis, Y Axis and Z Axis under Origin")]
fn given_browser_search_axe_origin_axes_present(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.origin_axes_present",
    );
}

#[when(regex = r#"^the user opens browser search and enters "(axis|AXIS|origin)"$"#)]
fn when_browser_search_axe_search_for(world: &mut BddWorld, query: String) {
    set_kv(
        world,
        "workspace_layout.browser_search_axes.search_for",
        query,
    );
    step_op(world, "workspace_layout", "browser_search_axes.search_for");
}

#[then("the browser displays X Axis, Y Axis and Z Axis under Origin")]
#[then("the browser shows the three matching axes under Origin")]
fn then_browser_search_axe_matching_axes(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.matching_axes",
    );
}

#[when("the user clears the search and closes the empty search field")]
fn when_browser_search_axe_clear_and_close(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_search_axes.clear_and_close",
    );
}

#[then("the unfiltered browser tree is displayed")]
#[then("the unfiltered browser tree returns")]
fn then_browser_search_axe_unfiltered_tree(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_search_axes.unfiltered_tree",
    );
}
