// SPDX-License-Identifier: GPL-2.0-only
//! Declarative surfacing and visual-diagnostic panel lifecycle on [`DesktopRuntime`] (#4304).

use super::DesktopRuntime;
use oblikovati_api::{
    types::{
        DOCUMENT_ASSEMBLY, DOCUMENT_DRAWING, DOCUMENT_PART, DOCUMENT_PRESENTATION, DocumentType,
    },
    wire::DocumentInfo,
};
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::SurfacingPanelKind;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open a declarative Surfacing or visual-diagnostic panel in `GuiFrameEngine`.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::SurfacingPanelKind;
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _ = rt.open_surfacing_panel(SurfacingPanelKind::ZebraAnalysis, ToolLaunchMode::Create);
    /// ```
    pub fn open_surfacing_panel(
        &mut self,
        kind: SurfacingPanelKind,
        mode: ToolLaunchMode,
    ) -> Result<(), String> {
        let spec = self.resolve_surfacing_panel_spec(kind, mode)?;
        self.shell.open_surfacing_panel(kind, spec);
        self.status_message = kind.viewport_prompt().to_owned();
        Ok(())
    }

    /// Return the currently open declarative surfacing or diagnostic panel, if any.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert_eq!(rt.active_surfacing_panel(), None);
    /// ```
    pub fn active_surfacing_panel(&self) -> Option<SurfacingPanelKind> {
        self.shell.active_surfacing_panel()
    }

    /// Close any active declarative surfacing or diagnostic panel and clear its status.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.close_surfacing_panel();
    /// ```
    pub fn close_surfacing_panel(&mut self) {
        self.shell.close_surfacing_panel();
    }

    fn resolve_surfacing_panel_spec(
        &mut self,
        kind: SurfacingPanelKind,
        mode: ToolLaunchMode,
    ) -> Result<PropertyPanelSpec, String> {
        // Stitch resolves through the workspace command catalog, which owns its only spec.
        if let Some(diagnostic_spec) = kind.diagnostic_panel_spec() {
            self.workspace.install_panel_spec_tool(
                diagnostic_spec.clone(),
                kind.viewport_prompt(),
                mode,
            );
            return Ok(diagnostic_spec);
        }
        self.workspace
            .start_command_in_repl(kind.slice_command_id(), mode)
            .map_err(|err| format!("open surfacing panel {}: {err}", kind.command_id()))
    }

    pub(super) fn open_software_update_modal(&mut self) {
        let dirty = self.has_unsaved_documents();
        self.shell.set_update_snapshot(self.updater.snapshot(dirty));
        self.shell.software_update_mut().set_open(true);
        self.status_message = "Software Update".into();
    }

    pub(super) fn reset_camera_to_home(&mut self) {
        *self.workspace.camera_mut() = oblikovati_workspace::CameraState::default();
        self.sync_camera_from_workspace();
        self.status_message = "Home view".into();
    }

    pub(super) fn try_builtin_workspace_command(
        &mut self,
        command_id: &str,
    ) -> Result<bool, String> {
        match command_id {
            "Help.CheckForUpdates" => {
                self.open_software_update_modal();
                return Ok(true);
            }
            "View.Home" | "view.home" | "View.Orient.Iso" | "View.FitAll" | "view.fit_all" => {
                self.reset_camera_to_home();
                return Ok(true);
            }
            "Cancel" | "Command.Cancel" => {
                self.escape_active_interaction();
                return Ok(true);
            }
            _ => {}
        }
        self.try_active_document_builtin_command(command_id)
    }

    fn try_active_document_builtin_command(&mut self, command_id: &str) -> Result<bool, String> {
        let Some(active) = self.workspace.active_document_id() else {
            return Ok(false);
        };
        self.dispatch_active_doc_builtin(active, command_id)
    }

    fn dispatch_active_doc_builtin(
        &mut self,
        active: oblikovati_foundation::DocumentId,
        command_id: &str,
    ) -> Result<bool, String> {
        match command_id {
            "Edit.Undo" => self.builtin_undo(active),
            "Edit.Redo" => self.builtin_redo(active),
            "File.Save" => self.builtin_save(active),
            "Cancel" | "Command.Cancel" => {
                self.escape_active_interaction();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn builtin_undo(&mut self, active: oblikovati_foundation::DocumentId) -> Result<bool, String> {
        self.workspace.undo(active).map_err(|e| e.to_string())?;
        let _ = self.sync_display_from_workspace()?;
        self.status_message = "Undid last edit".into();
        Ok(true)
    }

    fn builtin_redo(&mut self, active: oblikovati_foundation::DocumentId) -> Result<bool, String> {
        self.workspace.redo(active).map_err(|e| e.to_string())?;
        let _ = self.sync_display_from_workspace()?;
        self.status_message = "Redid edit".into();
        Ok(true)
    }

    fn builtin_save(&mut self, active: oblikovati_foundation::DocumentId) -> Result<bool, String> {
        self.workspace
            .save_document(active, &self.version, &mut self.guids)
            .map_err(|e| e.to_string())?;
        self.status_message = "Saved document".into();
        Ok(true)
    }

    pub(super) fn active_gui_documents(&self) -> (Option<(u64, DocumentType)>, Vec<DocumentInfo>) {
        let active_id = self.workspace.active_document_id();
        let active_doc = self
            .workspace
            .active_document()
            .map(|doc| (doc.id().raw(), to_gui_doc_type(doc.kind())));
        let open_docs = self
            .workspace
            .documents()
            .iter()
            .map(|(&id, doc)| build_gui_doc_info(&self.workspace, id, doc, active_id))
            .collect();
        (active_doc, open_docs)
    }
}

fn build_gui_doc_info<F: DocumentFiles>(
    ws: &oblikovati_workspace::Workspace<F>,
    id: oblikovati_foundation::DocumentId,
    doc: &oblikovati_workspace::OpenDocument,
    active_id: Option<oblikovati_foundation::DocumentId>,
) -> DocumentInfo {
    let name = non_empty_doc_title(doc.display_name(), id.raw());
    DocumentInfo {
        id: id.raw(),
        name,
        type_: doc_kind_wire_label(doc.kind()).to_owned(),
        dirty: doc.is_dirty(),
        visible: true,
        active: active_id == Some(id),
        express: ws.is_express_document(id),
        ..DocumentInfo::default()
    }
}

fn non_empty_doc_title(raw: &str, raw_id: u64) -> String {
    let clean = raw.replace('\0', "");
    if clean.trim().is_empty() {
        format!("Document{raw_id}")
    } else {
        clean
    }
}

fn to_gui_doc_type(kind: DocumentKind) -> DocumentType {
    match kind {
        DocumentKind::Part => DOCUMENT_PART,
        DocumentKind::Assembly => DOCUMENT_ASSEMBLY,
        DocumentKind::Drawing => DOCUMENT_DRAWING,
        DocumentKind::Presentation => DOCUMENT_PRESENTATION,
    }
}

fn doc_kind_wire_label(kind: DocumentKind) -> &'static str {
    match kind {
        DocumentKind::Part => "part",
        DocumentKind::Assembly => "assembly",
        DocumentKind::Drawing => "drawing",
        DocumentKind::Presentation => "presentation",
    }
}
