// SPDX-License-Identifier: GPL-2.0-only
//! The commands that machine the components of an assembly (#4428).

use crate::GuiShellAction;
use crate::ribbon_panel_contents::{PanelEnv, cell_command_button};

const COMMANDS: [(&str, &str); 5] = [
    ("Extrude", "Assembly.Extrude"),
    ("Revolve", "Assembly.Revolve"),
    ("Hole", "Assembly.Hole"),
    ("Fillet", "Assembly.Fillet"),
    ("Chamfer", "Assembly.Chamfer"),
];

pub(crate) fn draw((ui, origin, state, owners, actions): PanelEnv<'_, '_>) {
    // A feature starts from a sketch, thus the sketch command is in the same panel.
    let sketch = ("Start 2D Sketch", GuiShellAction::ChooseSketchPlane);
    let features = COMMANDS.map(|(label, command)| (label, GuiShellAction::Command(command)));
    let cells = std::iter::once(sketch).chain(features);
    for (index, (label, action)) in cells.enumerate() {
        cell_command_button(
            ui,
            origin,
            owners.icons,
            (index, label),
            action,
            state,
            actions,
        );
    }
}
