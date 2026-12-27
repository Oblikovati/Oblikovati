// SPDX-License-Identifier: GPL-2.0-only
//! Simplify for an assembly (#4433): which components and features the new part loses, and which
//! ones become envelopes. The host owns the inputs, because a click in the view changes them too.

mod remove;
mod sections;
mod types;

pub use types::{
    GuiDetailFilter, GuiDetailRule, GuiEnvelopeScope, GuiEnvelopeShape, GuiSimplifyAction,
    GuiSimplifyDraft, GuiSimplifyPreset, GuiSimplifyWindow, SIMPLIFY_DETAILS,
};

use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::{button, toggle};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const DOCK: &str = "Simplify Assembly";
/// Beside the middle of the view, because the user selects parts there.
const POSITION: [f32; 2] = [915., 190.];
const SIZE: [f32; 2] = [520., 620.];
const MESSAGE: &str = "The assembly must be saved before the Simplify operation.";

type Section = fn(&Ui, &GuiSimplifyWindow, &mut GuiSimplifyDraft);

const SECTIONS: [(&str, Section); 6] = [
    ("Input", sections::input),
    ("Replace with Envelopes", sections::envelopes),
    ("Exclude Components", remove::components),
    ("Remove Features", remove::features),
    ("Output", sections::output),
    ("Advanced Properties", sections::advanced),
];
const REMOVE_FEATURES: usize = 3;

/// Presentation-owned lifecycle of the window.
#[derive(Default)]
pub(crate) struct SimplifyWindowUi {
    dock: DockableState,
}

impl DockableWindow for SimplifyWindowUi {}

impl SimplifyWindowUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DOCK, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.simplify_window.is_some());
    }

    pub(crate) fn draw(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.simplify_needs_file {
            message(ui, actions);
        }
        let Some(window) = &state.simplify_window else {
            return;
        };
        Self::fit_dockable(ui, DOCK, POSITION, SIZE);
        let (mut draft, mut asked, mut open) = (window.draft.clone(), Vec::new(), true);
        Self::dockable_window(ui, DOCK, &mut open).build(|| {
            crate::accessibility::record_dialog(ui, DOCK);
            preset(ui, &mut draft);
            body(ui, window, &mut draft);
            footer(ui, window, &mut asked);
        });
        finish_simplify_window(window, draft, open, asked, actions);
    }
}

fn finish_simplify_window(
    window: &GuiSimplifyWindow,
    draft: GuiSimplifyDraft,
    open: bool,
    mut asked: Vec<GuiSimplifyAction>,
    actions: &mut Vec<GuiShellAction>,
) {
    if draft != window.draft {
        asked.insert(0, GuiSimplifyAction::Change(Box::new(draft)));
    }
    if !open {
        asked.push(GuiSimplifyAction::Close);
    }
    actions.extend(asked.into_iter().map(GuiShellAction::SimplifyAssembly));
}

fn message(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    ui.open_popup("Simplify");
    let Some(_message) = ui.modal_dialog("Simplify") else {
        return;
    };
    ui.plain_text(MESSAGE);
    if button(ui, "OK", true) {
        let close = GuiSimplifyAction::CloseMessage;
        actions.push(GuiShellAction::SimplifyAssembly(close));
        ui.close_current_popup();
    }
}

fn preset(ui: &Ui, draft: &mut GuiSimplifyDraft) {
    let all = GuiSimplifyPreset::ALL;
    let labels = all.map(GuiSimplifyPreset::label);
    let mut chosen = position(&all, &draft.preset);
    if ui
        .drop_list("Preset", labels[chosen])
        .choose(&mut chosen, &labels)
    {
        draft.apply(all[chosen]);
    }
}

fn position<T: PartialEq>(all: &[T], wanted: &T) -> usize {
    all.iter().position(|it| it == wanted).unwrap_or_default()
}

fn body(ui: &Ui, window: &GuiSimplifyWindow, draft: &mut GuiSimplifyDraft) {
    let above_footer = [0., -2.5 * ui.frame_height_with_spacing()];
    let area = ui.child_window("##simplify-sections").size(above_footer);
    area.build(|| {
        for (index, (title, draw)) in SECTIONS.into_iter().enumerate() {
            if index == REMOVE_FEATURES && !draft.removes_features() {
                continue;
            }
            let is_open = draft.sections[index];
            if toggle(ui, title, is_open, true) {
                draft.sections[index] = !is_open;
            }
            if is_open {
                draw(ui, window, draft);
                ui.separator();
            }
        }
    });
}

fn footer(ui: &Ui, window: &GuiSimplifyWindow, asked: &mut Vec<GuiSimplifyAction>) {
    if !window.refusal.is_empty() {
        ui.plain_text_wrapped(&window.refusal);
    }
    if button(ui, "OK", window.can_accept) {
        asked.push(GuiSimplifyAction::Accept);
    }
    ui.same_line();
    if button(ui, "Cancel", true) {
        asked.push(GuiSimplifyAction::Close);
    }
}
