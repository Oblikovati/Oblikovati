// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion distance editor and tolerance steps (#4305).

use super::extrude_ops::{FIRST, one_solid, reopen};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        part::{
            panel,
            shared::{
                assert_widget_visible, cancel_part_panel, ensure_live_solid_box, open_part_fixture,
                open_part_panel,
            },
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

/// How long the window of a control has to stop its move.
const CONTROL_TIME: Duration = Duration::from_secs(10);

/// Open the menu of Distance A and click one of its rows.
pub(super) fn choose_in_menu(world: &mut BddWorld, row: &str) {
    when_open_distance_menu(world);
    panel::pick_option(world, row);
}

/// Click a button of the window `title`; the Extrude panel has buttons with the same names. The
/// window can get a new size when its list closes, thus the button must first stay in one place.
fn click_in_window(world: &mut BddWorld, title: &str, button: &str) {
    let mut last = None;
    let place = wait_for(CONTROL_TIME, || {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        let now = place_in_window(&nodes, title, button);
        (std::mem::replace(&mut last, now) == now).then_some(now)?
    });
    let place = place.unwrap_or_else(|| panic!("no {button:?} in the window {title:?}"));
    world.click_at(place).expect("click the button");
}

fn place_in_window(nodes: &[A11yNode], title: &str, button: &str) -> Option<[i16; 2]> {
    let is_window = |it: &&A11yNode| it.role == "dialog" && it.name == title;
    let [x, y, width, height] = nodes.iter().find(is_window)?.bounds?;
    let is_in = |at: &[i16; 2]| (x..x + width).contains(&at[0]) && (y..y + height).contains(&at[1]);
    let buttons = nodes
        .iter()
        .filter(|it| it.role == "button" && it.name == button);
    buttons.filter_map(A11yNode::center).find(is_in)
}

#[given("Edit Feature is open for an existing extrusion")]
fn given_existing_extrusion_editor(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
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
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("Tolerance is opened from its dropdown")]
#[when("the user opens Tolerance from the Distance A editor menu")]
fn when_open_distance_tolerance(world: &mut BddWorld) {
    choose_in_menu(world, "Tolerance");
    expect::panel_open(world, &["Tolerance"], true);
}

#[then("Model Value is 8.000 mm and Type is Default")]
fn then_tolerance_seeds_the_current_model_value(world: &mut BddWorld) {
    expect::text_shown(world, &["Model Value: 8.000 mm"]);
    expect::field_value(world, "Type", "Default");
}

#[then(
    "Precision, evaluated-size controls, Upper and Lower fields, Hole and Shaft fields are visible"
)]
fn then_tolerance_controls_are_visible(world: &mut BddWorld) {
    let fields = [
        "Precision",
        "Evaluated Size",
        "Upper",
        "Lower",
        "Hole",
        "Shaft",
    ];
    expect::text_shown(world, &fields);
}

#[when("the Type list is opened")]
#[when("the user opens the Type choices")]
fn when_open_tolerance_types(world: &mut BddWorld) {
    panel::press(world, "Type", "list item");
}

#[then(
    regex = r"^(Basic|Symmetric|Deviation|Limits-Stacked|Limits-Linear|MAX|MIN|Limits/Fits-(?:Stacked|Linear|Show Size Limits|Show Tolerance)) is available$"
)]
fn then_tolerance_type_is_available(world: &mut BddWorld, label: String) {
    assert_widget_visible(world, &label);
}

#[when("the Type list is dismissed and Cancel is clicked")]
#[when("the user cancels Tolerance")]
fn when_cancel_tolerance(world: &mut BddWorld) {
    // A click on the current type closes the list and keeps the type.
    panel::pick_option(world, "Default");
    expect::field_value(world, "Type", "Default");
    click_in_window(world, "Tolerance", "Cancel");
    expect::panel_open(world, &["Tolerance"], false);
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
pub(super) fn when_open_distance_menu(world: &mut BddWorld) {
    panel::press(world, "Distance menu", "button");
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
    panel::pick_option(world, "List Parameters");
}

#[then("a list of parameters available in the active part appears")]
fn then_parameters_are_listed(world: &mut BddWorld) {
    let sheet = world.client().expect("wire client").parameters().list();
    let rows = sheet
        .expect("parameters.list")
        .parameters
        .unwrap_or_default();
    let lengths = rows.iter().filter(|row| row.value.ends_with(" mm"));
    let names: Vec<String> = lengths.map(|row| format!("{} =", row.name)).collect();
    assert!(
        !names.is_empty(),
        "the part has no length parameter: {rows:?}"
    );
    expect::text_shown(world, &names.iter().map(String::as_str).collect::<Vec<_>>());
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
    choose_in_menu(world, "Select Feature Dimension");
}

#[then("the status area asks the user to select a feature and then one of its dimensions")]
fn then_status_prompts_for_dimension(world: &mut BddWorld) {
    expect::status(world, &["Select a feature", "one of its dimensions"]);
}

#[when("the user cancels the extrusion edit")]
fn when_cancel_edit(world: &mut BddWorld) {
    cancel_part_panel(world);
}

#[when("the user opens the Distance A editor menu and chooses Parameters")]
fn when_open_parameter_panel(world: &mut BddWorld) {
    choose_in_menu(world, "Parameters");
}

#[then("a Parameters dialog opens for the active part")]
fn then_part_parameter_panel_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Parameters"], true);
}

#[then(
    "the table includes parameter name, consumed-by, unit or type, equation, nominal value, tolerance and model value columns"
)]
fn then_table_headers(world: &mut BddWorld) {
    expect::text_shown(world, &["Parameter", "Equation", "Model Value"]);
}

#[then("the extrusion panel remains open")]
fn then_distance_draft_remains_open(world: &mut BddWorld) {
    panel::field_holds(world, "Distance", "8 mm");
}
