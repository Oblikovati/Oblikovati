// SPDX-License-Identifier: GPL-2.0-only
//! Folders of layers and the colors of the layers through a save and a reopen (#4405).

use super::collections::{assert_collection_no_color, create_collection, rgb};
use crate::{
    steps::{
        advanced_surfacing::{
            domain_checks::save_close_and_reopen_active_part,
            edit_panel::set_open_choice,
            layer_rows::{assert_row, folder_of, select_layers},
            shared::click_ui_widget,
            tool_windows::{choose_in_tool, fill_field, open_tool},
            tree_rows::{assert_children, assert_in_one_folder},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const FOLDER: &str = "SavedFolder";
/// The layers of the steps, which name them A, B and C.
const LAYERS: [&str; 3] = ["LayerA", "LayerB", "LayerC"];
const COLOR_TOOL: &str = "Layer Set Colors";
const ONE_COLOR: &str = "One Color";
const BLUE: &str = "0 0 255";

fn create_layers(world: &mut BddWorld) {
    for name in LAYERS {
        create_collection(world, name, None, None);
    }
}

#[given("a folder that contains layers A and B, and layer C outside it")]
fn given_folder_of_two(world: &mut BddWorld) {
    create_layers(world);
    folder_of(world, FOLDER, &LAYERS[..2]);
}

#[then("the folder contains A and B, and C is outside it")]
fn then_folder_of_two(world: &mut BddWorld) {
    assert_children(world, FOLDER, &LAYERS[..2]);
    assert_in_one_folder(world, &LAYERS[..2], &LAYERS[2..]);
}

/// The layers of the part have the order A, B, C, thus only the folder can give another one.
#[given("a folder that contains layers A, B and C in the order B, A, C")]
fn given_folder_with_order(world: &mut BddWorld) {
    create_layers(world);
    folder_of(world, FOLDER, &[LAYERS[1], LAYERS[0], LAYERS[2]]);
}

#[then("the folder lists its layers in the order B, A, C")]
fn then_folder_with_order(world: &mut BddWorld) {
    assert_children(world, FOLDER, &[LAYERS[1], LAYERS[0], LAYERS[2]]);
}

#[given("a folder with no layers in it")]
fn given_empty_folder(world: &mut BddWorld) {
    folder_of(world, FOLDER, &[]);
}

#[then("the folder exists and is empty")]
fn then_empty_folder(world: &mut BddWorld) {
    assert_row(world, FOLDER);
    assert_children(world, FOLDER, &[]);
}

#[given("a folder with a blue colour that contains layer A without a colour")]
fn given_blue_folder(world: &mut BddWorld) {
    create_collection(world, LAYERS[0], None, None);
    folder_of(world, FOLDER, &LAYERS[..1]);
    open_tool(world, COLOR_TOOL);
    set_open_choice(world, "Mode", ONE_COLOR);
    fill_field(world, "Color", BLUE);
    click_ui_widget(world, "OK");
}

/// The tool shows the color of the selected row.
#[then("the folder has the blue colour and layer A has no colour of its own")]
fn then_blue_folder(world: &mut BddWorld) {
    select_layers(world, &[FOLDER]);
    open_tool(world, COLOR_TOOL);
    expect::field_value(world, "Color", BLUE);
    click_ui_widget(world, "Cancel");
    assert_children(world, FOLDER, &LAYERS[..1]);
    assert_collection_no_color(world, LAYERS[0]);
}

#[given("layer A has a red colour")]
fn given_red_layer(world: &mut BddWorld) {
    create_collection(world, LAYERS[0], Some(rgb(220, 30, 30)), None);
}

#[when("I clear the layer colours, save the document and reopen it")]
fn when_clear_colors_and_reopen(world: &mut BddWorld) {
    select_layers(world, &LAYERS[..1]);
    choose_in_tool(world, COLOR_TOOL, "Mode", "No Color");
    save_close_and_reopen_active_part(world);
}

#[then("layer A has no colour")]
fn then_layer_without_color(world: &mut BddWorld) {
    assert_collection_no_color(world, LAYERS[0]);
}
