// SPDX-License-Identifier: GPL-2.0-only
//! Event routing, GUI event handling, and interactive tool lifecycle methods on [`DesktopRuntime`].

use super::{DesktopRuntime, input_routing};
use oblikovati_command_core::{RouteDecision, RouterContext, ToolLaunchMode};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_gui::{
    DeclarativeGuiEvent, DrawingPanelKind, GuiInputEvent, GuiOriginPlaneKind, GuiShellAction,
    PropertyPanelEvent,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn route_viewport_events(&mut self, events: &[ViewportEvent]) -> Vec<GuiInputEvent> {
        let mut gui_events = Vec::new();
        for event in events {
            if matches!(event, ViewportEvent::CloseRequested) {
                self.exit_requested = true;
                continue;
            }
            if self.try_route_key_event(event) || self.try_route_drawing_pointer_event(event) {
                continue;
            }
            gui_events.extend(input_routing::viewport_event_to_gui(event));
        }
        gui_events
    }

    fn try_route_drawing_pointer_event(&mut self, event: &ViewportEvent) -> bool {
        let ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            ..
        }) = event
        else {
            return false;
        };
        self.try_route_drawing_viewport_click(*position)
    }

    fn try_route_key_event(&mut self, event: &ViewportEvent) -> bool {
        let ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            pressed,
            modifiers,
            ..
        }) = event
        else {
            return false;
        };
        self.route_physical_key(*key, *modifiers, *pressed)
    }

    fn route_physical_key(
        &mut self,
        key: ViewportPhysicalKey,
        modifiers: ViewportModifiers,
        pressed: bool,
    ) -> bool {
        let mut ctx = RouterContext {
            modal_text_focus: self.want_text_input,
            popup_open: self.popup_open,
            in_canvas_dimension_focus: false,
            ribbon_keytips_active: self.shell.show_key_tips(),
            active_tool: None,
            active_environment: self.workspace.active_environment(),
        };
        if let Some(tool) = self.workspace.repl().active_tool() {
            ctx = ctx.with_active_tool(tool);
        }
        let key_event = input_routing::key_input_event(key, modifiers, pressed);
        let decision = self.workspace.route_key(&key_event, &ctx);
        self.apply_key_route_decision(decision)
    }

    fn apply_key_route_decision(&mut self, decision: RouteDecision) -> bool {
        match decision {
            RouteDecision::BeginCommandTyping { .. } => self.shell.apply_route_decision(&decision),
            RouteDecision::InvokeOperation {
                command_id,
                pressed: true,
                ..
            } => {
                if let Err(err) = self.start_command(&command_id) {
                    self.status_message = err;
                }
                true
            }
            _ => false,
        }
    }

    pub(super) fn handle_gui_event(&mut self, event: &DeclarativeGuiEvent) {
        if self.handle_update_gui_event(event) {
            return;
        }
        match event {
            DeclarativeGuiEvent::ExecuteCommand(id) => self.run_command_or_status(id),
            DeclarativeGuiEvent::SubmitCommandLine(line) => self.submit_repl_line(line),
            DeclarativeGuiEvent::EscapeCommandLine => self.escape_active_interaction(),
            DeclarativeGuiEvent::PropertyPanel(pe) => self.handle_property_panel_event(pe),
            DeclarativeGuiEvent::EditFeature(id) => self.open_feature_or_status(*id),
            DeclarativeGuiEvent::PinToQuickAccess(id) => {
                self.shell.quick_access_declarative_mut().pin(id.clone());
            }
            DeclarativeGuiEvent::UnpinFromQuickAccess(id) => {
                self.shell.quick_access_declarative_mut().unpin(id);
            }
            DeclarativeGuiEvent::RebindOperation {
                operation_id,
                chord,
            } => self.rebind_or_status(operation_id, *chord),
            _ => {}
        }
    }

    fn handle_update_gui_event(&mut self, event: &DeclarativeGuiEvent) -> bool {
        match event {
            DeclarativeGuiEvent::OpenSoftwareUpdate => {
                let dirty = self.has_unsaved_documents();
                self.shell.set_update_snapshot(self.updater.snapshot(dirty));
                self.shell.software_update_mut().set_open(true);
            }
            DeclarativeGuiEvent::CheckForUpdates => self.perform_update_check(),
            DeclarativeGuiEvent::DownloadUpdate => self.perform_update_download(),
            DeclarativeGuiEvent::UpgradeViaPackageManager => {
                self.perform_package_manager_upgrade();
            }
            DeclarativeGuiEvent::ApplyUpdateAndRestart => {
                self.perform_apply_update_and_restart();
            }
            _ => return false,
        }
        true
    }

    pub(super) fn perform_update_check(&mut self) {
        let dirty = self.has_unsaved_documents();
        let (snap, msg) = self.updater.check_for_updates(dirty);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
    }

    fn perform_update_download(&mut self) {
        let dirty = self.has_unsaved_documents();
        let (snap, msg) = self.updater.download_update(dirty);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
    }

    fn perform_package_manager_upgrade(&mut self) {
        let dirty = self.has_unsaved_documents();
        let (snap, msg) = self.updater.upgrade_via_package_manager(dirty);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
    }

    fn perform_apply_update_and_restart(&mut self) {
        let dirty = self.has_unsaved_documents();
        if dirty {
            let (snap, msg, _) = self.updater.apply_staged(true);
            self.shell.set_update_snapshot(snap);
            self.status_message = msg;
            return;
        }
        let (snap, msg, should_exit) = self.updater.apply_staged(false);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
        if should_exit {
            self.exit_requested = true;
        }
    }

    fn open_feature_or_status(&mut self, feature_id: oblikovati_foundation::FeatureId) {
        if let Err(err) = self.open_feature_edit(feature_id) {
            self.status_message = err;
        }
    }

    fn rebind_or_status(
        &mut self,
        operation_id: &str,
        chord: Option<oblikovati_command_core::ShortcutChord>,
    ) {
        if let Err(err) = self.workspace.router_mut().rebind(operation_id, chord) {
            self.status_message = err.to_string();
        }
    }

    fn run_command_or_status(&mut self, id: &str) {
        if let Err(err) = self.start_command(id) {
            self.status_message = err;
        }
    }

    pub(super) fn sync_panel_visibility_from_repl(&mut self) {
        match self.workspace.repl().active_tool() {
            Some(tool) if !self.shell.property_panel().is_open() => {
                self.shell.open_property_panel(tool.panel_spec());
            }
            None if self.shell.property_panel().is_open()
                && !self.has_non_repl_declarative_panel() =>
            {
                self.shell.close_property_panel();
            }
            _ => {}
        }
    }

    fn has_non_repl_declarative_panel(&self) -> bool {
        self.drawing_canvas.active_panel().is_some()
            || self.assembly_viewport.active_panel().is_some()
            || self.shell.active_assembly_panel().is_some()
    }

    fn submit_repl_line(&mut self, line: &str) {
        let res = self.workspace.submit_command_line(line);
        let err_msg = res.error.clone();
        if !res.error.is_empty() {
            self.status_message = res.error;
        } else if !res.prompt.is_empty() {
            self.status_message = res.prompt;
        }
        self.sync_panel_after_repl(&err_msg);
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn sync_panel_after_repl(&mut self, err_msg: &str) {
        let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) else {
            self.shell.close_property_panel();
            return;
        };
        if self.shell.property_panel().is_open() {
            self.shell.update_property_panel(spec);
        } else {
            self.shell.open_property_panel(spec);
        }
        if !err_msg.is_empty() {
            self.shell
                .property_panel_mut()
                .push_diagnostic(Diagnostic::new(Severity::Error, "repl.rejected", err_msg));
        }
    }

    fn escape_active_interaction(&mut self) {
        if self.drawing_canvas.active_panel().is_some() {
            let _ = self.cancel_drawing_panel();
            return;
        }
        if self.assembly_viewport.active_panel().is_some() {
            let _ = self.cancel_assembly_panel();
            return;
        }
        if self.cancel_sketch3d_panel() {
            return;
        }
        let res = self.workspace.escape_command_line();
        self.shell.close_property_panel();
        self.status_message = if res.prompt.is_empty() {
            "Ready".into()
        } else {
            res.prompt
        };
    }

    fn handle_property_panel_event(&mut self, event: &PropertyPanelEvent) {
        match event {
            PropertyPanelEvent::FieldChanged { field_id, value } => {
                self.apply_panel_field_change(field_id, value.clone());
            }
            PropertyPanelEvent::Ok => self.commit_panel_tool(false),
            PropertyPanelEvent::Apply => self.commit_panel_tool(true),
            PropertyPanelEvent::Cancel => self.escape_active_interaction(),
            PropertyPanelEvent::SelectorActivated { .. }
            | PropertyPanelEvent::PresetSelected(_) => {}
        }
    }

    fn apply_panel_field_change(
        &mut self,
        field_id: &str,
        value: oblikovati_command_core::PanelValue,
    ) {
        if let Some(kind) = self.sketch3d_panels.active_panel() {
            self.sketch3d_panels
                .set_field(field_id, format!("{value:?}"));
            self.status_message = format!("{}: updated {field_id}", kind.title());
            return;
        }
        let res = self.workspace.edit_active_tool_field(field_id, value);
        if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
            self.shell.update_property_panel(spec);
        }
        if !res.error.is_empty() {
            self.status_message = res.error.clone();
            self.shell
                .property_panel_mut()
                .push_diagnostic(Diagnostic::new(Severity::Error, "panel.field", res.error));
        } else if !res.prompt.is_empty() {
            self.status_message = res.prompt;
        }
    }

    fn commit_panel_tool(&mut self, keep_open: bool) {
        if self.assembly_viewport.active_panel().is_some() {
            let _ = self.commit_assembly_panel(keep_open);
            return;
        }
        if self.sketch3d_panels.active_panel().is_some() {
            let _ = self.commit_sketch3d_panel(keep_open);
            return;
        }
        match self.workspace.commit_active_tool(keep_open) {
            Ok(msg) => self.on_panel_commit_ok(msg, keep_open),
            Err(err) => self.on_panel_commit_err(err.to_string()),
        }
    }

    fn on_panel_commit_ok(&mut self, msg: String, keep_open: bool) {
        self.status_message = msg;
        if keep_open {
            if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
                self.shell.update_property_panel(spec);
            }
        } else {
            self.shell.close_property_panel();
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    pub(super) fn on_panel_commit_err(&mut self, msg: String) {
        self.status_message = msg.clone();
        if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
            self.shell.update_property_panel(spec);
        }
        self.shell
            .property_panel_mut()
            .push_diagnostic(Diagnostic::new(Severity::Error, "panel.commit", msg));
    }

    pub(super) fn try_builtin_workspace_command(
        &mut self,
        command_id: &str,
    ) -> Result<bool, String> {
        if command_id == "Help.CheckForUpdates" {
            self.shell.software_update_mut().set_open(true);
            self.status_message = "Software Update".into();
            return Ok(true);
        }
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

    /// Dispatch a [`GuiShellAction`] emitted by the GUI frame into [`DesktopRuntime`] (#4301).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::{GuiOriginPlaneKind, GuiShellAction};
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.handle_shell_action(&GuiShellAction::StartSketchOn(GuiOriginPlaneKind::Xy));
    /// ```
    pub fn handle_shell_action(&mut self, action: &GuiShellAction) {
        if self.try_document_shell_action(action) {
            return;
        }
        if let Some(plane) = sketch_plane_from_shell_action(action) {
            if let Err(err) = self.start_sketch_on_plane(&plane) {
                self.status_message = err;
            }
            return;
        }
        if let GuiShellAction::EditDrawingDetailProperties(req) = action {
            if let Err(err) = self.edit_drawing_view(&req.view_name) {
                self.status_message = err;
            }
            return;
        }
        if let Some(kind) = drawing_panel_from_shell_action(action) {
            self.open_drawing_panel(kind, ToolLaunchMode::Create);
        }
    }

    /// Start a 2D sketch on an origin plane (`XY`/`XZ`/`YZ`) or custom work plane (`Work Plane1` / `plane/<id>`) (#4301).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _idx = rt.start_sketch_on_plane("XY");
    /// ```
    pub fn start_sketch_on_plane(&mut self, plane: &str) -> Result<i64, String> {
        let req = serde_json::to_vec(&oblikovati_api::wire::CreateSketchArgs {
            plane: plane.to_owned(),
            ..Default::default()
        })
        .map_err(|err| format!("start_sketch_on_plane {plane:?}: encode error: {err}"))?;
        let mut no_cap = || Err("start_sketch_on_plane: viewport capture unavailable".to_owned());
        let reply = self
            .dispatch_wire(
                oblikovati_api::wire::METHOD_SKETCH_CREATE,
                &req,
                &mut no_cap,
            )
            .map_err(|err| err.0)?;
        let created: oblikovati_api::wire::CreateSketchResult = serde_json::from_slice(&reply)
            .map_err(|err| format!("start_sketch_on_plane {plane:?}: decode error: {err}"))?;
        let _ = self.sync_display_from_workspace()?;
        self.status_message = format!("Started sketch on {plane}");
        Ok(created.sketch_index)
    }
}

