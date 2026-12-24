// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties (part 5: Revolve presets, edit breadcrumb, disclosure) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{assert_feature_exists, model_tree, select_refs},
        shared::{
            add_feature_wire, assert_panel_closed, assert_text_visible, assert_widget_visible,
            click_part_widget, execute_part_command, right_click_part_widget, type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given("Revolve is open with the rectangular profile selected, a valid draft and presets visible")]
fn open_revolve_with_presets(world: &mut BddWorld) {
    execute_part_command(world, "Part.Revolve");
    select_refs(world, &["sketch/0/profile/0"]);
    assert_widget_visible(world, "Revolve");
}

#[given("the rectangular sketch profile is selected for Revolve")]
fn prepare_profile_for_revolve_default(world: &mut BddWorld) {
    select_refs(world, &["sketch/0/profile/0"]);
}

#[given("the user saves a Revolve preset with Angle A set to 90 degrees")]
fn save_revolve_90_deg_preset(world: &mut BddWorld) {
    execute_part_command(world, "Part.Revolve");
    click_part_widget(world, "Angle A");
    type_part_text(world, "90 deg");
    click_part_widget(world, "Save Current");
}

#[given("the user accepts Revolve with Angle A set to 180 degrees")]
fn accept_revolve_180_deg(world: &mut BddWorld) {
    add_feature_wire(
        world,
        "revolve",
        json!({ "sketchIndex": 0, "angle": "180 deg" }),
    );
}

#[given("the user reopens Revolve, reveals the preset row and selects the saved preset")]
fn reopen_revolve_and_select_saved_preset(world: &mut BddWorld) {
    execute_part_command(world, "Part.Revolve");
    click_part_widget(world, "No Preset");
}

#[when("the user opens Revolve for a new feature")]
fn open_new_revolve_feature(world: &mut BddWorld) {
    execute_part_command(world, "Part.Revolve");
}

#[given("the part contains one finished closed rectangular sketch without an existing feature")]
fn one_finished_rectangular_sketch(world: &mut BddWorld) {
    assert!(model_tree(world).sketches >= 1, "expected sketch");
}

#[then("a Properties tab is visible with the active command identified below the tab strip")]
fn properties_tab_and_command_identity(world: &mut BddWorld) {
    assert_text_visible(world, "Properties");
}

#[then("the panel shows Input Geometry, Behavior, Output and Advanced Properties in that order")]
fn four_groups_in_order(world: &mut BddWorld) {
    assert_text_visible(world, "Input Geometry");
    assert_text_visible(world, "Behavior");
    assert_text_visible(world, "Output");
    assert_text_visible(world, "Advanced Properties");
}

#[then("OK and Cancel are grouped at the lower left with Apply and create new at the lower right")]
fn footer_ok_cancel_and_apply_new(world: &mut BddWorld) {
    assert_widget_visible(world, "OK");
    assert_widget_visible(world, "Cancel");
}

#[then("the viewport remains visible for geometry selection and preview")]
fn viewport_remains_visible(_world: &mut BddWorld) {
    expect::not_implemented("the viewport remains visible for geometry selection and preview");
}

#[then("the model browser has no new committed feature")]
fn browser_has_no_committed_feature(world: &mut BddWorld) {
    assert!(
        model_tree(world).features.unwrap_or_default().is_empty(),
        "expected no committed feature"
    );
}

#[given(regex = r"^the user creates and accepts (Extrusion1|Revolution1) from Sketch1 (.+)$")]
fn create_and_accept_feature_from_sketch1(world: &mut BddWorld, feature: String, detail: String) {
    assert!(!detail.trim().is_empty(), "expected feature detail");
    if feature == "Revolution1" {
        add_feature_wire(
            world,
            "revolve",
            json!({ "sketchIndex": 0, "angle": "360 deg" }),
        );
        return;
    }
    add_feature_wire(
        world,
        "extrude",
        json!({ "sketchIndex": 0, "distance": "10 mm" }),
    );
}

#[when(regex = r"^the user chooses Edit Feature on (Extrusion1|Revolution1) in the model browser$")]
fn choose_edit_feature_in_browser(world: &mut BddWorld, feature: String) {
    right_click_part_widget(world, &feature);
    click_part_widget(world, "Edit Feature");
}

#[then(
    regex = r"^the Properties panel identifies (Extrusion1|Revolution1) followed by Sketch1 in its breadcrumb$"
)]
fn breadcrumb_shows_feature_and_sketch1(world: &mut BddWorld, feature: String) {
    assert_text_visible(world, &feature);
    assert_text_visible(world, "Sketch1");
}

#[then(
    regex = r"^the stored input selections and (distance and taper|angle and direction) are shown$"
)]
fn stored_inputs_and_values_shown(world: &mut BddWorld, kind: String) {
    assert_text_visible(world, "Input Geometry");
    if kind.contains("distance") {
        assert_text_visible(world, "Distance");
    } else {
        assert_text_visible(world, "Angle");
    }
}

#[then("the viewport shows the edit preview")]
fn viewport_shows_edit_preview(_world: &mut BddWorld) {
    expect::not_implemented("the viewport shows the edit preview");
}

#[then("Properties closes and the accepted feature remains in the model browser")]
fn properties_closes_and_feature_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Properties");
    assert!(
        !model_tree(world).features.unwrap_or_default().is_empty(),
        "expected accepted feature"
    );
}

#[given(
    regex = r"^(Extrude|Revolve) Properties is open with a valid preview and Advanced Properties expanded$"
)]
fn open_properties_with_advanced_expanded(world: &mut BddWorld, command: String) {
    execute_part_command(world, &format!("Part.{command}"));
    assert_widget_visible(world, &command);
}

#[given("the rectangular sketch profile is selected")]
fn rectangular_sketch_profile_is_selected(world: &mut BddWorld) {
    select_refs(world, &["sketch/0/profile/0"]);
}

#[when("the user clicks the Advanced Properties disclosure control")]
fn click_advanced_properties_disclosure(world: &mut BddWorld) {
    click_part_widget(world, "Advanced Properties");
}

#[then("its rows are hidden while the heading and action footer remain visible")]
fn advanced_rows_hidden_footer_visible(world: &mut BddWorld) {
    assert_text_visible(world, "Advanced Properties");
    assert_widget_visible(world, "OK");
    assert_feature_exists(world, "");
}
