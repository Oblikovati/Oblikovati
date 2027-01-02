// SPDX-License-Identifier: GPL-2.0-only
//! A command of two ribbon tabs is one command with one panel (#4405).

use crate::{
    a11y::A11yNode,
    steps::{
        advanced_surfacing::{
            audit::collections::add_flat_patch,
            shared::{click_ui_widget, ensure_part_doc},
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const SETTLE: Duration = Duration::from_secs(3);
/// The panel and the button of each command in the tab 3D Model, then in the tab Surface.
const COMMANDS: [[[&str; 2]; 2]; 4] = [
    [["Surface", "Trim"], ["Modify", "Trim"]],
    [["Surface", "Extend"], ["Modify", "Extend"]],
    [["Surface", "Stitch"], ["Solidify", "Stitch"]],
    [["Create", "Loft"], ["Create", "Skin / Loft"]],
];

#[given("an open part document with two surface bodies")]
fn given_two_surfaces(world: &mut BddWorld) {
    ensure_part_doc(world);
    add_flat_patch(world, "BodySrf1", [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, "BodySrf2", [10.0, 20.0], [0.0, 10.0]);
}

fn nodes_of(world: &BddWorld) -> Vec<A11yNode> {
    world.query_widgets().expect("query AccessKit widgets")
}

fn has_button(world: &BddWorld, name: &str) -> bool {
    let is_it = |node: &A11yNode| node.name == name && node.role == "button";
    nodes_of(world).iter().any(is_it)
}

/// A narrow window shows a panel as one button, which opens the list of its commands.
fn press_in_ribbon(world: &mut BddWorld, tab: &str, [panel, command]: [&str; 2]) {
    let press = |world: &mut BddWorld, name: &str, role: &str| {
        let pressed = world.click_widget_with_role(name, role);
        pressed.unwrap_or_else(|e| panic!("press {name:?} in the tab {tab:?}: {e}"));
    };
    press(world, tab, "tab");
    let ready = wait_for(SETTLE, || {
        let is_shown = has_button(world, command) || has_button(world, panel);
        is_shown.then_some(())
    });
    assert!(
        ready.is_some(),
        "{tab:?}: no panel {panel:?} with {command:?}"
    );
    if !has_button(world, command) {
        press(world, panel, "button");
    }
    press(world, command, "button");
}

/// Title of the open panel, and the name and role of each control in it.
fn open_panel(world: &BddWorld) -> Vec<[String; 2]> {
    expect::dialog_open(world, true);
    let nodes = nodes_of(world);
    let panel = nodes.iter().find(|node| node.role == "dialog");
    let panel = panel.expect("the open panel");
    let [x, y, width, height] = panel.bounds.expect("the bounds of the panel");
    let is_inside = |node: &&A11yNode| {
        let at = node.center();
        at.is_some_and(|[a, b]| a >= x && a <= x + width && b >= y && b <= y + height)
    };
    let row = |node: &A11yNode| [node.role.clone(), node.name.clone()];
    nodes.iter().filter(is_inside).map(row).collect()
}

/// Each command starts from each tab, and the next step compares the panels that it kept.
#[when(
    "I launch Trim, Extend, Stitch or Skin / Loft from either the 3D Model tab or the Surface tab"
)]
fn when_start_from_each_tab(world: &mut BddWorld) {
    for places in COMMANDS {
        let panels = [("3D Model", places[0]), ("Surface", places[1])].map(|(tab, place)| {
            press_in_ribbon(world, tab, place);
            let panel = open_panel(world);
            assert_waits_for_picks(world);
            click_ui_widget(world, "Cancel");
            expect::dialog_open(world, false);
            panel
        });
        assert_eq!(panels[0], panels[1], "panels of {places:?}");
    }
    press_in_ribbon(world, "Surface", COMMANDS[0][1]);
}

/// Without a selection the panel has no values of a demonstration, and it does not accept.
fn assert_waits_for_picks(world: &BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
    expect::text_absent(world, &["Demo Defaults"]);
}

#[then("the exact same command ID and dockable Properties panel open")]
fn then_same_panel_opens(world: &mut BddWorld) {
    let from_surface = open_panel(world);
    click_ui_widget(world, "Cancel");
    expect::dialog_open(world, false);
    press_in_ribbon(world, "3D Model", COMMANDS[0][0]);
    assert_eq!(open_panel(world), from_surface, "panels of Trim");
}

#[then("OK is disabled until required selector slots are populated, with no Demo Defaults mode")]
fn then_ok_waits_for_slots(world: &mut BddWorld) {
    assert_waits_for_picks(world);
    super::super::tool_picks::pick_at(world, "Target Surface", [5.0, 5.0, 0.0]);
    expect::widget_enabled(world, &["OK"], false);
    super::super::tool_picks::pick_at(world, "Cutting Plane, Edge, or Curve", [15.0, 0.0, 0.0]);
    expect::widget_enabled(world, &["OK"], true);
}
