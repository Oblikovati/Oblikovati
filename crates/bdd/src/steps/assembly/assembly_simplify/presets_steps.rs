// SPDX-License-Identifier: GPL-2.0-only
//! Presets, section inspection, size exclusion, viewport picking, and status bar steps for `assembly-simplify` (#4302).

use super::{
    bring_into_view, button_is_on, choose_in_list, click_button, field_shows, open_list,
    open_section, rows_of_open_list,
};
use crate::{
    steps::{
        assembly::{
            component_copy_window::{ROW, node_center},
            helpers::click_widget_live,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{then, when};

const LEAST: &str = "Remove the least detail (small parts and features)";
const MODERATE: &str = "Remove moderate detail (medium sized parts and all listed features)";
const MOST: &str = "Remove the most detail (replace all parts with envelopes)";
const NO_PRESET: &str = "No Preset";
const NO_SIMPLIFICATION: &str = "No Simplification";

fn checks_are(world: &mut BddWorld, names: &[&str], on: bool) {
    for name in names {
        bring_into_view(world, name);
        expect::widget_checked(world, &[name], on);
    }
}

fn size_rule_is(world: &mut BddWorld, on: bool) {
    open_section(world, "Exclude Components", "Exclude parts by size");
    expect::widget_checked(world, &["Exclude parts by size"], on);
    match on {
        true => expect::field_enabled(world, "Max. Diagonal", true),
        false => expect::text_absent(world, &["Max. Diagonal"]),
    }
}

#[then(
    "the selected preset is \"Remove moderate detail (medium sized parts and all listed features)\""
)]
fn selected_preset_moderate(world: &mut BddWorld) {
    field_shows(world, "Preset", MODERATE);
}

#[then("the selected preset is \"Remove the least detail (small parts and features)\"")]
fn selected_preset_least(world: &mut BddWorld) {
    field_shows(world, "Preset", LEAST);
}

#[then("the selected preset is \"No Preset\"")]
fn selected_preset_none(world: &mut BddWorld) {
    field_shows(world, "Preset", NO_PRESET);
}

#[then("the selected preset is \"Remove the most detail (replace all parts with envelopes)\"")]
fn selected_preset_most(world: &mut BddWorld) {
    field_shows(world, "Preset", MOST);
}

#[then("the selected preset is \"No Simplification\"")]
fn selected_preset_no_simplification(world: &mut BddWorld) {
    field_shows(world, "Preset", NO_SIMPLIFICATION);
}

#[then("the list offers No Preset")]
fn list_offers_no_preset(world: &mut BddWorld) {
    let _ = node_center(world, ROW, NO_PRESET);
}

#[then(
    "the list offers Remove the least detail, Remove moderate detail, Remove the most detail, and No Simplification presets"
)]
fn list_offers_all_presets(world: &mut BddWorld) {
    let presets = [NO_PRESET, LEAST, MODERATE, MOST, NO_SIMPLIFICATION];
    rows_of_open_list(world, &presets);
    // The next steps use the sections below the list.
    let _ = world.tap_key("Escape");
}

#[then("the preset list offers \"Remove the least detail (small parts and features)\"")]
fn preset_list_offers_least(world: &mut BddWorld) {
    let _ = node_center(world, ROW, LEAST);
}

#[when("the user expands Input")]
fn expand_input(world: &mut BddWorld) {
    open_section(world, "Input", "Model State");
}

#[then("Model State, View and Position selectors are shown")]
fn input_selectors_shown(world: &mut BddWorld) {
    for list in ["Model State", "View", "Position"] {
        field_shows(world, list, "[Primary]");
    }
}

#[when("the user expands Replace with Envelopes")]
#[when("the user expands Replace with Envelopes if it is collapsed")]
fn expand_envelopes(world: &mut BddWorld) {
    open_section(world, "Replace with Envelopes", "Top");
}

#[then("the panel shows a Replace control with multiple icon choices")]
fn replace_control_shown(world: &mut BddWorld) {
    expect::text_shown(world, &["Replace"]);
    button_is_on(world, "None", true);
    for scope in ["All", "Top", "Parts"] {
        button_is_on(world, scope, false);
    }
}

#[when("the user expands Exclude Components")]
#[when("the user expands Exclude Components if it is collapsed")]
fn expand_exclude_components(world: &mut BddWorld) {
    open_section(world, "Exclude Components", "Exclude parts by size");
}

#[then("the panel shows an Exclude parts by size checkbox and a Select Parts control")]
fn exclude_controls_shown(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Exclude parts by size"], true);
    expect::label_shown(world, "Select Parts");
}

#[when("the user expands Advanced Properties")]
fn expand_advanced(world: &mut BddWorld) {
    open_section(world, "Advanced Properties", "Fill internal voids");
}

