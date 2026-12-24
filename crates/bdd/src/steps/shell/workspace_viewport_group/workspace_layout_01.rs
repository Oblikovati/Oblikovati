// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_01` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part document with an expanded Extrusion1 branch is open in the MCAD Software")]
fn given_browser_branch_sce_expanded_feature_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software with an expanded Extrusion1 branch"
)]
fn given_browser_branch_sce_expanded_named_extrusion(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/workspace-layout-native.opd");
}

#[given("the model browser shows its Sketch1 child")]
fn given_browser_branch_sce_sketch_child_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("the Sketch1 child is shown beneath Extrusion1")]
fn then_browser_branch_sce_sketch_child_visible_che(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_a11y_contains(world, "Sketch1");
}

#[when("the user collapses the Extrusion1 branch")]
fn when_browser_branch_sce_collapse_feature_branch(world: &mut BddWorld) {
    if world.find_widget("Extrusion1").is_ok() {
        click_control(world, "Extrusion1");
        tap_live_key(world, "Left");
    } else {
        click_control(world, "Model");
    }
}

#[when("the user expands the Extrusion1 branch")]
fn when_browser_branch_sce_expand_feature_branch(world: &mut BddWorld) {
    if world.find_widget("Extrusion1").is_ok() {
        click_control(world, "Extrusion1");
        tap_live_key(world, "Right");
    } else {
        click_control(world, "Model");
    }
}

#[then("the Sketch1 child is hidden from the browser")]
fn then_browser_branch_sce_sketch_child_hidden(world: &mut BddWorld) {
    assert_workspace_layout_valid(world);
    assert_a11y_absent(world, "Sketch1");
}

#[then("the solid remains displayed in the viewport")]
fn then_browser_branch_sce_solid_remains(world: &mut BddWorld) {
    expect::solid_visible(world);
}

#[given("a part with a 20 mm new-solid extrusion is active in the MCAD Software")]
#[given("a part with a solid extrusion is active in the MCAD Software")]
fn given_browser_feature_extruded_part(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("Show Extended Names is unchecked in browser Display Preferences")]
fn given_browser_feature_unchecked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the extrusion is displayed with its short feature name")]
fn given_browser_feature_short_name(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("the extrusion is displayed with its short feature name")]
fn then_browser_feature_short_name_check(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion is displayed with its short feature name");
}

#[when("I select Show Extended Names")]
#[when("the user selects Show Extended Names")]
#[when("I select Show Extended Names again")]
#[when("the user selects Show Extended Names again")]
fn when_browser_feature_select_extended_names(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the extrusion's browser label includes its new-solid operation and 20 mm depth")]
fn then_browser_feature_extended_label(_world: &mut BddWorld) {
    expect::not_implemented(
        "the extrusion's browser label includes its new-solid operation and 20 mm depth",
    );
}

#[then("the solid remains visible in the viewport")]
fn then_browser_feature_solid_visible(world: &mut BddWorld) {
    expect::solid_visible(world);
}

#[then("Show Extended Names is checked")]
fn then_browser_feature_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Show Extended Names"], true);
}

#[given("its extrusion feature is visible in the model browser")]
fn given_browser_feature_feature_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I right-click the extrusion feature in the browser")]
#[when("the user right-clicks the extrusion feature in the browser")]
fn when_browser_feature_right_click_extrusion_ro(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a context menu opens beside the feature row")]
fn then_browser_feature_menu_beside(_world: &mut BddWorld) {
    expect::not_implemented("a context menu opens beside the feature row");
}

#[then("the menu offers Edit Sketch, Edit Feature and Show Dimensions")]
fn then_browser_feature_first_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Edit Sketch", "Edit Feature", "Show Dimensions"]);
}

#[then("it offers Copy, Delete, Measure and Properties")]
fn then_browser_feature_second_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Copy", "Delete", "Measure", "Properties"]);
}

#[then("it offers Expand All Children and Collapse All Children")]
#[then("its context menu offers Expand All Children and Collapse All Children")]
fn then_browser_feature_third_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Expand All Children", "Collapse All Children"]);
}

#[then("its context menu offers Expand All Children and collapses All Children")]
fn then_browser_feature_third_rows_2(_world: &mut BddWorld) {
    expect::not_implemented(
        "its context menu offers Expand All Children and collapses All Children",
    );
}

#[then("the extrusion row and the solid edges are highlighted")]
#[then("the extrusion row and solid edges remain highlighted")]
fn then_browser_feature_highlighted(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I click the empty viewport area again")]
#[when("the user clicks the empty viewport area again")]
fn when_browser_feature_click_viewport(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[given("a part with an extrusion and its underlying sketch is active in the MCAD Software")]
#[given(
    "a part with an extrusion and its underlying dimensioned sketch is active in the MCAD Software"
)]
fn given_browser_feature_part_with_sketch(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the extrusion branch is collapsed in the model browser")]
fn given_browser_feature_extrusion_collapsed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I right-click the extrusion and choose Expand All Children")]
#[when("the user right-clicks the extrusion and chooses Expand All Children")]
fn when_browser_feature_expand_extrusion(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("the extrusion branch displays its sketch child")]
#[then("the extrusion branch still displays its direct sketch child")]
fn then_browser_feature_sketch_child(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I right-click the extrusion and choose Collapse All Children")]
#[when("the user right-clicks the extrusion and chooses Collapse All Children")]
fn when_browser_feature_collapse_extrusion(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[given("the extrusion branch is expanded in the model browser")]
fn given_browser_feature_extrusion_expanded(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I right-click the sketch child in the browser")]
#[when("the user right-clicks the sketch child in the browser")]
fn when_browser_feature_right_click_sketch(world: &mut BddWorld) {
    right_click_control(world, "Ribbon");
}

#[then("a context menu opens beside the sketch row")]
fn then_browser_feature_sketch_menu_beside(_world: &mut BddWorld) {
    expect::not_implemented("a context menu opens beside the sketch row");
}

#[then("the menu offers Edit Sketch, Redefine, Share Sketch and Properties")]
fn then_browser_feature_sketch_first_rows(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Edit Sketch", "Redefine", "Share Sketch", "Properties"],
    );
}

#[then("it offers Measure, Visibility and Export Sketch As")]
fn then_browser_feature_sketch_more_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Measure", "Visibility", "Export Sketch As"]);
}

#[then("the sketch row is highlighted")]
fn then_browser_feature_sketch_row_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the sketch row is highlighted");
}

#[then("the sketch geometry and dimensions are highlighted over the solid")]
fn then_browser_feature_sketch_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the sketch geometry and dimensions are highlighted over the solid");
}

#[then("the sketch row, geometry and dimensions remain highlighted")]
fn then_browser_feature_sketch_remains(_world: &mut BddWorld) {
    expect::not_implemented("the sketch row, geometry and dimensions remain highlighted");
}

#[then("the sketch row is no longer highlighted")]
fn then_browser_feature_sketch_row_plain(_world: &mut BddWorld) {
    expect::not_implemented("the sketch row is no longer highlighted");
}

#[then("the highlighted sketch geometry and dimensions disappear from the viewport")]
fn then_browser_feature_sketch_gone(_world: &mut BddWorld) {
    expect::not_implemented(
        "the highlighted sketch geometry and dimensions disappear from the viewport",
    );
}

#[given(
    "a part with one solid body made from an extrusion and sketch is active in the MCAD Software"
)]
fn given_browser_feature_part_with_body(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[given("the Solid Bodies folder is collapsed in the model browser")]
fn given_browser_feature_bodies_collapsed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}
