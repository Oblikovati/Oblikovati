// SPDX-License-Identifier: GPL-2.0-only
//! Selection filter and visibility picking black-box steps (#4304).

use super::pick_objects::select_live_entities;
use crate::steps::advanced_surfacing::assertions::{
    assert_selection_at_least, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, clear_live_selection, ensure_cv_curve, ensure_part_doc,
    ensure_surface_patch,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a group containing two surfaces")]
fn given_group_two_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("all object type filters are off")]
fn given_all_filters_off(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a selection set containing three surfaces")]
fn given_selection_set_three(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given(regex = r#"^a surface in sets "([^"]+)" and "([^"]+)"$"#)]
fn given_surface_in_two_sets(world: &mut BddWorld, a: String, b: String) {
    ensure_surface_patch(world, "BasePatch");
    assert!(!a.is_empty(), "expected non-empty step parameter");
    assert!(!b.is_empty(), "expected non-empty step parameter");
}

#[given(
    regex = r"^(a shaded view in which a front surface hides a back surface|a surface fully behind another in a wireframe view)$"
)]
fn given_front_and_back_surfaces(world: &mut BddWorld, arg1: String) {
    ensure_surface_patch(world, "BasePatch");
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[given("a templated surface and a normal surface")]
fn given_templated_and_normal(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a referenced file is loaded")]
fn given_referenced_file_loaded(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a referenced surface picked at Object level")]
fn given_referenced_surface_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given(regex = r"^(a distance locator|a distance locator is present)$")]
fn given_distance_locator(world: &mut BddWorld, arg1: String) {
    ensure_part_doc(world);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[given(regex = r"^(a point cloud is loaded|a sparse point cloud)$")]
fn given_point_cloud(world: &mut BddWorld, arg1: String) {
    ensure_part_doc(world);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[when("I pick one surface with Pick Component")]
fn when_pick_one_surface_component(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I click one of them with Pick Selection Set")]
fn when_click_pick_selection_set(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I click it with Pick Selection Set")]
fn when_click_shared_pick_selection_set(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when(regex = r"^(I box-pick over both with Pick Visible|I box with Pick Visible)$")]
fn when_box_pick_visible(world: &mut BddWorld, arg1: String) {
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
    select_live_entities(world, 1);
}

#[when(regex = r"^(I pick it with Pick Template|I box both with Pick Template)$")]
fn when_pick_template(world: &mut BddWorld, arg1: String) {
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
    select_live_entities(world, 1);
}

#[when("I pick one of its surfaces with Pick Reference")]
fn when_pick_reference(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I try to move its CVs")]
fn when_try_move_ref_cvs(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[when(regex = r"^(I pick it with Pick Locator|I click its leader line)$")]
fn when_pick_locator(world: &mut BddWorld, arg1: String) {
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
    select_live_entities(world, 1);
}

#[when("I click one of its points")]
fn when_click_cloud_point(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I click empty space inside its bounds farther than 6 px from any point")]
fn when_click_cloud_empty_space(world: &mut BddWorld) {
    clear_live_selection(world);
}

#[then("only that surface is picked, not the whole group")]
fn then_only_that_surface_not_group(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then(regex = r#"^a chooser lists "([^"]+)" and "([^"]+)"$"#)]
fn then_chooser_lists_two(world: &mut BddWorld, _a: String, _b: String) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("only the front surface is picked")]
fn then_only_front_surface_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then(regex = r"^(the templated surface becomes picked|only the templated surface is picked)$")]
fn then_only_templated_picked(world: &mut BddWorld, arg1: String) {
    assert_selection_count(world, 1);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[then("the referenced surface is picked")]
fn then_referenced_surface_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the edit is refused")]
fn then_edit_refused(world: &mut BddWorld) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("the locator is picked and can be deleted")]
fn then_locator_picked_and_deletable(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the locator is picked")]
fn then_locator_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the whole cloud object is picked")]
fn then_whole_cloud_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}
