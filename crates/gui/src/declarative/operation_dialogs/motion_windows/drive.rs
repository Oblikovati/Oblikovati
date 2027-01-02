// SPDX-License-Identifier: GPL-2.0-only
//! The Drive window: the range, the transport buttons, the increment, and the repetitions. It
//! stays open while the user looks at the motion, thus it can be docked.

use super::{
    GuiDriveInputs, GuiDrivePlay, GuiDriveWindow, GuiMotionAction, GuiMotionWindow, POSITION,
    button, footer, input,
};
use crate::GuiCommandState;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::{ContentSize, DockableWindow, retitled};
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

const DRIVE: &str = "Drive";
const COMPACT: [f32; 2] = [460., 320.];
const EXPANDED: [f32; 2] = [460., 560.];

/// Presentation-owned lifecycle of the window; the host owns the inputs.
#[derive(Default)]
pub(crate) struct DriveWindowUi {
    dock: DockableState,
    size: ContentSize,
}

impl DockableWindow for DriveWindowUi {}

impl DriveWindowUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(&retitled(DRIVE, DRIVE), &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        let is_open = matches!(state.motion_window, Some(GuiMotionWindow::Drive(_)));
        self.dock.set_open(is_open);
    }

    pub(super) fn draw(&self, ui: &Ui, window: &GuiDriveWindow, asked: &mut Vec<GuiMotionAction>) {
        let title = if window.is_joint {
            "Drive Joint"
        } else {
            DRIVE
        };
        let mut inputs = window.inputs.clone();
        let size = if inputs.expanded { EXPANDED } else { COMPACT };
        let caption = retitled(title, DRIVE);
        Self::fit_dockable(ui, &caption, POSITION, size);
        let mut open = true;
        Self::dockable_window(ui, &caption, &mut open)
            .sized_for(&self.size, size)
            .build(|| {
                crate::accessibility::record_dialog(ui, title);
                content(ui, window, &mut inputs, asked);
            });
        finish_drive_window(window, inputs, open, asked);
    }
}

fn finish_drive_window(
    window: &GuiDriveWindow,
    inputs: GuiDriveInputs,
    open: bool,
    asked: &mut Vec<GuiMotionAction>,
) {
    if inputs != window.inputs {
        asked.insert(0, GuiMotionAction::Drive(Box::new(inputs)));
    }
    if !open {
        asked.push(GuiMotionAction::Close);
    }
}

fn content(
    ui: &Ui,
    window: &GuiDriveWindow,
    inputs: &mut GuiDriveInputs,
    asked: &mut Vec<GuiMotionAction>,
) {
    drive_range_inputs(ui, window, inputs);
    ui.plain_text(format!("Position: {}", window.position));
    transport(ui, window, asked);
    if inputs.expanded {
        more(ui, inputs);
    }
    footer(ui, "OK", (window.can_accept, &window.refusal), asked);
    ui.same_line();
    if button(ui, expander(window.is_joint, inputs.expanded), true) {
        inputs.expanded = !inputs.expanded;
    }
}

fn drive_range_inputs(ui: &Ui, window: &GuiDriveWindow, inputs: &mut GuiDriveInputs) {
    ui.plain_text(&window.name);
    parameters(ui, window, inputs);
    let _ = input(ui, "Start", &mut inputs.start);
    let _ = input(ui, "End", &mut inputs.end);
    let _ = input(ui, "Pause Delay", &mut inputs.pause);
    // This version does not record a drive, thus the user cannot change this preference.
    ui.disabled(true, || {
        ui.check_row("Minimize dialog during recording", &mut true);
    });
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
    let list = ui.drop_list("##drive-parameter", present);
    list.name("Parameter")
        .choose(&mut inputs.parameter, &window.parameters);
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
    // The solver changes no size of a part during a drive.
    ui.disabled(true, || {
        ui.check_row("Drive Adaptivity", &mut false);
    });
    ui.check_row("Collision Detection", &mut inputs.finds_collisions);
    draw_increment_options(ui, inputs);
    draw_repetition_options(ui, inputs);
}

fn draw_increment_options(ui: &Ui, inputs: &mut GuiDriveInputs) {
    ui.plain_text("Increment");
    if choice(ui, "Amount of value", !inputs.counts_steps) && inputs.counts_steps {
        (inputs.counts_steps, inputs.increment) = (false, "1.000".into());
    }
    if choice(ui, "Total number of steps", inputs.counts_steps) && !inputs.counts_steps {
        (inputs.counts_steps, inputs.increment) = (true, "10".into());
    }
    let _ = input(ui, "Increment Value", &mut inputs.increment);
}

fn draw_repetition_options(ui: &Ui, inputs: &mut GuiDriveInputs) {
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
