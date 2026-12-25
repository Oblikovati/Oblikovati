// SPDX-License-Identifier: GPL-2.0-only
//! The row of presets of a feature panel, used with the mouse and the keyboard (#4401).

use super::{panel, solid_pick};
use crate::{
    steps::{expect, shell::live_controls::nodes},
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const LIST: &str = "Preset";
const NO_PRESET: &str = "No Preset";
const SETTINGS: &str = "Preset Settings";
/// Each part of the row; they show or hide together.
const ROW: [&str; 3] = [LIST, "Add Preset", SETTINGS];
const ORDERS: [&str; 4] = [
    "Recently Used",
    "Date Created",
    "Alphanumeric",
    "Last Modified",
];
const STARTS: [&str; 3] = ["Last Used", "Use Current Preset", NO_PRESET];

/// The field with the main value of the feature.
pub(super) fn main_field(command: &str) -> &'static str {
    match command {
        "Extrude" => "Distance A",
        "Revolve" => "Angle A",
        other => panic!("command {other:?}: expected Extrude or Revolve"),
    }
}

/// Open the panel for a new feature with the profile, and with the axis when it needs one.
pub(super) fn open_draft(world: &mut BddWorld, command: &str) {
    panel::open(world, &format!("Create.{command}"), command);
    let field = ["Profile", "Profiles"][usize::from(command == "Extrude")];
    panel::make_empty(world, field);
    panel::pick_row(world, field, "Sketch1");
    if command == "Revolve" {
        panel::press(world, "Axis", "button");
        solid_pick::click_space(world, [0.3, 0.0, 0.0]);
        expect::field_value(world, "Axis", "1/1");
    }
}

/// The command of the open panel for a new feature.
pub(super) fn open_command(world: &BddWorld) -> &'static str {
    let has = |title: &str| {
        nodes(world)
            .iter()
            .any(|it| it.role == "dialog" && it.name == title)
    };
    let open = ["Extrude", "Revolve"].into_iter().find(|title| has(title));
    open.expect("the panel of Extrude or Revolve")
}

/// Click "+" and keep the name that the application gave to the preset.
pub(super) fn save_new(world: &mut BddWorld) -> String {
    let before = shown(world);
    panel::press(world, "Add Preset", "button");
    let is_new = || Some(shown(world)).filter(|name| *name != before);
    let name = wait_for(Duration::from_secs(5), is_new);
    let name = name.unwrap_or_else(|| panic!("preset: expected a new name after {before:?}"));
    world.part.presets.push(name.clone());
    name
}

fn shown(world: &BddWorld) -> String {
    let list = nodes(world).into_iter().find(|it| it.name == LIST);
    let list = list.expect("the list of presets");
    list.value.expect("the name of the preset")
}

pub(super) fn select(world: &mut BddWorld, name: &str) {
    panel::choose(world, LIST, name);
}

pub(super) fn holds(world: &mut BddWorld, name: &str) {
    panel::field_holds(world, LIST, name);
}

pub(super) fn select_none(world: &mut BddWorld) {
    select(world, NO_PRESET);
}

pub(super) fn holds_none(world: &mut BddWorld) {
    holds(world, NO_PRESET);
}

/// The open list has no row with this name. The name of another preset can start with it.
pub(super) fn not_listed(world: &mut BddWorld, name: &str) {
    let before = shown(world);
    panel::press(world, LIST, "list item");
    expect::text_shown(world, &[NO_PRESET]);
    let rows = nodes(world);
    let mut rows = rows.iter().filter(|it| it.role == "list item");
    assert!(!rows.any(|it| it.name == name), "{name:?} is in the list");
    panel::press(world, &before, "list item");
}

pub(super) fn open_settings(world: &mut BddWorld) {
    panel::press(world, SETTINGS, "button");
    expect::text_shown(world, &["Sort Order"]);
}

/// Open the menu and click one of its rows.
pub(super) fn settings_row(world: &mut BddWorld, row: &str) {
    open_settings(world);
    panel::press(world, row, "list item");
}

/// Give the selected preset a new name.
pub(super) fn rename(world: &mut BddWorld, name: &str) {
    settings_row(world, "Rename Current Preset");
    panel::enter(world, "Preset Name", name);
    world.tap_key("Return").expect("press Enter");
    holds(world, name);
}

/// Click the title of the panel: the menu closes, and the panel stays open.
pub(super) fn dismiss_settings(world: &mut BddWorld) {
    panel::click_title(world);
    expect::text_absent(world, &["Sort Order"]);
}

pub(super) fn offers_orders(world: &BddWorld) {
    expect::text_shown(world, &ORDERS);
}

pub(super) fn offers_starts(world: &BddWorld) {
    expect::text_shown(world, &STARTS);
}

/// The menu without a selected preset can change none.
pub(super) fn current_is_unavailable(world: &BddWorld) {
    let rows = ["Save Current", "Rename Current", "Delete Current"];
    let rows = rows.map(|row| format!("{row} Preset"));
    expect::widget_enabled(world, &rows.each_ref().map(String::as_str), false);
}

pub(super) fn row_shown(world: &BddWorld, is_shown: bool) {
    if is_shown {
        expect::field_value(world, LIST, NO_PRESET);
        return expect::text_shown(world, &ROW);
    }
    let has_row = || {
        nodes(world)
            .iter()
            .any(|it| ROW.contains(&it.name.as_str()))
    };
    let gone = wait_for(Duration::from_secs(5), || (!has_row()).then_some(()));
    assert!(gone.is_some(), "the row of presets: expected it hidden");
}

/// The row is above this text of the panel.
pub(super) fn is_above(world: &BddWorld, text: &str) {
    let nodes = nodes(world);
    let top = |name: &str| nodes.iter().find(|it| it.name == name)?.center();
    let places = (top(LIST), top(text));
    let is_above = matches!(places, (Some([_, row]), Some([_, below])) if row < below);
    assert!(is_above, "row of presets above {text:?}: got {places:?}");
}

/// Show or hide the row with the menu of the panel.
pub(super) fn set_row_shown(world: &mut BddWorld, is_shown: bool) {
    let has_row = nodes(world).iter().any(|it| it.name == LIST);
    if has_row != is_shown {
        panel::press(world, "Advanced Settings", "button");
        expect::widget_checked(world, &["Hide Presets"], !has_row);
        panel::press(world, "Hide Presets", "list item");
    }
    row_shown(world, is_shown);
}
