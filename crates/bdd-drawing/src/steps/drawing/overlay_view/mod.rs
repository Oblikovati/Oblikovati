// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/overlay-view/overlay-view.feature` (#4434).

mod create_steps;
mod edit_steps;

use crate::{
    steps::{
        drawing::{
            helpers::click_dialog_button_live,
            view_sketch_ui::click_in_view,
            view_ui::{assert_nested, browser_row, start_view_command, view_of_kind},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use oblikovati_bdd_core::steps::part::panel_scroll::reveal;

const PANEL: &str = "Overlay View";
/// The drawing gives the next identifier after the base view "VIEW:1".
const ENTRY: &str = "VIEW:2";
const TANGENT: &str = "Tangent Edges";
const FORESHORTENED: &str = "Foreshortened";
const LABEL: &str = "Label";

fn start_overlay(world: &mut BddWorld) {
    start_view_command(world, "Overlay");
    expect::status(world, &["Select a view"]);
    expect::panel_open(world, &[PANEL], false);
}

fn select_base(world: &mut BddWorld) {
    let base = view_of_kind(world, "base").name;
    click_in_view(world, &base, [0.5, 0.5]);
    expect::panel_open(world, &[PANEL], true);
}

fn accept(world: &mut BddWorld) {
    click_dialog_button_live(world, "OK");
    expect::panel_open(world, &[PANEL], false);
}

fn assert_placed(world: &mut BddWorld) {
    let base = view_of_kind(world, "base").name;
    assert_nested(world, ENTRY, &base);
}

/// Open the panel of the overlay with a double-click on its row.
fn open_editor(world: &mut BddWorld) {
    let row = browser_row(world, ENTRY).center().expect("a row");
    world.double_click_at(row).expect("double-click the row");
    expect::panel_open(world, &[PANEL], true);
}

/// Click a check box when it does not have the state.
fn set_checked(world: &mut BddWorld, label: &str, checked: bool) {
    reveal(world, label);
    let node = crate::steps::drawing::helpers::wait_for_widget(world, label);
    if node.checked != checked {
        click_control(world, label);
    }
    expect_checked(world, label, checked);
}

/// The panel is longer than its window, thus the user scrolls to the last boxes (#4405).
fn expect_checked(world: &mut BddWorld, label: &str, checked: bool) {
    reveal(world, label);
    expect::widget_checked(world, &[label], checked);
}

fn expect_foreshortened_enabled(world: &mut BddWorld, enabled: bool) {
    reveal(world, FORESHORTENED);
    expect::widget_enabled(world, &[FORESHORTENED], enabled);
}
