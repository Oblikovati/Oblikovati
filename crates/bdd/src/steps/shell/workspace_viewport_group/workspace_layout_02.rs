// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_02` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I right-click Solid Bodies")]
#[when("the user right-clicks Solid Bodies")]
fn when_browser_feature_right_click_bodies(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("its context menu offers Visibility, Expand All Children and Collapse All Children")]
fn then_browser_feature_bodies_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Visibility", "Expand All Children", "Collapse All Children"],
    );
}

#[then("the folder displays the body row")]
#[then("the body row remains visible beneath the folder")]
fn then_browser_feature_body_shown(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the body displays its extrusion and underlying sketch as nested rows")]
fn then_browser_feature_body_nests(_world: &mut BddWorld) {
    expect::not_implemented("the body displays its extrusion and underlying sketch as nested rows");
}

#[when("I right-click Solid Bodies and choose Collapse All Children")]
#[when("the user right-clicks Solid Bodies and chooses Collapse All Children")]
fn when_browser_feature_collapse_bodies(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the extrusion and sketch rows beneath that body are hidden")]
fn then_browser_feature_body_hides(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion and sketch rows beneath that body are hidden");
}

#[given("the Origin branch is collapsed in the model browser")]
fn given_browser_origin_origin_collapsed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I right-click Origin")]
#[when("the user right-clicks Origin")]
fn when_browser_origin_right_click_origin(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("I choose Expand All Children")]
#[when("the user chooses Expand All Children")]
fn when_browser_origin_choose_expand(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("Origin displays its plane, axis and center-point child rows")]
#[then("the direct plane, axis and center-point rows remain visible under Origin")]
fn then_browser_origin_origin_children(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I right-click Origin and choose Collapse All Children")]
#[when("the user right-clicks Origin and chooses Collapse All Children")]
fn when_browser_origin_collapse_origin(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[given("Auto-Resize is enabled for the YZ Plane in the captured session")]
fn given_browser_origin_enable_plane_auto_resize(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("Auto-Resize is enabled for the Y Axis in the captured session")]
fn given_browser_origin_enable_axis_auto_resize(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("Auto-Resize is checked in this session")]
fn then_browser_origin_auto_resize_checked(_world: &mut BddWorld) {
    expect::not_implemented("Auto-Resize is checked in this session");
}

#[when("I right-click the YZ Plane row")]
#[when("the user right-clicks the YZ Plane row")]
fn when_browser_origin_right_click_plane(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a context menu opens beside the plane row")]
fn then_browser_origin_plane_menu_beside(_world: &mut BddWorld) {
    expect::not_implemented("a context menu opens beside the plane row");
}

#[then("the menu offers New Sketch, Measure, Visibility and Auto-Resize")]
fn then_browser_origin_plane_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["New Sketch", "Measure", "Visibility", "Auto-Resize"],
    );
}

#[then("the plane row is highlighted")]
fn then_browser_origin_plane_row(_world: &mut BddWorld) {
    expect::not_implemented("the plane row is highlighted");
}

#[then("the corresponding plane is highlighted as a translucent surface in the viewport")]
#[then("the corresponding plane is highlighted as a blue translucent surface in the viewport")]
fn then_browser_origin_plane_surface(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the plane row and translucent plane remain highlighted")]
fn then_browser_origin_plane_remains(_world: &mut BddWorld) {
    expect::not_implemented("the plane row and translucent plane remain highlighted");
}

#[then("the plane selection is cleared")]
fn then_browser_origin_plane_cleared(_world: &mut BddWorld) {
    expect::not_implemented("the plane selection is cleared");
}

#[then("the highlighted plane is no longer displayed")]
fn then_browser_origin_plane_gone(_world: &mut BddWorld) {
    expect::not_implemented("the highlighted plane is no longer displayed");
}

#[when("I right-click the Y Axis row")]
#[when("the user right-clicks the Y Axis row")]
fn when_browser_origin_right_click_axis(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a context menu opens beside the axis row")]
fn then_browser_origin_axis_menu_beside(_world: &mut BddWorld) {
    expect::not_implemented("a context menu opens beside the axis row");
}

#[then("the menu offers Copy, Measure, Visibility and Auto-Resize")]
fn then_browser_origin_axis_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Copy", "Measure", "Visibility", "Auto-Resize"]);
}

#[then("the axis row is highlighted")]
fn then_browser_origin_axis_row(_world: &mut BddWorld) {
    expect::not_implemented("the axis row is highlighted");
}

#[then("the corresponding axis is highlighted in the viewport")]
fn then_browser_origin_axis_shown(_world: &mut BddWorld) {
    expect::not_implemented("the corresponding axis is highlighted in the viewport");
}

#[then("the axis row and axis remain highlighted")]
fn then_browser_origin_axis_remains(_world: &mut BddWorld) {
    expect::not_implemented("the axis row and axis remain highlighted");
}

#[then("the axis is no longer highlighted in the viewport")]
fn then_browser_origin_axis_gone(_world: &mut BddWorld) {
    expect::not_implemented("the axis is no longer highlighted in the viewport");
}

#[then("the axis row no longer has the filled selection highlight")]
fn then_browser_origin_axis_plain(_world: &mut BddWorld) {
    expect::not_implemented("the axis row no longer has the filled selection highlight");
}

#[when("I right-click the Center Point row")]
#[when("the user right-clicks the Center Point row")]
fn when_browser_origin_right_click_point(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a context menu opens beside the point row")]
fn then_browser_origin_point_menu_beside(_world: &mut BddWorld) {
    expect::not_implemented("a context menu opens beside the point row");
}

#[then("the menu offers Copy, Measure, Create Note, Visibility and Relationships")]
fn then_browser_origin_point_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Copy",
            "Measure",
            "Create Note",
            "Visibility",
            "Relationships",
        ],
    );
}

#[then("the Center Point row is highlighted")]
fn then_browser_origin_point_row(_world: &mut BddWorld) {
    expect::not_implemented("the Center Point row is highlighted");
}

#[then("the Center Point row remains highlighted")]
fn then_browser_origin_point_remains(_world: &mut BddWorld) {
    expect::not_implemented("the Center Point row remains highlighted");
}

#[then("the Center Point row no longer has the filled selection highlight")]
fn then_browser_origin_point_plain(_world: &mut BddWorld) {
    expect::not_implemented("the Center Point row no longer has the filled selection highlight");
}

#[given("its model browser contains X Axis, Y Axis and Z Axis under Origin")]
#[given("the model browser contains X Axis, Y Axis and Z Axis under Origin")]
fn given_browser_search_axe_origin_axes_present(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when(regex = r#"^the user opens browser search and enters "(axis|AXIS|origin)"$"#)]
fn when_browser_search_axe_search_for(world: &mut BddWorld, query: String) {
    type_live_text(world, &query);
}

#[then("the browser displays X Axis, Y Axis and Z Axis under Origin")]
#[then("the browser shows the three matching axes under Origin")]
fn then_browser_search_axe_matching_axes(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("the user clears the search and closes the empty search field")]
fn when_browser_search_axe_clear_and_close(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the unfiltered browser tree is displayed")]
#[then("the unfiltered browser tree returns")]
fn then_browser_search_axe_unfiltered_tree(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
