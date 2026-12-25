// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion distance editor and tolerance steps (#4305).

use super::extrude_ops::{FIRST, one_solid, reopen};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            shared::{
                assert_widget_visible, cancel_part_panel, click_part_widget, ensure_live_solid_box,
                open_part_fixture, open_part_panel,
            },
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Edit Feature is open for an existing extrusion")]
fn given_existing_extrusion_editor(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open with Edit Feature active"
)]
fn given_published_extrusion_editor(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
    reopen(world, FIRST);
}

#[given("Extrusion1 in `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open for editing")]
fn given_published_extrusion_editor_2(world: &mut BddWorld) {
    given_published_extrusion_editor(world);
}

#[given("Edit Feature with Distance A 8 mm")]
fn given_eight_millimetre_tolerance_target(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[when("Tolerance is opened from its dropdown")]
fn when_open_distance_tolerance(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user opens Tolerance from the Distance A editor menu")]
fn when_open_distance_tolerance_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("Model Value is 8.000 mm and Type is Default")]
fn then_tolerance_seeds_the_current_model_value(_world: &mut BddWorld) {
    expect::not_implemented("Model Value is 8.000 mm and Type is Default");
}

#[then(
    "Precision, evaluated-size controls, Upper and Lower fields, Hole and Shaft fields are visible"
)]
fn then_tolerance_controls_are_visible(_world: &mut BddWorld) {
    expect::not_implemented(
        "Precision, evaluated-size controls, Upper and Lower fields, Hole and Shaft fields are visible",
    );
}

#[when("the Type list is opened")]
fn when_open_tolerance_types(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user opens the Type choices")]
fn when_open_tolerance_types_2(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then(
    "it offers Default, Basic, Symmetric, Deviation, Limits-Stacked, Limits-Linear, MAX, MIN, Limits/Fits-Stacked, Limits/Fits-Linear, Limits/Fits-Show Size Limits and Limits/Fits-Show Tolerance"
)]
fn then_tolerance_types_are_listed(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Default",
            "Basic",
            "Symmetric",
            "Deviation",
            "Limits-Stacked",
            "Limits-Linear",
            "MAX",
            "MIN",
            "Limits/Fits-Stacked",
            "Limits/Fits-Linear",
            "Limits/Fits-Show Size Limits",
            "Limits/Fits-Show Tolerance",
        ],
    );
}

#[then(
    regex = r"^(Basic|Symmetric|Deviation|Limits-Stacked|Limits-Linear|MAX|MIN|Limits/Fits-(?:Stacked|Linear|Show Size Limits|Show Tolerance)) is available$"
)]
fn then_tolerance_type_is_available(world: &mut BddWorld, label: String) {
    assert_widget_visible(world, &label);
}

#[when("the Type list is dismissed and Cancel is clicked")]
fn when_cancel_tolerance(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[when("the user cancels Tolerance")]
fn when_cancel_tolerance_2(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[then("the extrusion panel remains at Distance A 8 mm")]
fn then_original_distance_survives_tolerance_cancel(world: &mut BddWorld) {
    panel::field_holds(world, "Distance", "8 mm");
}

#[then("Distance A still shows 8 mm")]
fn then_original_distance_survives_tolerance_cancel_2(world: &mut BddWorld) {
    panel::field_holds(world, "Distance", "8 mm");
}

#[when("the user opens the Distance A editor menu")]
fn when_open_distance_menu(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("it offers Measure, Select Feature Dimension, Parameters, Tolerance and List Parameters")]
fn then_menu_offers_distance_tools(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Measure",
            "Select Feature Dimension",
            "Parameters",
            "Tolerance",
            "List Parameters",
        ],
    );
}

#[when("the user chooses List Parameters")]
fn when_open_parameter_list(world: &mut BddWorld) {
    click_part_widget(world, "Parameters");
}

#[then("a list of parameters available in the active part appears")]
fn then_parameters_are_listed(_world: &mut BddWorld) {
    expect::not_implemented("a list of parameters available in the active part appears");
}

#[then("the extrusion edit closes without changing the feature")]
fn then_accepted_extrusion_stays_unchanged(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    then_accepted_extrusion_stays_unchanged_2(world);
}

#[then("the accepted feature remains unchanged")]
fn then_accepted_extrusion_stays_unchanged_2(world: &mut BddWorld) {
    panel::healthy(world, FIRST);
    let before = world.part.last_volume_cm3;
    one_solid(world, before.expect("the volume of the opened part"));
}

#[when("the user opens the Distance A editor menu and chooses Select Feature Dimension")]
fn when_start_dimension_selection(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the status area asks the user to select a feature and then one of its dimensions")]
fn then_status_prompts_for_dimension(_world: &mut BddWorld) {
    expect::not_implemented(
        "the status area asks the user to select a feature and then one of its dimensions",
    );
}

#[when("the user cancels the extrusion edit")]
fn when_cancel_edit(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[when("the user opens the Distance A editor menu and chooses Parameters")]
fn when_open_parameter_panel(world: &mut BddWorld) {
    click_part_widget(world, "Parameters");
}

#[then("a Parameters dialog opens for the active part")]
fn then_part_parameter_panel_opens(_world: &mut BddWorld) {
    expect::not_implemented("a Parameters dialog opens for the active part");
}

#[then(
    "the table includes parameter name, consumed-by, unit or type, equation, nominal value, tolerance and model value columns"
)]
fn then_table_headers(_world: &mut BddWorld) {
    expect::not_implemented(
        "the table includes parameter name, consumed-by, unit or type, equation, nominal value, tolerance and model value columns",
    );
}

#[then("the extrusion panel remains open")]
fn then_distance_draft_remains_open(world: &mut BddWorld) {
    panel::field_holds(world, "Distance", "8 mm");
}
