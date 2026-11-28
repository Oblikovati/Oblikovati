// SPDX-License-Identifier: GPL-2.0-only
//! Dockable iPart Author dialog for creating and editing part member tables (#3918).
mod options;
mod table;
mod tabs;
pub mod types;

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_window::DockableWindow;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::ipart_factory::IpartFactory;
pub use types::{GuiIpartAction, GuiIpartParameterCandidate};

pub(crate) const IPART_WINDOW_TITLE: &str = "iPart Author";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum IpartTab {
    #[default]
    Parameters,
    Properties,
    Suppression,
    Other,
}

#[derive(Default)]
pub(crate) struct IpartDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    draft: Option<IpartFactory>,
    selection: tabs::TabSelection,
    options: options::IpartOptionsDraft,
}

impl DockableWindow for IpartDialog {}

impl IpartDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(IPART_WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState) {
        let Some(document) = state.document else {
            return;
        };
        let Some(browser) = &state.browser else {
            return;
        };
        self.document = Some(document);
        let factory = browser
            .ipart_factory
            .clone()
            .unwrap_or_else(|| IpartFactory::new_for_document(&browser.name));
        self.selection = tabs::TabSelection::default();
        for col in &factory.columns {
            if matches!(
                col.kind,
                oblikovati_model::ipart_factory::IpartColumnKind::Other { .. }
            ) {
                self.selection
                    .other_rename_buffers
                    .insert(col.id.clone(), col.header.clone());
            }
        }
        self.draft = Some(factory);
        self.options = options::IpartOptionsDraft::default();
        self.dock.set_open(true);
    }

    pub(crate) fn close(&mut self) {
        self.dock.set_open(false);
        self.draft = None;
        self.document = None;
        self.options = options::IpartOptionsDraft::default();
    }

    pub(crate) fn synchronize(&mut self, state: &GuiCommandState) {
        if self.dock.is_open()
            && (self.document != state.document || state.authoring != GuiAuthoringContext::Part)
        {
            self.close();
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if !self.dock.is_open() {
            return;
        }
        let Some(browser) = &state.browser else {
            self.close();
            return;
        };
        let Some(document) = self.document else {
            self.close();
            return;
        };
        let mut open = true;
        let mut accept = false;
        let mut cancel = false;
        let size = [620., 440.];
        let origin = [
            area.left + ((area.right - area.left) - size[0]).max(24.) * 0.5,
            area.top + 24.,
        ];
        Self::fit_dockable(ui, IPART_WINDOW_TITLE, origin, size);
        if let Some(_window) = Self::dockable_window(ui, IPART_WINDOW_TITLE, &mut open).begin() {
            if let Some(draft) = self.draft.as_mut() {
                tabs::draw_tabs(ui, browser, draft, &mut self.selection);
                ui.separator();
                table::draw_member_table(ui, draft);
                ui.separator();
                if ui.button("Options") {
                    self.options.request_open(&draft.naming);
                }
                ui.same_line();
                if ui.button("OK") {
                    accept = true;
                }
                ui.same_line();
                if ui.button("Cancel") {
                    cancel = true;
                }
                if let Some(updated_naming) = self.options.draw(ui) {
                    draft.naming = updated_naming;
                }
            }
        }
        if accept {
            if let Some(factory) = self.draft.take() {
                actions.push(GuiShellAction::Ipart(GuiIpartAction::Commit {
                    document,
                    factory,
                }));
            }
            self.close();
        } else if cancel || !open {
            self.close();
        }
    }
}
