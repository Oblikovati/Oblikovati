// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Properties dialog for Freeform Make Uniform (#3918).
pub mod types;

use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiFreeformAction, GuiShellAction};
use imgui::{StyleColor, Ui};
pub use types::{GuiFreeformMakeUniformAction, GuiFreeformMakeUniformState};

const WINDOW_TITLE: &str = "Make Uniform";
const STATUS_PROMPT: &str = "Select freeform bodies to make uniform";

#[derive(Default)]
pub(crate) struct FreeformMakeUniformDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    presets_shown: bool,
}

impl crate::dockable_window::DockableWindow for FreeformMakeUniformDialog {}
crate::feature_properties::part_dialog_macros::impl_part_dockable!(
    FreeformMakeUniformDialog,
    WINDOW_TITLE
);

impl FreeformMakeUniformDialog {
    pub(crate) fn status_prompt(&self) -> Option<&'static str> {
        self.document.map(|_| STATUS_PROMPT)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        if state.document.is_none() || state.authoring != GuiAuthoringContext::Freeform {
            return;
        }
        self.document = state.document;
        self.dock.set_open(true);
        actions.push(GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
            GuiFreeformMakeUniformAction::Begin,
        )));
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        ctx: crate::feature_properties::PanelCtx<'_>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let selected_count = state
            .freeform_make_uniform
            .as_ref()
            .filter(|m| m.active)
            .map_or(0, |m| m.selected_body_count);
        crate::feature_properties::freeform::run_simple_freeform_panel::<Self>(
            ui,
            state,
            ctx,
            WINDOW_TITLE,
            "##freeform-make-uniform-adv",
            (264.0, 180.0, 152.0),
            &mut self.dock,
            &mut self.document,
            &mut self.presets_shown,
            actions,
            GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
                GuiFreeformMakeUniformAction::Commit,
            )),
            GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
                GuiFreeformMakeUniformAction::Cancel,
            )),
            |ui, _| {
                draw_bodies_selector(ui, selected_count);
                selected_count > 0
            },
        );
    }
}

fn draw_bodies_selector(ui: &Ui, selected_count: usize) {
    let active_color = ui.style_color(StyleColor::ButtonActive);
    let _lit = ui.push_style_color(StyleColor::Button, active_color);
    let _ = widget_abi::button(ui, "Bodies", [84.0, 22.0]);
    drop(_lit);
    ui.same_line_with_spacing(0.0, 8.0);
    let summary = if selected_count == 0 {
        "Select bodies (Active)".to_string()
    } else if selected_count == 1 {
        "1 Body".to_string()
    } else {
        format!("{selected_count} Bodies")
    };
    ui.text(summary);
}

crate::feature_properties::part_dialog_macros::impl_part_close!(
    FreeformMakeUniformDialog,
    GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
        GuiFreeformMakeUniformAction::Cancel,
    ))
);

#[cfg(test)]
mod tests {
    use super::*;

    fn freeform_state(selected_body_count: usize) -> GuiCommandState {
        GuiCommandState {
            document: Some(1),
            authoring: GuiAuthoringContext::Freeform,
            certified_part_feature_available: true,
            freeform_make_uniform: Some(GuiFreeformMakeUniformState {
                active: true,
                selected_body_count,
                mesh_revision: 1,
            }),
            ..Default::default()
        }
    }

    #[test]
    fn make_uniform_open_close_and_commit_enablement() {
        let mut dialog = FreeformMakeUniformDialog::default();
        let empty = freeform_state(0);
        let mut actions = Vec::new();

        dialog.open(&empty, &mut actions);
        assert_eq!(dialog.document, Some(1));
        assert_eq!(dialog.status_prompt(), Some(STATUS_PROMPT));
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
                GuiFreeformMakeUniformAction::Begin
            ))]
        );
        assert!(!GuiFreeformMakeUniformAction::Commit.enabled(&empty));

        let selected = freeform_state(1);
        assert!(GuiFreeformMakeUniformAction::Commit.enabled(&selected));

        actions.clear();
        dialog.close(&mut actions);
        assert_eq!(dialog.document, None);
        assert_eq!(dialog.status_prompt(), None);
        assert_eq!(
            actions,
            vec![GuiShellAction::Freeform(GuiFreeformAction::MakeUniform(
                GuiFreeformMakeUniformAction::Cancel
            ))]
        );
    }
}
