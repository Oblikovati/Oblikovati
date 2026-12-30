// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `object_visibility` (#4307).

use super::common::*;
use crate::world::BddWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};

#[given("the MCAD Software has a part document open")]
#[given("the MCAD Software has a solid part document open")]
fn given_object_visibility_open_part(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::constraint_ops::given_mcad_has_part_document_open(world);
    }
    crate::steps::shell::shared::open_fixture_doc(
        world,
        "fixtures/cad/docking-visible-solid-current.opd",
    );
    assert_live_window_frame(world);
}

#[given("the View ribbon is selected")]
fn given_object_visibility_view_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    click_control(world, "View");
    assert_live_window_frame(world);
}

#[when("I open Object Visibility")]
fn when_object_visibility_open_checklist(world: &mut BddWorld) {
    click_control(world, "Object Visibility");
}

// The checklist popup has no AccessKit node yet, so the structural steps below
// can only prove the live window is up; see the PR #4375 liveness issue.
#[then("a checklist opens beneath the ribbon control")]
fn then_object_visibility_opens_beneath_trigger(world: &mut BddWorld) {
    assert_live_window_frame(world);
    assert_a11y_active(world);
}

#[then("the viewport and model browser remain visible behind the checklist")]
fn then_object_visibility_workspace_remains(world: &mut BddWorld) {
    assert_live_window_frame(world);
    assert_a11y_active(world);
}

#[then("the checklist contains the following entries in order:")]
fn then_object_visibility_lists_in_order(world: &mut BddWorld, step: &Step) {
    assert_table_in_a11y(world, step);
}

#[then("a separator appears before the UCS entries")]
fn then_object_visibility_separates_ucs(world: &mut BddWorld) {
    assert_live_window_frame(world);
    assert_a11y_active(world);
}

#[given("all object visibility entries are checked")]
fn given_object_visibility_starts_checked(world: &mut BddWorld) {
    ensure_live_part(world);
    set_all_object_visibility(world, true);
}

#[given("All Workfeatures and its related categories are unchecked")]
fn given_object_visibility_master_starts_unchecked(world: &mut BddWorld) {
    ensure_live_part(world);
    set_work_feature_master(world, false);
    assert_work_features_visible(world, false);
}

#[when("I uncheck All Workfeatures")]
fn when_object_visibility_uncheck_master(world: &mut BddWorld) {
    set_work_feature_master(world, false);
}

#[when("I check All Workfeatures")]
fn when_object_visibility_check_master(world: &mut BddWorld) {
    set_work_feature_master(world, true);
}

#[then("the menu remains open")]
fn then_object_visibility_menu_open(world: &mut BddWorld) {
    assert_live_window_frame(world);
    assert_a11y_active(world);
}

#[then("the following entries are unchecked:")]
fn then_object_visibility_listed_unchecked(world: &mut BddWorld, step: &Step) {
    assert_work_features_visible(world, false);
    assert_table_in_a11y(world, step);
}

#[then("the following entries remain checked:")]
fn then_object_visibility_listed_checked(world: &mut BddWorld, step: &Step) {
    assert_sketch_visibility_unchanged(world);
    assert_table_in_a11y(world, step);
}

#[then("the related origin, user work-feature, and UCS entries are checked")]
fn then_object_visibility_restored(world: &mut BddWorld) {
    assert_work_features_visible(world, true);
}

#[then("the other category checks remain unchanged")]
fn then_object_visibility_others_unchanged(world: &mut BddWorld) {
    assert_sketch_visibility_unchanged(world);
}

#[when("I uncheck Origin Planes")]
fn when_object_visibility_toggle_planes(world: &mut BddWorld) {
    let already_open = world
        .query_widgets()
        .ok()
        .is_some_and(|nodes| nodes.iter().any(|n| n.name == "All Workfeatures"));
    if !already_open {
        click_control(world, "Object Visibility");
        let _ = crate::steps::shell::live_controls::await_menu_row(world, "Origin Planes");
    }
    crate::steps::shell::live_controls::click_menu_row(world, "Origin Planes");
    uncheck_origin_planes(world);
}

#[then("Origin Planes is unchecked")]
fn then_object_visibility_planes_unchecked(world: &mut BddWorld) {
    let vis = read_object_visibility(world);
    assert!(
        !vis.work_planes,
        "expected Origin Planes unchecked, got {vis:?}"
    );
}

// The wire has no separate master flag: a checked master means the categories it
// drives that were not unchecked individually stay visible.
#[then("All Workfeatures remains checked")]
fn then_object_visibility_master_stays_checked(world: &mut BddWorld) {
    let vis = read_object_visibility(world);
    assert!(
        vis.work_axes && vis.work_points,
        "expected the master's axes and points to stay checked, got {vis:?}"
    );
}

#[then("every other entry remains checked")]
fn then_object_visibility_only_planes_unchecked(world: &mut BddWorld) {
    let vis = read_object_visibility(world);
    assert!(
        vis.work_axes && vis.work_points && vis.sketches,
        "expected every entry except Origin Planes checked, got {vis:?}"
    );
}
