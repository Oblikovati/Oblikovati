// SPDX-License-Identifier: GPL-2.0-only
//! Transient modals for View > Visibility (Center of Gravity update) and Inspect > Zebra Analysis.
mod cog_triad;
pub(crate) mod types;

pub(crate) use cog_triad::draw_cog_triad;
pub use types::{
    GuiBrowserAnalysis, GuiCogPromptMode, GuiCogTriad, GuiViewVisibilityAction,
    GuiViewVisibilityState,
};

use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const COG_TITLE: &str = "Update Center of Gravity";
const ZEBRA_TITLE: &str = "Zebra Analysis";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum ZebraScope {
    #[default]
    All,
    Faces,
}

/// Transient modal state for Center of Gravity confirmation and Zebra Analysis creation.
#[derive(Debug, Default)]
pub(crate) struct ViewVisibilityDialogs {
    cog_modal_pending: bool,
    cog_modal_open: bool,
    cog_prompt_choice: GuiCogPromptMode,
    zebra_modal_pending: bool,
    zebra_modal_open: bool,
    zebra_scope: ZebraScope,
    zebra_thickness: i32,
}

impl ViewVisibilityDialogs {
    /// Request the Center of Gravity update confirmation modal on the active frame.
    pub(crate) fn open_cog_prompt(&mut self, current: GuiCogPromptMode) {
        self.cog_prompt_choice = current;
        self.cog_modal_pending = true;
        self.cog_modal_open = true;
    }

    /// Request the Zebra Analysis creation dialog on the active frame.
    pub(crate) fn open_zebra_dialog(&mut self) {
        self.zebra_scope = ZebraScope::All;
        self.zebra_thickness = 50;
        self.zebra_modal_pending = true;
        self.zebra_modal_open = true;
    }

    /// Draw any open View > Visibility or Inspect > Zebra Analysis modal dialogs.
    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state.document.is_none() {
            self.cog_modal_pending = false;
            self.cog_modal_open = false;
            self.zebra_modal_pending = false;
            self.zebra_modal_open = false;
            return;
        }
        self.draw_cog_modal(ui, actions);
        self.draw_zebra_modal(ui, actions);
    }

    fn draw_cog_modal(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if std::mem::take(&mut self.cog_modal_pending) {
            ui.open_popup(COG_TITLE);
        }
        if !self.cog_modal_open {
            return;
        }
        let mut keep_open = true;
        ui.modal_popup_config(COG_TITLE)
            .always_auto_resize(true)
            .opened(&mut keep_open)
            .build(|| {
                ui.text_wrapped(
                    "The center of gravity is out of date. Do you want to update the center of gravity now?",
                );
                ui.spacing();
                let mut selected = GuiCogPromptMode::ALL
                    .iter()
                    .position(|mode| *mode == self.cog_prompt_choice)
                    .unwrap_or(0);
                let labels: Vec<&str> = GuiCogPromptMode::ALL
                    .iter()
                    .map(|mode| mode.label())
                    .collect();
                if ui.combo_simple_string("Message preference", &mut selected, &labels) {
                    self.cog_prompt_choice = GuiCogPromptMode::ALL[selected];
                }
                ui.spacing();
                if crate::widget_abi::button(ui, "OK", [88., 0.]) {
                    actions.push(GuiShellAction::ViewVisibility(
                        GuiViewVisibilityAction::ConfirmCenterOfGravityUpdate {
                            prompt_mode: self.cog_prompt_choice,
                        },
                    ));
                    self.cog_modal_open = false;
                    ui.close_current_popup();
                }
                ui.same_line();
                if crate::widget_abi::button(ui, "Cancel", [88., 0.]) {
                    self.cog_modal_open = false;
                    ui.close_current_popup();
                }
            });
        if !keep_open {
            self.cog_modal_open = false;
        }
    }

    fn draw_zebra_modal(&mut self, ui: &Ui, actions: &mut Vec<GuiShellAction>) {
        if std::mem::take(&mut self.zebra_modal_pending) {
            ui.open_popup(ZEBRA_TITLE);
        }
        if !self.zebra_modal_open {
            return;
        }
        let mut keep_open = true;
        ui.modal_popup_config(ZEBRA_TITLE)
            .always_auto_resize(true)
            .opened(&mut keep_open)
            .build(|| {
                ui.text("Selection");
                if ui.radio_button("All", &mut self.zebra_scope, ZebraScope::All) {
                    self.zebra_scope = ZebraScope::All;
                }
                ui.same_line();
                if ui.radio_button("Faces", &mut self.zebra_scope, ZebraScope::Faces) {
                    self.zebra_scope = ZebraScope::Faces;
                }
                ui.spacing();
                ui.text(format!("Stripe thickness: {}%", self.zebra_thickness));
                ui.spacing();
                if crate::widget_abi::button(ui, "OK", [88., 0.]) {
                    actions.push(GuiShellAction::ViewVisibility(
                        GuiViewVisibilityAction::CreateZebraAnalysis,
                    ));
                    self.zebra_modal_open = false;
                    ui.close_current_popup();
                }
                ui.same_line();
                if crate::widget_abi::button(ui, "Cancel", [88., 0.]) {
                    self.zebra_modal_open = false;
                    ui.close_current_popup();
                }
            });
        if !keep_open {
            self.zebra_modal_open = false;
        }
    }
}

/// Render the collapsible `Analysis` folder in the Model Browser when analyses exist.
pub(crate) fn browser_analysis_folder(
    ui: &Ui,
    analyses: &[GuiBrowserAnalysis],
    expansion: Option<bool>,
    actions: &mut Vec<GuiShellAction>,
) {
    if analyses.is_empty() {
        return;
    }
    let node = ui.tree_node_config("Analysis").default_open(true);
    let token = match expansion {
        Some(open) => node.opened(open, imgui::Condition::Always).push(),
        None => node.push(),
    };
    let Some(_folder) = token else {
        return;
    };
    for entry in analyses {
        let _id = ui.push_id(format!("analysis-{}", entry.id));
        let status = if entry.visible { "On" } else { "Off" };
        let label = format!("{} ({status})", entry.name);
        ui.selectable(&label);
        if let Some(_menu) = ui.begin_popup_context_item()
            && ui
                .menu_item_config("Visibility")
                .selected(entry.visible)
                .build()
        {
            actions.push(GuiShellAction::ViewVisibility(
                GuiViewVisibilityAction::SetAnalysisVisible {
                    id: entry.id,
                    visible: !entry.visible,
                },
            ));
        }
    }
}
