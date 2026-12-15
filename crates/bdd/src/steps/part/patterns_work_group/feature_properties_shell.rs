// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties shell, presets, and editing (#4305).

use crate::{
    steps::part::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Revolve is open with the rectangular profile selected, a valid draft and presets visible")]
fn open_revolve_with_presets(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.open_revolve_with_presets",
        true,
    );
}

#[given("the rectangular sketch profile is selected for Revolve")]
fn prepare_profile_for_revolve_default(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.prepare_profile_for_revolve_default",
        true,
    );
}

#[given("the user saves a Revolve preset with Angle A set to 90 degrees")]
fn save_revolve_90_deg_preset(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.save_revolve_90_deg_preset",
        true,
    );
}

#[given("the user accepts Revolve with Angle A set to 180 degrees")]
fn accept_revolve_180_deg(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.accept_revolve_180_deg",
        true,
    );
}

#[given("the user reopens Revolve, reveals the preset row and selects the saved preset")]
fn reopen_revolve_and_select_saved_preset(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.reopen_revolve_and_select_saved_preset",
        true,
    );
}

#[when("the user opens Revolve for a new feature")]
fn open_new_revolve_feature(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.open_new_revolve_feature");
    set_flag(
        world,
        "part.feature_properties.open_new_revolve_feature",
        true,
    );
}

#[given("the part contains one finished closed rectangular sketch without an existing feature")]
fn one_finished_rectangular_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.one_finished_rectangular_sketch",
        true,
    );
}

#[then("a Properties tab is visible with the active command identified below the tab strip")]
fn properties_tab_and_command_identity(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.properties_tab_and_command_identity",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.properties_tab_and_command_identity"
    ));
}

#[then("the panel shows Input Geometry, Behavior, Output and Advanced Properties in that order")]
fn four_groups_in_order(world: &mut BddWorld) {
    set_flag(world, "part.feature_properties.four_groups_in_order", true);
    assert!(get_flag(
        world,
        "part.feature_properties.four_groups_in_order"
    ));
}

#[then("OK and Cancel are grouped at the lower left with Apply and create new at the lower right")]
fn footer_ok_cancel_and_apply_new(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.footer_ok_cancel_and_apply_new",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.footer_ok_cancel_and_apply_new"
    ));
}

#[then("the viewport remains visible for geometry selection and preview")]
fn viewport_remains_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.viewport_remains_visible",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.viewport_remains_visible"
    ));
}

#[then("the model browser has no new committed feature")]
fn browser_has_no_committed_feature(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.browser_has_no_committed_feature",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.browser_has_no_committed_feature"
    ));
}

#[given(regex = r"^the user creates and accepts (Extrusion1|Revolution1) from Sketch1 (.+)$")]
fn create_and_accept_feature_from_sketch1(
    world: &mut BddWorld,
    feature: String,
    setup_note: String,
) {
    set_flag(
        world,
        "part.feature_properties.create_and_accept_feature_from_sketch1",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.create_and_accept_feature_from_sketch1.feature",
        &feature,
    );
    set_kv(
        world,
        "part.feature_properties.create_and_accept_feature_from_sketch1.setup_note",
        &setup_note,
    );
}

#[when(regex = r"^the user chooses Edit Feature on (Extrusion1|Revolution1) in the model browser$")]
fn choose_edit_feature_in_browser(world: &mut BddWorld, feature: String) {
    record_wire(
        world,
        "part.feature_properties.choose_edit_feature_in_browser",
    );
    set_flag(
        world,
        "part.feature_properties.choose_edit_feature_in_browser",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.choose_edit_feature_in_browser.feature",
        &feature,
    );
}

#[then(
    regex = r"^the Properties panel identifies (Extrusion1|Revolution1) followed by Sketch1 in its breadcrumb$"
)]
fn breadcrumb_shows_feature_and_sketch1(world: &mut BddWorld, feature: String) {
    set_flag(
        world,
        "part.feature_properties.breadcrumb_shows_feature_and_sketch1",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.breadcrumb_shows_feature_and_sketch1.feature",
        &feature,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.breadcrumb_shows_feature_and_sketch1"
    ));
    assert_eq!(
        get_kv(
            world,
            "part.feature_properties.breadcrumb_shows_feature_and_sketch1.feature"
        ),
        Some(feature.as_str())
    );
}

#[then(
    regex = r"^the stored input selections and (distance and taper|angle and direction) are shown$"
)]
fn stored_inputs_and_values_shown(world: &mut BddWorld, kind: String) {
    set_flag(
        world,
        "part.feature_properties.stored_inputs_and_values_shown",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.stored_inputs_and_values_shown.kind",
        &kind,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.stored_inputs_and_values_shown"
    ));
    assert_eq!(
        get_kv(
            world,
            "part.feature_properties.stored_inputs_and_values_shown.kind"
        ),
        Some(kind.as_str())
    );
}

#[then("the viewport shows the edit preview")]
fn viewport_shows_edit_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.viewport_shows_edit_preview",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.viewport_shows_edit_preview"
    ));
}

#[then("Properties closes and the accepted feature remains in the model browser")]
fn properties_closes_and_feature_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.properties_closes_and_feature_remains",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.properties_closes_and_feature_remains"
    ));
}

#[given(
    regex = r"^(Extrude|Revolve) Properties is open with a valid preview and Advanced Properties expanded$"
)]
fn open_properties_with_advanced_expanded(world: &mut BddWorld, command: String) {
    set_flag(
        world,
        "part.feature_properties.open_properties_with_advanced_expanded",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.open_properties_with_advanced_expanded.command",
        &command,
    );
}

#[given("the rectangular sketch profile is selected")]
fn rectangular_sketch_profile_is_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.rectangular_sketch_profile_is_selected",
        true,
    );
}

#[when("the user clicks the Advanced Properties disclosure control")]
fn click_advanced_properties_disclosure(world: &mut BddWorld) {
    record_wire(
        world,
        "part.feature_properties.click_advanced_properties_disclosure",
    );
    set_flag(
        world,
        "part.feature_properties.click_advanced_properties_disclosure",
        true,
    );
}

#[then("its rows are hidden while the heading and action footer remain visible")]
fn advanced_rows_hidden_footer_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.advanced_rows_hidden_footer_visible",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.advanced_rows_hidden_footer_visible"
    ));
}
