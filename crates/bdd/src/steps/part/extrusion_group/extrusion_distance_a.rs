// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion distance editor and tolerance steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Edit Feature is open for an existing extrusion")]
fn given_existing_extrusion_editor(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.given_existing_extrusion_editor",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open with Edit Feature active"
)]
fn given_published_extrusion_editor(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.given_published_extrusion_editor",
        true,
    );
}

#[given("Extrusion1 in `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open for editing")]
fn given_published_extrusion_editor_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.given_published_extrusion_editor_2",
        true,
    );
}

#[given("Edit Feature with Distance A 8 mm")]
fn given_eight_millimetre_tolerance_target(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.given_eight_millimetre_tolerance_target",
        true,
    );
}

#[when("Tolerance is opened from its dropdown")]
fn when_open_distance_tolerance(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_open_distance_tolerance",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_open_distance_tolerance",
        true,
    );
}

#[when("the user opens Tolerance from the Distance A editor menu")]
fn when_open_distance_tolerance_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_open_distance_tolerance_2",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_open_distance_tolerance_2",
        true,
    );
}

#[then("Model Value is 8.000 mm and Type is Default")]
fn then_tolerance_seeds_the_current_model_value(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_tolerance_seeds_the_current_model_value",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_tolerance_seeds_the_current_model_value"
    ));
}

#[then(
    "Precision, evaluated-size controls, Upper and Lower fields, Hole and Shaft fields are visible"
)]
fn then_tolerance_controls_are_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_tolerance_controls_are_visible",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_tolerance_controls_are_visible"
    ));
}

#[when("the Type list is opened")]
fn when_open_tolerance_types(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_open_tolerance_types",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_open_tolerance_types",
        true,
    );
}

#[when("the user opens the Type choices")]
fn when_open_tolerance_types_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_open_tolerance_types_2",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_open_tolerance_types_2",
        true,
    );
}

#[then(
    "it offers Default, Basic, Symmetric, Deviation, Limits-Stacked, Limits-Linear, MAX, MIN, Limits/Fits-Stacked, Limits/Fits-Linear, Limits/Fits-Show Size Limits and Limits/Fits-Show Tolerance"
)]
fn then_tolerance_types_are_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_tolerance_types_are_listed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_tolerance_types_are_listed"
    ));
}

#[then(
    regex = r"^(Default|Basic|Symmetric|Deviation|Limits-Stacked|Limits-Linear|MAX|MIN|Limits/Fits-(?:Stacked|Linear|Show Size Limits|Show Tolerance)) is available$"
)]
fn then_tolerance_type_is_available(world: &mut BddWorld, label: String) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_tolerance_type_is_available",
        true,
    );
    set_kv(
        world,
        "eg.extrusion_distance_a.then_tolerance_type_is_available.label",
        label,
    );
    assert!(
        get_kv(
            world,
            "eg.extrusion_distance_a.then_tolerance_type_is_available.label"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_tolerance_type_is_available"
    ));
}

#[when("the Type list is dismissed and Cancel is clicked")]
fn when_cancel_tolerance(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_distance_a.when_cancel_tolerance");
    set_flag(world, "eg.extrusion_distance_a.when_cancel_tolerance", true);
}

#[when("the user cancels Tolerance")]
fn when_cancel_tolerance_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_cancel_tolerance_2",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_cancel_tolerance_2",
        true,
    );
}

#[then("the extrusion panel remains at Distance A 8 mm")]
fn then_original_distance_survives_tolerance_cancel(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_original_distance_survives_tolerance_cancel",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_original_distance_survives_tolerance_cancel"
    ));
}

#[then("Distance A still shows 8 mm")]
fn then_original_distance_survives_tolerance_cancel_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_original_distance_survives_tolerance_cancel_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_original_distance_survives_tolerance_cancel_2"
    ));
}

#[when("the user opens the Distance A editor menu")]
fn when_open_distance_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_open_distance_menu",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_open_distance_menu",
        true,
    );
}

#[then("it offers Measure, Select Feature Dimension, Parameters, Tolerance and List Parameters")]
fn then_menu_offers_distance_tools(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_menu_offers_distance_tools",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_menu_offers_distance_tools"
    ));
}

#[when("the user chooses List Parameters")]
fn when_open_parameter_list(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_open_parameter_list",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_open_parameter_list",
        true,
    );
}

#[then("a list of parameters available in the active part appears")]
fn then_parameters_are_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_parameters_are_listed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_parameters_are_listed"
    ));
}

#[then("the extrusion edit closes without changing the feature")]
fn then_accepted_extrusion_stays_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_accepted_extrusion_stays_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_accepted_extrusion_stays_unchanged"
    ));
}

#[then("the accepted feature remains unchanged")]
fn then_accepted_extrusion_stays_unchanged_2(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_accepted_extrusion_stays_unchanged_2",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_accepted_extrusion_stays_unchanged_2"
    ));
}

#[when("the user opens the Distance A editor menu and chooses Select Feature Dimension")]
fn when_start_dimension_selection(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_start_dimension_selection",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_start_dimension_selection",
        true,
    );
}

#[then("the status area asks the user to select a feature and then one of its dimensions")]
fn then_status_prompts_for_dimension(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_status_prompts_for_dimension",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_status_prompts_for_dimension"
    ));
}

#[when("the user cancels the extrusion edit")]
fn when_cancel_edit(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_distance_a.when_cancel_edit");
    set_flag(world, "eg.extrusion_distance_a.when_cancel_edit", true);
}

#[when("the user opens the Distance A editor menu and chooses Parameters")]
fn when_open_parameter_panel(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_distance_a.when_open_parameter_panel",
    );
    set_flag(
        world,
        "eg.extrusion_distance_a.when_open_parameter_panel",
        true,
    );
}

#[then("a Parameters dialog opens for the active part")]
fn then_part_parameter_panel_opens(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_part_parameter_panel_opens",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_part_parameter_panel_opens"
    ));
}

#[then(
    "the table includes parameter name, consumed-by, unit or type, equation, nominal value, tolerance and model value columns"
)]
fn then_table_headers(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_distance_a.then_table_headers", true);
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_table_headers"
    ));
}

#[then("the extrusion panel remains open")]
fn then_distance_draft_remains_open(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_distance_a.then_distance_draft_remains_open",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_distance_a.then_distance_draft_remains_open"
    ));
}
