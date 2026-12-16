// SPDX-License-Identifier: GPL-2.0-only
//! Event routing, GUI event handling, and interactive tool lifecycle methods on [`DesktopRuntime`].

use super::{DesktopRuntime, input_routing};
use oblikovati_command_core::{PanelValue, RouteDecision, RouterContext};
use oblikovati_foundation::{Diagnostic, DocumentId, Severity};
use oblikovati_gui::{DeclarativeGuiEvent, GuiInputEvent, PropertyPanelEvent};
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
            if self.try_route_key_event(event) || self.try_route_pointer_event(event) {
                continue;
            }
            gui_events.extend(input_routing::viewport_event_to_gui(event));
        }
        gui_events
    }

    fn try_route_pointer_event(&mut self, event: &ViewportEvent) -> bool {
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
            || self.try_route_sketch_viewport_click(*position)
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
        let ctx = self.router_context();
        let key_event = input_routing::key_input_event(key, modifiers, pressed);
        let decision = self.workspace.route_key(&key_event, &ctx);
        self.apply_key_route_decision(decision)
    }

    fn router_context(&self) -> RouterContext {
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
        ctx
    }

    fn apply_key_route_decision(&mut self, decision: RouteDecision) -> bool {
        match decision {
            RouteDecision::BeginCommandTyping { .. } => self.shell.apply_route_decision(&decision),
            RouteDecision::InvokeOperation {
                command_id,
                pressed: true,
                ..
            } => {
                self.run_command_or_status(&command_id);
                true
            }
            _ => false,
        }
    }

    pub(super) fn handle_gui_event(&mut self, event: &DeclarativeGuiEvent) {
        if self.handle_update_gui_event(event) || self.handle_quick_access_gui_event(event) {
            return;
        }
        match event {
            DeclarativeGuiEvent::ExecuteCommand(id) => self.run_command_or_status(id),
            DeclarativeGuiEvent::SubmitCommandLine(line) => self.submit_repl_line(line),
            DeclarativeGuiEvent::EscapeCommandLine => self.escape_active_interaction(),
            DeclarativeGuiEvent::PropertyPanel(pe) => self.handle_property_panel_event(pe),
            DeclarativeGuiEvent::EditFeature(id) => self.open_feature_or_status(*id),
            _ => {}
        }
    }

    fn handle_quick_access_gui_event(&mut self, event: &DeclarativeGuiEvent) -> bool {
        match event {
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
            _ => return false,
        }
        true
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
        let keep_open = self
            .active_surfacing_panel
            .is_some_and(oblikovati_gui::SurfacingPanelKind::is_diagnostic)
            || self.sketch_panels.active_panel().is_some();
        match self.workspace.repl().active_tool() {
            Some(tool) if !self.shell.property_panel().is_open() => {
                self.shell.open_property_panel(tool.panel_spec());
            }
            None if self.shell.property_panel().is_open() && !keep_open => {
                self.close_surfacing_panel();
            }
            _ => {}
        }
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
        if self.try_cancel_declarative_panel() {
            return;
        }
        let res = self.workspace.escape_command_line();
        self.close_surfacing_panel();
        self.status_message = if res.prompt.is_empty() {
            "Ready".into()
        } else {
            res.prompt
        };
    }

    fn try_cancel_declarative_panel(&mut self) -> bool {
        if self.try_cancel_doc_or_part_panel() {
            return true;
        }
        if self.sketch_panels.active_panel().is_some() {
            let _ = self.cancel_sketch_panel();
            return true;
        }
        self.cancel_sketch3d_panel()
    }

    fn try_cancel_doc_or_part_panel(&mut self) -> bool {
        if self.drawing_canvas.active_panel().is_some() {
            let _ = self.cancel_drawing_panel();
            return true;
        }
        if self.assembly_viewport.active_panel().is_some() {
            let _ = self.cancel_assembly_panel();
            return true;
        }
        if self.part_panel.active_panel().is_some() {
            let _ = self.cancel_part_panel();
            return true;
        }
        false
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

    fn apply_panel_field_change(&mut self, field_id: &str, value: PanelValue) {
        let _ = self
            .shell
            .property_panel_mut()
            .edit_field(field_id, value.clone());
        if self.sketch_panels.active_panel().is_some() {
            self.sync_sketch_panel_field(field_id, &value);
            if self.workspace.repl().active_tool().is_none() {
                return;
            }
        }
        self.forward_repl_field_change(field_id, value);
    }

    fn sync_sketch_panel_field(&mut self, field_id: &str, value: &PanelValue) {
        if let PanelValue::Toggle(vis) = value {
            if field_id == "show_constraints" {
                let _ = self.set_sketch_constraint_glyphs_visible(*vis);
            } else if field_id == "show_dof" {
                let _ = self.set_sketch_dof_glyphs_visible(*vis);
            }
        }
        let formatted = oblikovati_gui::sketch_panels::format_panel_value(value);
        let _ = self.commit_sketch_hud_field(field_id, &formatted);
    }

    fn forward_repl_field_change(&mut self, field_id: &str, value: PanelValue) {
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
        if self.sketch_panels.active_panel().is_some() {
            self.commit_active_sketch_panel(keep_open);
            return;
        }
        match self.workspace.commit_active_tool(keep_open) {
            Ok(msg) => self.on_panel_commit_ok(msg, keep_open),
            Err(err) => self.on_panel_commit_err(err.to_string()),
        }
    }

    fn commit_active_sketch_panel(&mut self, keep_open: bool) {
        let res = if keep_open {
            self.commit_sketch_panel_with_mode(true)
        } else {
            self.commit_sketch_panel()
        };
        match res {
            Ok(_) => {
                if let Err(err) = self.sync_display_from_workspace() {
                    self.status_message = err;
                }
            }
            Err(err) => self.on_panel_commit_err(err),
        }
    }

    fn on_panel_commit_ok(&mut self, msg: String, keep_open: bool) {
        self.status_message = msg;
        if keep_open {
            if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
                self.shell.update_property_panel(spec);
            }
        } else {
            self.close_surfacing_panel();
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn on_panel_commit_err(&mut self, msg: String) {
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
        if matches!(command_id, "Cancel" | "Command.Cancel") {
            self.escape_active_interaction();
            return Ok(true);
        }
        let Some(active) = self.workspace.active_document_id() else {
            return Ok(false);
        };
        self.try_active_doc_command(active, command_id)
    }

    fn try_active_doc_command(
        &mut self,
        active: DocumentId,
        command_id: &str,
    ) -> Result<bool, String> {
        match command_id {
            "Edit.Undo" => self.undo_or_redo_active(active, false, "Undid last edit")?,
            "Edit.Redo" => self.undo_or_redo_active(active, true, "Redid edit")?,
            "File.Save" => {
                self.workspace
                    .save_document(active, &self.version, &mut self.guids)
                    .map_err(|e| e.to_string())?;
                self.status_message = "Saved document".into();
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn undo_or_redo_active(
        &mut self,
        active: DocumentId,
        redo: bool,
        msg: &str,
    ) -> Result<(), String> {
        let res = if redo {
            self.workspace.redo(active)
        } else {
            self.workspace.undo(active)
        };
        res.map_err(|e| e.to_string())?;
        let _ = self.sync_display_from_workspace()?;
        self.status_message = msg.into();
        Ok(())
    }
}
