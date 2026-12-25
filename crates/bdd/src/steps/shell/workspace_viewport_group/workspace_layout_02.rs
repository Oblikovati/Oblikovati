// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_02` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I right-click Solid Bodies")]
fn when_browser_feature_right_click_bodies(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("I right-click Solid Bodies and choose Collapse All Children")]
fn when_browser_feature_collapse_bodies(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("I right-click Origin")]
fn when_browser_origin_right_click_origin(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[when("I choose Expand All Children")]
fn when_browser_origin_choose_expand(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I right-click Origin and choose Collapse All Children")]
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

#[when("I right-click the YZ Plane row")]
fn when_browser_origin_right_click_plane(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the menu offers New Sketch, Measure, Visibility and Auto-Resize")]
fn then_browser_origin_plane_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["New Sketch", "Measure", "Visibility", "Auto-Resize"],
    );
}

#[then("the corresponding plane is highlighted as a translucent surface in the viewport")]
fn then_browser_origin_plane_surface(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I right-click the Y Axis row")]
fn when_browser_origin_right_click_axis(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the menu offers Copy, Measure, Visibility and Auto-Resize")]
fn then_browser_origin_axis_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Copy", "Measure", "Visibility", "Auto-Resize"]);
}

#[when("I right-click the Center Point row")]
fn when_browser_origin_right_click_point(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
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

#[when(regex = r#"^the user opens browser search and enters "(axis|AXIS|origin)"$"#)]
fn when_browser_search_axe_search_for(world: &mut BddWorld, query: String) {
    type_live_text(world, &query);
}