fn origin_plane_name(kind: GuiOriginPlaneKind) -> &'static str {
    match kind {
        GuiOriginPlaneKind::Xy => "XY",
        GuiOriginPlaneKind::Xz => "XZ",
        GuiOriginPlaneKind::Yz => "YZ",
    }
}

fn sketch_plane_from_shell_action(action: &GuiShellAction) -> Option<String> {
    match action {
        GuiShellAction::StartSketchOn(origin) => Some(origin_plane_name(*origin).to_owned()),
        GuiShellAction::StartSketchOnWorkPlane(id) => Some(format!("plane/{}", id.0)),
        GuiShellAction::StartSketchOnSelectedFace { key, .. } => Some(format!("face:{key}")),
        GuiShellAction::StartSketchAt {
            origin_plane: Some(origin),
            ..
        } => Some(origin_plane_name(*origin).to_owned()),
        _ => None,
    }
}

fn drawing_panel_from_shell_action(action: &GuiShellAction) -> Option<DrawingPanelKind> {
    match action {
        GuiShellAction::CreateDrawingBaseView(_) => Some(DrawingPanelKind::BaseView),
        GuiShellAction::CreateDrawingProjectedViews(_) => Some(DrawingPanelKind::ProjectedView),
        GuiShellAction::CreateDrawingAuxiliaryView(_) => Some(DrawingPanelKind::AuxiliaryView),
        GuiShellAction::CreateDrawingDetailView(_) => Some(DrawingPanelKind::DetailView),
        GuiShellAction::DrawingSection(_) => Some(DrawingPanelKind::SectionView),
        GuiShellAction::DrawingBreak(_) => Some(DrawingPanelKind::BreakView),
        GuiShellAction::DrawingBreakOut(_) => Some(DrawingPanelKind::BreakOutView),
        GuiShellAction::DrawingSlice(_) => Some(DrawingPanelKind::SliceView),
        GuiShellAction::DrawingOverlay(_) => Some(DrawingPanelKind::OverlayView),
        _ => None,
    }
}