#[then("Break link, Suppress link and Rename are unchecked")]
fn advanced_unchecked(world: &mut BddWorld) {
    checks_are(world, &["Break link", "Suppress link", "Rename"], false);
}

#[then(
    "Fill internal voids, Remove internal parts and Use color override from source component are checked"
)]
fn advanced_checked(world: &mut BddWorld) {
    let on = [
        "Fill internal voids",
        "Remove internal parts",
        "Use color override from source component",
    ];
    checks_are(world, &on, true);
}

#[then("Make independent bodies on failed Boolean is unavailable")]
fn independent_bodies_unavailable(world: &mut BddWorld) {
    bring_into_view(world, "Make independent bodies on failed Boolean");
    expect::widget_enabled(world, &["Make independent bodies on failed Boolean"], false);
}

#[then("Exclude parts by size is unchecked")]
fn exclude_by_size_unchecked(world: &mut BddWorld) {
    size_rule_is(world, false);
}

#[then("Exclude parts by size is checked")]
fn exclude_by_size_checked(world: &mut BddWorld) {
    size_rule_is(world, true);
}

#[then("the Exclude control offers Select Parts")]
#[then("the Exclude control offers \"Select Parts\"")]
fn exclude_offers_select_parts(world: &mut BddWorld) {
    expect::label_shown(world, "Select Parts");
}

#[then("the Exclude control offers \"Select Components\"")]
fn exclude_offers_select_components(world: &mut BddWorld) {
    open_section(world, "Exclude Components", "Exclude parts by size");
    expect::label_shown(world, "Select Components");
}

#[when("the user selects Exclude parts by size")]
fn user_selects_exclude_by_size(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude parts by size");
}

#[when("the user clears Exclude parts by size")]
fn user_clears_exclude_by_size(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Exclude parts by size");
}

#[then("a Max. Diagonal field is displayed")]
fn max_diagonal_displayed(world: &mut BddWorld) {
    field_shows(world, "Max. Diagonal", "mm");
}

#[then("the Max. Diagonal field is not displayed")]
fn max_diagonal_not_displayed(world: &mut BddWorld) {
    expect::text_absent(world, &["Max. Diagonal"]);
}

#[then("Max. Diagonal shows \"200 mm\"")]
fn max_diagonal_200(world: &mut BddWorld) {
    field_shows(world, "Max. Diagonal", "200 mm");
}

#[then("Max. Diagonal shows \"400 mm\"")]
fn max_diagonal_400(world: &mut BddWorld) {
    field_shows(world, "Max. Diagonal", "400 mm");
}

#[when("the user opens the preset list")]
fn user_opens_preset_list(world: &mut BddWorld) {
    open_list(world, "Preset");
}

#[when("the user selects \"No Preset\"")]
fn user_selects_no_preset(world: &mut BddWorld) {
    choose_in_list(world, "Preset", NO_PRESET);
}

#[when("the user selects \"Remove the least detail (small parts and features)\"")]
fn user_selects_least_detail_preset(world: &mut BddWorld) {
    choose_in_list(world, "Preset", LEAST);
}

#[when("the user selects \"Remove the most detail (replace all parts with envelopes)\"")]
fn user_selects_most_detail_preset(world: &mut BddWorld) {
    choose_in_list(world, "Preset", MOST);
}

#[when("the user selects \"No Simplification\"")]
fn user_selects_no_simplification_preset(world: &mut BddWorld) {
    choose_in_list(world, "Preset", NO_SIMPLIFICATION);
}

fn select_all(world: &mut BddWorld) {
    let control = crate::input_actions::named_key_keysym("Control").expect("the Control key");
    let all = world.key_combo(&[control], u32::from(b'a'));
    all.expect("select the old text");
}

#[when("the user sets Max. Diagonal to \"10 mm\"")]
fn set_max_diagonal_10(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Max. Diagonal");
    select_all(world);
    world.type_text("10 mm").expect("type the size");
    world.tap_key("Return").expect("commit the size");
}

#[then("Max. Diagonal displays \"10 mm\"")]
fn max_diagonal_displays_10(world: &mut BddWorld) {
    field_shows(world, "Max. Diagonal", "10 mm");
}

#[then("the Exclude control shows \"2 / 2 Parts\"")]
#[then("the Exclude Parts control shows \"2 / 2 Parts\"")]
fn exclude_shows_2_of_2(world: &mut BddWorld) {
    expect::label_shown(world, "2 / 2 Parts");
}

#[then("the Exclude control shows \"1 / 2 Parts\"")]
fn exclude_shows_1_of_2(world: &mut BddWorld) {
    expect::label_shown(world, "1 / 2 Parts");
}

#[when("the user activates the leftmost selection button below Select Parts")]
fn activate_leftmost_selection_button(world: &mut BddWorld) {
    click_button(world, "Exclude Parts");
    button_is_on(world, "Exclude Parts", true);
}
