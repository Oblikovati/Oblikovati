// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_01` (#4307).

use crate::steps::shell::helpers::{step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a part document with an expanded Extrusion1 branch is open in the MCAD Software")]
fn given_browser_branch_sce_expanded_feature_part(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_branch_scenario.expanded_feature_part",
    );
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software with an expanded Extrusion1 branch"
)]
fn given_browser_branch_sce_expanded_named_extrusion(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_branch_scenario.expanded_named_extrusion",
    );
}

#[given("the model browser shows its Sketch1 child")]
fn given_browser_branch_sce_sketch_child_visible(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_branch_scenario.sketch_child_visible",
    );
}

#[then("the Sketch1 child is shown beneath Extrusion1")]
fn then_browser_branch_sce_sketch_child_visible_che(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_branch_scenario.sketch_child_visible_check",
    );
}

#[when("the user collapses the Extrusion1 branch")]
#[when("the user expands the Extrusion1 branch")]
fn when_browser_branch_sce_toggle_feature_branch(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_branch_scenario.toggle_feature_branch",
    );
}

#[then("the Sketch1 child is hidden from the browser")]
fn then_browser_branch_sce_sketch_child_hidden(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_branch_scenario.sketch_child_hidden",
    );
}

#[then("the solid remains displayed in the viewport")]
fn then_browser_branch_sce_solid_remains(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_branch_scenario.solid_remains",
    );
}

#[given("a part with a 20 mm new-solid extrusion is active in the MCAD Software")]
#[given("a part with a solid extrusion is active in the MCAD Software")]
fn given_browser_feature_extruded_part(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_feature.extruded_part");
}

#[given("Show Extended Names is unchecked in browser Display Preferences")]
fn given_browser_feature_unchecked(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_feature.unchecked");
}

#[given("the extrusion is displayed with its short feature name")]
fn given_browser_feature_short_name(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_feature.short_name");
}

#[then("the extrusion is displayed with its short feature name")]
fn then_browser_feature_short_name_check(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_feature.short_name_check",
    );
}

#[when("I select Show Extended Names")]
#[when("the user selects Show Extended Names")]
#[when("I select Show Extended Names again")]
#[when("the user selects Show Extended Names again")]
fn when_browser_feature_select_extended_names(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.select_extended_names",
    );
}

#[then("the extrusion's browser label includes its new-solid operation and 20 mm depth")]
fn then_browser_feature_extended_label(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.extended_label");
}

#[then("the solid remains visible in the viewport")]
fn then_browser_feature_solid_visible(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.solid_visible");
}

#[then("Show Extended Names is checked")]
fn then_browser_feature_checked(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.checked");
}

#[given("its extrusion feature is visible in the model browser")]
fn given_browser_feature_feature_visible(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_feature.feature_visible");
}

#[when("I right-click the extrusion feature in the browser")]
#[when("the user right-clicks the extrusion feature in the browser")]
fn when_browser_feature_right_click_extrusion_ro(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.right_click_extrusion_row",
    );
}

#[then("a context menu opens beside the feature row")]
fn then_browser_feature_menu_beside(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.menu_beside");
}

#[then("the menu offers Edit Sketch, Edit Feature and Show Dimensions")]
fn then_browser_feature_first_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.first_rows");
}

#[then("it offers Copy, Delete, Measure and Properties")]
fn then_browser_feature_second_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.second_rows");
}

#[then("it offers Expand All Children and Collapse All Children")]
#[then("its context menu offers Expand All Children and Collapse All Children")]
#[then("its context menu offers Expand All Children and collapses All Children")]
fn then_browser_feature_third_rows(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.third_rows");
}

#[then("the extrusion row and the solid edges are highlighted")]
#[then("the extrusion row and solid edges remain highlighted")]
fn then_browser_feature_highlighted(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.highlighted");
}

#[when("I click the empty viewport area again")]
#[when("the user clicks the empty viewport area again")]
fn when_browser_feature_click_viewport(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_feature.click_viewport");
}

#[given("a part with an extrusion and its underlying sketch is active in the MCAD Software")]
#[given(
    "a part with an extrusion and its underlying dimensioned sketch is active in the MCAD Software"
)]
fn given_browser_feature_part_with_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.part_with_sketch",
    );
}

#[given("the extrusion branch is collapsed in the model browser")]
fn given_browser_feature_extrusion_collapsed(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.extrusion_collapsed",
    );
}

#[when("I right-click the extrusion and choose Expand All Children")]
#[when("the user right-clicks the extrusion and chooses Expand All Children")]
fn when_browser_feature_expand_extrusion(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.expand_extrusion",
    );
}

#[then("the extrusion branch displays its sketch child")]
#[then("the extrusion branch still displays its direct sketch child")]
fn then_browser_feature_sketch_child(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.sketch_child");
}

#[when("I right-click the extrusion and choose Collapse All Children")]
#[when("the user right-clicks the extrusion and chooses Collapse All Children")]
fn when_browser_feature_collapse_extrusion(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.collapse_extrusion",
    );
}

#[given("the extrusion branch is expanded in the model browser")]
fn given_browser_feature_extrusion_expanded(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.extrusion_expanded",
    );
}

#[when("I right-click the sketch child in the browser")]
#[when("the user right-clicks the sketch child in the browser")]
fn when_browser_feature_right_click_sketch(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.right_click_sketch",
    );
}

#[then("a context menu opens beside the sketch row")]
fn then_browser_feature_sketch_menu_beside(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_feature.sketch_menu_beside",
    );
}

#[then("the menu offers Edit Sketch, Redefine, Share Sketch and Properties")]
fn then_browser_feature_sketch_first_rows(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_feature.sketch_first_rows",
    );
}

#[then("it offers Measure, Visibility and Export Sketch As")]
fn then_browser_feature_sketch_more_rows(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_feature.sketch_more_rows",
    );
}

#[then("the sketch row is highlighted")]
fn then_browser_feature_sketch_row_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_feature.sketch_row_highlighted",
    );
}

#[then("the sketch geometry and dimensions are highlighted over the solid")]
fn then_browser_feature_sketch_highlighted(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_feature.sketch_highlighted",
    );
}

#[then("the sketch row, geometry and dimensions remain highlighted")]
fn then_browser_feature_sketch_remains(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.sketch_remains");
}

#[then("the sketch row is no longer highlighted")]
fn then_browser_feature_sketch_row_plain(world: &mut BddWorld) {
    step_check(
        world,
        "workspace_layout",
        "browser_feature.sketch_row_plain",
    );
}

#[then("the highlighted sketch geometry and dimensions disappear from the viewport")]
fn then_browser_feature_sketch_gone(world: &mut BddWorld) {
    step_check(world, "workspace_layout", "browser_feature.sketch_gone");
}

#[given(
    "a part with one solid body made from an extrusion and sketch is active in the MCAD Software"
)]
fn given_browser_feature_part_with_body(world: &mut BddWorld) {
    step_op(world, "workspace_layout", "browser_feature.part_with_body");
}

#[given("the Solid Bodies folder is collapsed in the model browser")]
fn given_browser_feature_bodies_collapsed(world: &mut BddWorld) {
    step_op(
        world,
        "workspace_layout",
        "browser_feature.bodies_collapsed",
    );
}
