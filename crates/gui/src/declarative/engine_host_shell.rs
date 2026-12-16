// SPDX-License-Identifier: GPL-2.0-only
//! Shell-panel synchronization and workspace-document command helpers for [`crate::GuiFrameEngine`] (#4307).

use super::{EngineDeclarativeDocks, PropertyPanelEvent, ShellPanelAction, ShellPanelKind};
use crate::{GuiAuthoringContext, GuiCommandState, GuiFrameEngine};
use oblikovati_api::{
    types::{DOCUMENT_DRAWING, DOCUMENT_PART, DocumentType},
    wire::DocumentInfo,
};
use oblikovati_command_core::PropertyPanelSpec;

impl EngineDeclarativeDocks {
    pub(super) fn sync_shell_panel_events(&mut self, panel_events: &[PropertyPanelEvent]) {
        if self.shell_panels.active_panel().is_none() {
            return;
        }
        for ev in panel_events {
            self.apply_shell_panel_event(ev);
        }
    }

    fn apply_shell_panel_event(&mut self, ev: &PropertyPanelEvent) {
        match ev {
            PropertyPanelEvent::FieldChanged { .. } => self.shell_panels.mark_dirty(),
            PropertyPanelEvent::Apply => self.commit_embedded_shell_panel(true),
            PropertyPanelEvent::Ok => self.commit_embedded_shell_panel(false),
            PropertyPanelEvent::Cancel => {
                let _ = self.shell_panels.cancel();
                self.property_panel.close();
            }
            PropertyPanelEvent::SelectorActivated { .. }
            | PropertyPanelEvent::PresetSelected(_) => {}
        }
    }

    fn commit_embedded_shell_panel(&mut self, keep_open: bool) {
        self.last_committed_shell_spec = self.property_panel.spec().cloned();
        let _ = self.shell_panels.apply();
        if !keep_open {
            self.property_panel.close();
        }
    }
}

impl GuiFrameEngine {
    /// Open a declarative application shell panel with its populated [`PropertyPanelSpec`].
    pub fn open_shell_panel(&mut self, kind: ShellPanelKind) {
        self.clear_active_domain_panels();
        let _ = self.declarative.shell_panels.open(kind);
        self.declarative.last_committed_shell_spec = None;
        self.declarative
            .property_panel
            .open(kind.build_panel_spec());
    }

    /// Commit pending edits on the active declarative application shell panel.
    pub fn apply_shell_panel(&mut self, keep_open: bool) -> Option<ShellPanelAction> {
        self.declarative.last_committed_shell_spec =
            self.declarative.property_panel.spec().cloned();
        let action = self.declarative.shell_panels.apply()?;
        if !keep_open {
            let _ = self.declarative.shell_panels.cancel();
            self.declarative.property_panel.close();
        }
        Some(action)
    }

    /// Take the latest committed shell [`PropertyPanelSpec`] captured on `OK` or `Apply`.
    pub fn take_committed_shell_spec(&mut self) -> Option<PropertyPanelSpec> {
        self.declarative.last_committed_shell_spec.take()
    }

    /// Close the active declarative application shell panel.
    pub fn close_shell_panel(&mut self) {
        let _ = self.declarative.shell_panels.cancel();
        self.declarative.last_committed_shell_spec = None;
        self.declarative.property_panel.close();
    }

    /// Return the currently open declarative application shell panel, if any.
    pub fn active_shell_panel(&self) -> Option<ShellPanelKind> {
        self.declarative.shell_panels.active_panel()
    }
}

pub(super) fn build_workspace_commands(
    active_document: Option<(u64, DocumentType)>,
    open_documents: Vec<DocumentInfo>,
) -> GuiCommandState {
    let mut commands = GuiCommandState {
        documents: open_documents,
        ..GuiCommandState::default()
    };
    if let Some((doc_id, doc_type)) = active_document {
        commands.document = Some(doc_id);
        commands.document_type = Some(doc_type);
        commands.authoring = if doc_type == DOCUMENT_PART {
            GuiAuthoringContext::Part
        } else {
            GuiAuthoringContext::OtherDocument
        };
        if doc_type == DOCUMENT_DRAWING {
            commands.drawing_documents.insert(
                doc_id,
                oblikovati_model::drawing::DrawingDocument::default(),
            );
        }
    }
    commands
}

pub(super) fn sanitize_scale(scale: [f32; 2]) -> [f32; 2] {
    [
        if scale[0].is_finite() && scale[0] > 0.0 {
            scale[0]
        } else {
            1.0
        },
        if scale[1].is_finite() && scale[1] > 0.0 {
            scale[1]
        } else {
            1.0
        },
    ]
}
