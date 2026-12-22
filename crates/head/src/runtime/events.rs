// SPDX-License-Identifier: GPL-2.0-only
//! Event routing, GUI event handling, and interactive tool lifecycle methods on [`DesktopRuntime`].

use super::{DesktopRuntime, input_routing};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_gui::{DeclarativeGuiEvent, GuiInputEvent, PropertyPanelEvent};
use oblikovati_viewport::{ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn route_viewport_events(&mut self, events: &[ViewportEvent]) -> Vec<GuiInputEvent> {
        let mut gui_events = Vec::new();
        for event in events {
            if !self.consume_runtime_viewport_event(event) {
                gui_events.extend(input_routing::viewport_event_to_gui(event));
            }
        }
        gui_events
    }

    fn consume_runtime_viewport_event(&mut self, event: &ViewportEvent) -> bool {
        if let ViewportEvent::Resized(extent) = event {
            self.sync_window_extent(*extent);
            return true;
        }
        if matches!(event, ViewportEvent::CloseRequested) {
            self.handle_close_requested();
            return true;
        }
        self.try_route_key_event(event)
            || self.try_route_navigation_event(event)
            || self.try_route_pointer_event(event)
            || self.try_route_sketch3d_pointer_event(event)
    }

    pub(super) fn handle_close_requested(&mut self) {
        if self.has_unsaved_documents() {
            let msg = "Save changes to open documents before closing";
            self.status_message = msg.to_owned();
            self.workspace.set_status_text(msg);
            self.shell.request_application_close();
            return;
        }
        self.frame.exit_requested = true;
    }

    fn try_route_pointer_event(&mut self, event: &ViewportEvent) -> bool {
        let Some(position) = input_routing::left_button_press_position(event) else {
            return false;
        };
        if self.try_route_pick_click(position)
            || self.try_route_drawing_viewport_click(position)
            || self.try_route_sketch_viewport_click(position)
        {
            return true;
        }
        if self.part_panel.is_active() {
            let _ = self.try_route_part_viewport_click(position);
        }
        false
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

    pub(super) fn handle_gui_event(&mut self, event: &DeclarativeGuiEvent) {
        if self.handle_update_gui_event(event) || self.handle_chrome_gui_event(event) {
            return;
        }
        match event {
            DeclarativeGuiEvent::ExecuteCommand(id) => self.run_command_or_status(id),
            DeclarativeGuiEvent::SubmitCommandLine(line) => drop(self.submit_repl_line(line)),
            DeclarativeGuiEvent::EscapeCommandLine => self.escape_active_interaction(),
            DeclarativeGuiEvent::PropertyPanel(pe) => self.handle_property_panel_event(pe),
            DeclarativeGuiEvent::EditFeature(id) => self.open_feature_or_status(*id),
            _ => {}
        }
    }

    fn handle_chrome_gui_event(&mut self, event: &DeclarativeGuiEvent) -> bool {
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
        let (snap, msg, should_exit) = self.updater.apply_staged(dirty);
        self.shell.set_update_snapshot(snap);
        self.status_message = msg;
        if !dirty && should_exit {
            self.frame.exit_requested = true;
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

    pub(super) fn run_command_or_status(&mut self, id: &str) {
        if let Err(err) = self.start_command(id) {
            self.status_message = err;
        }
    }

    pub(super) fn sync_panel_visibility_from_repl(&mut self) {
        match self.workspace.repl().active_tool() {
            Some(tool)
                if !self.shell.property_panel().is_open()
                    && self.shell.active_shell_panel().is_none() =>
            {
                self.shell.open_property_panel(tool.panel_spec());
            }
            None if self.shell.property_panel().is_open()
                && !self.has_non_repl_declarative_panel() =>
            {
                self.close_surfacing_panel();
            }
            _ => {}
        }
    }

    pub(super) fn has_non_repl_declarative_panel(&self) -> bool {
        self.part_panel.is_active()
            || self.shell.active_shell_panel().is_some()
            || self.sketch_panels.active_panel().is_some()
            || self.drawing_canvas.active_panel().is_some()
            || self.assembly_viewport.active_panel().is_some()
            || self.shell.active_assembly_panel().is_some()
            || self.sketch3d_panels.active_panel().is_some()
            || self.shell.active_sketch3d_panel().is_some()
            || self
                .active_surfacing_panel()
                .is_some_and(oblikovati_gui::SurfacingPanelKind::is_diagnostic)
    }

    pub(super) fn submit_repl_line(&mut self, line: &str) -> CommandLineResult {
        if self.prepare_sketch3d_repl_line(line) {
            return CommandLineResult::default();
        }
        let prev_cmd = self
            .workspace
            .repl()
            .active_tool()
            .map(|t| t.command_id().to_owned());
        let res = self.workspace.submit_command_line(line);
        if self.promote_active_sketch3d_tool(&res.error) {
            return res;
        }
        self.handle_repl_submit_outcome(line, prev_cmd.as_deref(), &res);
        self.sync_panel_after_repl(&res.error);
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
        res
    }

    fn sync_panel_after_repl(&mut self, err_msg: &str) {
        let had_domain = self.has_non_repl_declarative_panel();
        if had_domain && !err_msg.is_empty() {
            return;
        }
        self.dismiss_all_domain_panels(false);
        let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) else {
            self.shell.close_property_panel();
            return;
        };
        if self.shell.property_panel().is_open() && !had_domain {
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

    pub(super) fn escape_active_interaction(&mut self) {
        if self.cancel_viewport_pick() || self.dismiss_active_domain_panel() {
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

    fn dismiss_active_domain_panel(&mut self) -> bool {
        if self.try_cancel_doc_or_part_panel() {
            return true;
        }
        if self.shell.active_shell_panel().is_some()
            || self.shell.peek_cancelled_shell_panel().is_some()
        {
            let _ = self.cancel_shell_panel();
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
        if self.part_panel.is_active() {
            let _ = self.cancel_part_panel();
            return true;
        }
        false
    }
    pub(super) fn handle_property_panel_event(&mut self, event: &PropertyPanelEvent) {
        match event {
            PropertyPanelEvent::FieldChanged { field_id, value } => {
                self.apply_panel_field_change(field_id, value.clone());
            }
            PropertyPanelEvent::SelectorActivated { field_id, .. } => {
                self.activate_panel_selector(field_id);
            }
            PropertyPanelEvent::Ok => self.commit_panel_tool(false),
            PropertyPanelEvent::Apply => self.commit_panel_tool(true),
            PropertyPanelEvent::Cancel => self.escape_active_interaction(),
            PropertyPanelEvent::PresetSelected(_) => {}
        }
    }

    fn activate_panel_selector(&mut self, field_id: &str) {
        let selector = Some(field_id.to_owned());
        self.shell
            .property_panel_mut()
            .set_active_selector(selector);
        let sketch3d_open = self.sketch3d_panels.active_panel().is_some();
        self.frame.sketch3d_selector_explicit = sketch3d_open;
    }

    fn apply_panel_field_change(&mut self, field_id: &str, value: PanelValue) {
        if self.shell.active_shell_panel().is_some() {
            self.edit_shell_panel_field(field_id, value);
            return;
        }
        if self.apply_sliceless_assembly_field_change(field_id, &value)
            || self.apply_sketch3d_field_edit(field_id, value.clone())
        {
            return;
        }
        self.apply_shared_panel_field_change(field_id, value);
    }

    /// Edit the shared property panel, then forward to the sketch panel or the REPL tool.
    fn apply_shared_panel_field_change(&mut self, field_id: &str, value: PanelValue) {
        let _ = self
            .shell
            .property_panel_mut()
            .edit_field(field_id, value.clone());
        let has_sketch = self.sketch_panels.active_panel().is_some();
        if has_sketch {
            self.sync_sketch_panel_field(field_id, &value);
        }
        let local_panel = has_sketch || self.part_panel.is_active();
        if !local_panel || self.workspace.repl().active_tool().is_some() {
            self.forward_repl_field_change(field_id, value);
        }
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
        self.record_field_edit_feedback(res.error, res.prompt);
    }

    pub(super) fn record_field_edit_feedback(&mut self, error: String, prompt: String) {
        if !error.is_empty() {
            self.status_message = error.clone();
            self.shell
                .property_panel_mut()
                .push_diagnostic(Diagnostic::new(Severity::Error, "panel.field", error));
            return;
        }
        if !prompt.is_empty() {
            self.status_message = prompt;
        }
    }

    fn commit_panel_tool(&mut self, keep_open: bool) {
        if self.commit_owned_declarative_panel(keep_open) {
            return;
        }
        let is_sketch_tool = self
            .workspace
            .repl()
            .active_tool()
            .is_some_and(|t| super::prompt_modals::is_sketch_command_id(t.command_id()));
        let result = if self.part_panel.is_active() && self.workspace.repl().active_tool().is_none()
        {
            self.commit_part_panel(keep_open)
        } else {
            self.workspace
                .commit_active_tool(keep_open)
                .map_err(|err| err.to_string())
        };
        match result {
            Ok(msg) => {
                if !is_sketch_tool {
                    self.clear_active_sketch_for_part_feature();
                }
                self.on_panel_commit_ok(msg, keep_open);
            }
            Err(err) => self.on_panel_commit_err(err),
        }
    }

    /// Commit the shell, assembly, sketch, or 3D sketch panel that owns OK/Apply, if one is open.
    fn commit_owned_declarative_panel(&mut self, keep_open: bool) -> bool {
        if self.shell.active_shell_panel().is_some() {
            self.commit_shell_panel(keep_open);
            return true;
        }
        self.commit_viewport_panel(keep_open)
    }

    /// Commit the open assembly, 2D sketch, or 3D sketch viewport panel; `false` when none is
    /// open. Each panel reports its own status and diagnostics, so the returned viewport
    /// action is only a hint for callers that drive the viewport and is not needed here.
    fn commit_viewport_panel(&mut self, keep_open: bool) -> bool {
        if self.assembly_viewport.active_panel().is_some() {
            self.commit_assembly_panel(keep_open);
            return true;
        }
        if self.sketch_panels.active_panel().is_some() {
            self.commit_active_sketch_panel(keep_open);
            return true;
        }
        if self.sketch3d_panels.active_panel().is_some() {
            self.commit_sketch3d_panel(keep_open);
            return true;
        }
        false
    }

    pub(super) fn commit_active_sketch_panel(&mut self, keep_open: bool) {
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

    pub(super) fn on_panel_commit_ok(&mut self, msg: String, keep_open: bool) {
        self.status_message = msg;
        if self.part_panel.is_active() {
            self.clear_active_sketch_for_part_feature();
        }
        if keep_open {
            if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
                self.shell.update_property_panel(spec);
            }
        } else {
            let _ = self.part_panel.cancel();
            self.close_surfacing_panel();
        }
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    pub(super) fn on_panel_commit_err(&mut self, msg: String) {
        self.status_message = msg.clone();
        self.maybe_open_constraint_dialog_for_error(&msg);
        if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
            self.shell.update_property_panel(spec);
        }
        self.shell
            .property_panel_mut()
            .push_diagnostic(Diagnostic::new(Severity::Error, "panel.commit", msg));
    }

    pub(super) fn dispatch_wire_command_line_submit(
        &mut self,
        request: &[u8],
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        let method = oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT;
        let args: oblikovati_api::wire::SubmitCommandLineArgs =
            oblikovati_workspace::decode_wire_arguments(method, request)?;
        let reply = self.submit_repl_line(&args.line);
        self.sync_camera_from_workspace();
        oblikovati_workspace::encode_wire_reply(&reply)
    }
}
