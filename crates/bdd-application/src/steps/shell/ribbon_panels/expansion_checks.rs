// SPDX-License-Identifier: GPL-2.0-only
//! Which commands are in a panel, and which are in the area below it.

use super::{checks::check, claims::Claim, expansion_actions::in_area, view::RibbonView};
use crate::{
    steps::{
        expect,
        shell::live_controls::{await_control, click, control, eventually},
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, then};

/// The commands that the steps name; a longer name stands before its first words.
const COMMANDS: [&str; 14] = [
    "Constraint Inference Scope",
    "Edit Coordinate System",
    "Define Envelopes",
    "Remove Details",
    "Precise Input",
    "Create Block",
    "Copy Object",
    "Move Bodies",
    "Fill Voids",
    "Bend Part",
    "2D Sketches",
    "Shell",
    "Plane",
    "Copy",
];

fn commands_in(text: &str) -> Vec<&'static str> {
    let mut rest = text.to_owned();
    let mut found = Vec::new();
    for name in COMMANDS {
        if rest.contains(name) {
            rest = rest.replace(name, "");
            found.push(name);
        }
    }
    assert!(
        !found.is_empty(),
        "step {text:?}: expected one of {COMMANDS:?}"
    );
    found
}

#[then("\"Shell\" appears in the expanded area")]
#[then("a \"Plane\" control appears in the expanded area")]
#[then("Shell is available in the expanded panel")]
#[then("Copy appears there as an unavailable command")]
#[then("Create Block and Precise Input are visible but unavailable")]
#[then("Edit Coordinate System and Constraint Inference Scope are available")]
#[then("Edit Coordinate System and Constraint Inference Scope are unavailable")]
#[then("Edit Coordinate System and Constraint Inference Scope are visible")]
#[then("Move Bodies, Bend Part and Copy Object are visible")]
#[then("Move Bodies, Bend Part and Copy Object are visible in the additional area")]
#[then("Precise Input is visible but unavailable in this captured state")]
#[then("it displays \"Remove Details\", \"Fill Voids\", and \"Define Envelopes\"")]
#[then("the Create Block command is visible")]
#[then("the additional area shows Move Bodies, Bend Part and Copy Object")]
#[then("the area shows Move Bodies, Bend Part, and Copy Object")]
fn area_has(world: &mut BddWorld, step: &Step) {
    let text = &step.value;
    let ready = !text.contains("unavailable");
    let says_state = text.contains("available");
    for name in commands_in(text) {
        let node = in_area(world, name);
        assert!(
            !says_state || node.enabled == ready,
            "expected enabled = {ready}, got {node:?}"
        );
    }
}

#[then("the same three additional commands are visible")]
fn area_has_three(world: &mut BddWorld) {
    for name in ["Move Bodies", "Bend Part", "Copy Object"] {
        let _ = in_area(world, name);
    }
}

/// Plane is on a panel that is a button in a window of this width, thus the user opens it.
fn show_main_panel(world: &mut BddWorld, command: &str) {
    const PANEL: &str = "Work Features panel";
    let is_small = control(world, "button", PANEL).is_ok();
    if command != "Plane" || !is_small {
        return;
    }
    if super::drive::view(world).in_open_panel().is_empty() {
        click(world, "button", PANEL);
    }
    check(world, &[Claim::Temporary(true)]);
}

#[then("\"Plane\" is no longer visible in the main panel")]
#[then("\"Shell\" is no longer visible in the main area")]
#[then("Copy is no longer visible in the Clipboard main panel")]
#[then("Shell is absent from the Modify main panel")]
fn main_has_not(world: &mut BddWorld, step: &Step) {
    let name = commands_in(&step.value)[0];
    show_main_panel(world, name);
    eventually("command of the main panel", || {
        let view = RibbonView::read(world)?;
        let shown = [view.ribbon_buttons(), view.in_open_panel()].concat();
        let on_ribbon = shown.into_iter().find(|it| it.name == name);
        on_ribbon.map_or(Ok(()), |it| {
            Err(format!("expected {name:?} gone, got {it:?}"))
        })
    });
}

#[then("\"Plane\" returns to the main panel")]
#[then("\"Shell\" appears again in the main area of the \"Modify\" panel")]
#[then("Shell appears in the main Modify panel")]
fn main_has(world: &mut BddWorld, step: &Step) {
    let name = commands_in(&step.value)[0];
    show_main_panel(world, name);
    eventually("command of the main panel", || {
        let view = RibbonView::read(world)?;
        let shown = [view.ribbon_buttons(), view.in_open_panel()].concat();
        let there = shown.iter().any(|it| it.name == name);
        there
            .then_some(())
            .ok_or_else(|| format!("expected {name:?} on the ribbon"))
    });
}

#[then("a context menu offers \"Move to Main Panel\"")]
#[then("its context menu offers Move to Expanded Panel")]
#[then("the context menu offers \"Customize User Commands\"")]
#[then("the context menu offers \"Move to Main Panel\" and \"Add to Quick Access Toolbar\"")]
#[then("the menu offers \"Add to Quick Access Toolbar\"")]
fn menu_offers(world: &mut BddWorld, step: &Step) {
    let rows = [
        "Move to Main Panel",
        "Move to Expanded Panel",
        "Customize User Commands",
        "Add to Quick Access Toolbar",
    ];
    for row in rows.into_iter().filter(|it| step.value.contains(it)) {
        let _ = await_control(world, "list item", row);
    }
}

#[then("both command areas close")]
#[then("the additional commands are closed")]
#[then("the expansion closes")]
fn areas_are_closed(world: &mut BddWorld) {
    check(world, &[Claim::Area(None, false)]);
}

#[then("the Clipboard panel has an expansion arrow")]
fn clipboard_has_arrow(world: &mut BddWorld) {
    let _ = await_control(world, "button", "More Clipboard commands");
}

#[then("the Move Bodies dialog opens")]
#[then("the Move Bodies dialog and its preview are visible")]
fn move_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Move Bodies"], true);
}

#[then("the Create Block dialog opens over the sketch")]
fn block_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Create Block"], true);
}

#[then("no sketch edit is active")]
fn sketch_is_closed(world: &mut BddWorld) {
    check(world, &[Claim::Sketch(false)]);
}

#[then("the additional commands and Shell properties are both visible")]
#[then("the additional area opens while Shell properties and preview remain visible")]
fn area_and_shell(world: &mut BddWorld) {
    check(world, &[Claim::Area(None, true)]);
    expect::panel_open(world, &["Shell"], true);
}

#[then("Shell remains active with one face selected and an updated preview")]
fn shell_has_face(world: &mut BddWorld) {
    expect::panel_open(world, &["Shell"], true);
    expect::field_value(world, "Remove Faces", "1 (min 1)");
}

#[then("the properties, preview and additional-command area close")]
fn all_closes(world: &mut BddWorld) {
    check(world, &[Claim::Area(None, false)]);
    expect::panel_open(world, &["Shell"], false);
}
