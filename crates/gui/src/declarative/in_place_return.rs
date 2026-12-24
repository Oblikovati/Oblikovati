// SPDX-License-Identifier: GPL-2.0-only
//! The ways back from a component that is edited in its assembly (#4438).

use crate::{
    GuiCommandState, GuiShellAction, accessible_controls::AccessibleControls, icons::GuiRibbonIcons,
};
use imgui::{StyleVar, Ui};

const RETURN_TO_PARENT: &str = "Assembly.ReturnToParent";
const RETURN_TO_TOP: &str = "Assembly.ReturnToTop";
/// The Return button: it ends an open sketch first, and then goes one level up.
const RETURN: &str = "Assembly.Return";
const TARGET_MENU: &str = "##in-place-return-targets";
const ARROW_WIDTH: f32 = 18.0;
const GAP: f32 = 2.0;

/// The assemblies that Return can go to; the host fills it.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct GuiInPlaceReturns {
    /// A component is edited in its assembly.
    pub parent: bool,
    /// The assembly of the component is itself edited in another assembly.
    pub top: bool,
}

/// Whether a return command has a target; `None` for a different command.
pub(crate) fn has_target(command: &str, state: &GuiCommandState) -> Option<bool> {
    match command {
        RETURN | RETURN_TO_PARENT => Some(state.in_place_returns.parent),
        RETURN_TO_TOP => Some(state.in_place_returns.top),
        _ => None,
    }
}

/// What the one Return command does now: end the sketch, or go one level up.
pub(crate) fn primary_action(state: &GuiCommandState) -> GuiShellAction {
    if state.authoring == crate::GuiAuthoringContext::Sketch {
        GuiShellAction::FinishSketch
    } else {
        GuiShellAction::Command(RETURN)
    }
}

/// The Return button, and an arrow that opens the list of targets.
pub(crate) fn draw_panel(
    ui: &Ui,
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let [width, height] = icons.appearance.single_cell();
    let button = [width - ARROW_WIDTH - GAP, height];
    let action = GuiShellAction::Command(RETURN);
    icons.command_button(ui, "Return", action, state, button, actions);
    ui.same_line_with_spacing(0.0, GAP);
    if ui.button_with_size("v##in-place-return", icons.cell([ARROW_WIDTH, height])) {
        ui.open_popup(TARGET_MENU);
    }
    crate::accessibility::record_button(ui, "Return Targets", true);
    let _padding = ui.push_style_var(StyleVar::WindowPadding([8.0, 4.0]));
    if let Some(_menu) = ui.begin_popup(TARGET_MENU) {
        target_rows(ui, state, actions);
    }
}

fn target_rows(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let targets = [
        ("Return to Parent", RETURN_TO_PARENT),
        ("Return to Top", RETURN_TO_TOP),
    ];
    for (label, command) in targets {
        let action = GuiShellAction::Command(command);
        let row = ui.menu_row_config(label);
        if row.enabled(action.enabled(state)).build() {
            actions.push(action);
        }
    }
}
