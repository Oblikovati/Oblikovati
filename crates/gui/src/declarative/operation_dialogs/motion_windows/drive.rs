// SPDX-License-Identifier: GPL-2.0-only
//! The Drive window: the range, the transport buttons, the increment, and the repetitions.

use super::{GuiDriveInputs, GuiDrivePlay, GuiDriveWindow, GuiMotionAction, button, floating};
use super::{footer, input};
use crate::GuiAccessibleRole;
use crate::accessibility::record_last_value;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

type Buttons = [(&'static str, GuiDrivePlay); 6];

const JOINT_BUTTONS: Buttons = [
    ("To Start", GuiDrivePlay::ToStart),
    ("Play Reverse", GuiDrivePlay::Reverse),
    ("Step Back", GuiDrivePlay::StepBack),
    ("Step Forward", GuiDrivePlay::StepForward),
    ("Play Forward", GuiDrivePlay::Forward),
    ("To End", GuiDrivePlay::ToEnd),
];
const CONSTRAINT_BUTTONS: Buttons = [
    ("|<", GuiDrivePlay::ToStart),
    ("<", GuiDrivePlay::Reverse),
    ("Step Back", GuiDrivePlay::StepBack),
    ("Step Forward", GuiDrivePlay::StepForward),
    (">", GuiDrivePlay::Forward),
    (">|", GuiDrivePlay::ToEnd),
];

pub(super) fn draw(ui: &Ui, window: &GuiDriveWindow, asked: &mut Vec<GuiMotionAction>) {
    let title = if window.is_joint {
        "Drive Joint"
    } else {
        "Drive"
    };
    let mut inputs = window.inputs.clone();
    floating(ui, title, 460., asked, |asked| {
        ui.plain_text(&window.name);
        parameters(ui, window, &mut inputs);
        let _ = input(ui, "Start", &mut inputs.start);
        let _ = input(ui, "End", &mut inputs.end);
        let _ = input(ui, "Pause Delay", &mut inputs.pause);
        ui.plain_text(format!("Position: {}", window.position));
        transport(ui, window, asked);
        if inputs.expanded {
            more(ui, &mut inputs);
        }
        footer(ui, "OK", (window.can_accept, &window.refusal), asked);
        ui.same_line();
        if button(ui, expander(window.is_joint, inputs.expanded), true) {
            inputs.expanded = !inputs.expanded;
        }
    });
    if inputs != window.inputs {
        asked.insert(0, GuiMotionAction::Drive(Box::new(inputs)));
    }
}

const fn expander(is_joint: bool, expanded: bool) -> &'static str {
    match (is_joint, expanded) {
        (true, false) => "More >>",
        (true, true) => "<< Less",
        (false, false) => ">>",
        (false, true) => "<<",
    }
}

/// A constraint has one parameter, thus its name is a text and not a list.
fn parameters(ui: &Ui, window: &GuiDriveWindow, inputs: &mut GuiDriveInputs) {
    let present = window.parameters.get(inputs.parameter);
    let present = present.map_or("", String::as_str);
    if window.parameters.len() < 2 {
        return ui.plain_text(format!("Parameter: {present}"));
    }
    let list = ui.begin_combo("##drive-parameter", present);
    record_last_value(ui, GuiAccessibleRole::ListItem, "Parameter", present, true);
    let Some(_list) = list else {
        return;
    };
    for (index, name) in window.parameters.iter().enumerate() {
        let row = ui.choice_row_config(name);
        if row.selected(index == inputs.parameter).build() {
            inputs.parameter = index;
        }
    }
}

fn transport(ui: &Ui, window: &GuiDriveWindow, asked: &mut Vec<GuiMotionAction>) {
    let buttons = match window.is_joint {
        true => JOINT_BUTTONS,
        false => CONSTRAINT_BUTTONS,
    };
    for (index, (label, play)) in buttons.into_iter().enumerate() {
        if index % 3 != 0 {
            ui.same_line();
        }
        if button(ui, label, !window.is_playing) {
            asked.push(GuiMotionAction::Play(play));
        }
    }
    ui.same_line();
    if button(ui, "Stop", window.is_playing) {
        asked.push(GuiMotionAction::Play(GuiDrivePlay::Stop));
    }
}

fn more(ui: &Ui, inputs: &mut GuiDriveInputs) {
    ui.separator();
    // The solver changes no size of a part and compares no volumes during a drive.
    for label in ["Drive Adaptivity", "Collision Detection"] {
        let _disabled = ui.begin_disabled(true);
        ui.check_row(label, &mut false);
    }
    ui.plain_text("Increment");
    if choice(ui, "Amount of value", !inputs.counts_steps) && inputs.counts_steps {
        (inputs.counts_steps, inputs.increment) = (false, "1.000".into());
    }
    if choice(ui, "Total number of steps", inputs.counts_steps) && !inputs.counts_steps {
        (inputs.counts_steps, inputs.increment) = (true, "10".into());
    }
    let _ = input(ui, "Increment Value", &mut inputs.increment);
    ui.plain_text("Repetitions");
    if choice(ui, "Start/End", !inputs.returns) {
        inputs.returns = false;
    }
    if choice(ui, "Start/End/Start", inputs.returns) {
        inputs.returns = true;
    }
    let _ = input(ui, "Repetition Count", &mut inputs.repetitions);
}

fn choice(ui: &Ui, label: &str, selected: bool) -> bool {
    ui.choice_row_config(label).selected(selected).build()
}
