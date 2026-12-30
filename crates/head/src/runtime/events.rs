// SPDX-License-Identifier: GPL-2.0-only
//! Event routing, GUI event handling, and interactive tool lifecycle methods on [`DesktopRuntime`].

use super::{DesktopRuntime, input_routing};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::{Keymap, PanelValue};
use oblikovati_foundation::{Diagnostic, Severity};
use oblikovati_gui::{DeclarativeGuiEvent, GuiInputEvent, PropertyPanelEvent};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn route_viewport_events(&mut self, events: &[ViewportEvent]) -> Vec<GuiInputEvent> {
        let mut gui_events = Vec::new();
        for event in events {
            if !self.consume_runtime_viewport_event(event) {
                gui_events.extend(input_routing::viewport_event_to_gui(event));
            }
        }
        self.follow_free_move();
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
        if matches!(event, ViewportEvent::Focus(false)) {
            self.end_held_view_command();
        }
        self.try_route_key_event(event)
            || self.try_route_gizmo_event(event)
            || self.try_route_free_move_event(event)
            || self.try_route_navigation_event(event)
            || self.try_route_pointer_event(event)
            || self.try_route_spatial_click(event)
    }

    fn try_route_spatial_click(&mut self, event: &ViewportEvent) -> bool {
        self.try_route_relation_click(event)
            || self.try_route_spatial_edit_click(event)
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

    pub(super) fn try_route_pointer_event(&mut self, event: &ViewportEvent) -> bool {
        self.track_pointer_motion_and_releases(event);
        let Some(position) = input_routing::left_button_press_position(event) else {
            return false;
        };
        self.note_text_press(position);
        let is_taken = self.try_route_pick_click(position)
            || self.try_pick_base_plane(position)
            || self.try_pick_primitive_plane(position)
            || self.try_route_sketch_click(position, input_routing::extends_selection(event))
            || self.try_route_dimension_click(position)
            || self.try_route_panel_click(position);
        if is_taken {
            self.shell.note_view_press();
        }
        is_taken
    }

    fn track_pointer_motion_and_releases(&mut self, event: &ViewportEvent) {
        if let ViewportEvent::Input(ViewportInput::Motion { position, .. }) = event {
            self.note_cursor(*position);
            self.frame.marks.entity_first = self.entity_has_priority(*position);
            self.drag_sketch_label(*position);
        }
        if let Some(position) = input_routing::right_button_press_position(event) {
            self.frame.viewport_menu.pressed_at = Some(position);
        }
        self.handle_pointer_release(event);
    }

    fn handle_pointer_release(&mut self, event: &ViewportEvent) {
        match input_routing::released_button(event) {
            Some((ViewportButton::Left, position)) => {
                self.release_sketch_label(position);
                self.release_sketch_entity(position);
                self.release_sketch_window(position);
                self.release_last_corner(position);
            }
            Some((ViewportButton::Right, position)) => {
                let pressed = self.frame.viewport_menu.pressed_at.take();
                self.open_sketch_menu(pressed.unwrap_or(position));
            }
            _ => {}
        }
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
            DeclarativeGuiEvent::AddInPanel(answer) => self.answer_addin_panel(answer),
            _ => {}
        }
    }

    fn handle_chrome_gui_event(&mut self, event: &DeclarativeGuiEvent) -> bool {
        match event {
            DeclarativeGuiEvent::PinToQuickAccess(id) => {
                self.shell.pin_quick_access_command(id);
            }
            DeclarativeGuiEvent::UnpinFromQuickAccess(id) => {
                self.shell.unpin_quick_access_command(id);
            }
            DeclarativeGuiEvent::RebindOperation {
                operation_id,
                chord,
            } => self.rebind_or_status(operation_id, *chord),
            _ => return false,
        }
        true
    }

    fn open_feature_or_status(&mut self, feature_id: oblikovati_foundation::FeatureId) {
        if self.try_edit_analysis_browser_item(feature_id.raw()) {
            return;
        }
        if let Err(err) = self.open_feature_edit(feature_id) {
            self.status_message = err;
        }
    }

    fn rebind_or_status(
        &mut self,
        operation_id: &str,
        chord: Option<oblikovati_command_core::ShortcutChord>,
    ) {
        let action = Keymap::action_of(operation_id);
        let chord = chord.map_or_else(String::new, |chord| chord.to_string());
        let changed = self
            .workspace
            .change_keymap(|keymap| keymap.set_chord(action, &chord));
        if let Err(err) = changed {
            self.status_message = err;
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
                    && self.shell.active_shell_panel().is_none()
                    && self.frame.constraint_dialog.is_none() =>
            {
                let spec = tool.panel_spec();
                self.open_tool_panel(spec);
            }
            None if self.shell.property_panel().is_open()
                && !self.has_non_repl_declarative_panel() =>
            {
                self.shell.close_property_panel();
            }
            _ => {}
        }
    }

    pub(super) fn has_non_repl_declarative_panel(&self) -> bool {
        self.part_panel.is_active()
            || self.shell.active_shell_panel().is_some()
            || self.drawing_canvas.active_panel().is_some()
            || self.assembly_viewport.active_panel().is_some()
            || self.shell.active_assembly_panel().is_some()
            || self.sketch3d_panels.active_panel().is_some()
            || self.shell.active_sketch3d_panel().is_some()
            || self.is_head_owned_contextual_panel()
    }

    pub(super) fn submit_expanded_line(&mut self, line: &str) -> CommandLineResult {
        if self.prepare_sketch3d_repl_line(line) {
            return CommandLineResult::default();
        }
        if let Some(reply) = self.try_command_word(line) {
            return reply;
        }
        let prev = self
            .workspace
            .repl()
            .active_tool()
            .map(|t| t.command_id().to_owned());
        let res = self.workspace.submit_command_line(line);
        if !self.promote_active_sketch3d_tool(&res.error) {
            self.finish_repl_submit(line, prev.as_deref(), &res);
        }
        res
    }

    fn finish_repl_submit(&mut self, line: &str, prev_cmd: Option<&str>, res: &CommandLineResult) {
        self.handle_repl_submit_outcome(line, prev_cmd, res);
        self.sync_panel_after_repl(&res.error);
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn sync_panel_after_repl(&mut self, err_msg: &str) {
        let had_domain = self.has_non_repl_declarative_panel();
        if had_domain && !err_msg.is_empty() {
            return;
        }
        self.dismiss_all_domain_panels(false);
        let Some(spec) = self.active_tool_panel_spec() else {
            self.shell.close_property_panel();
            return;
        };
        if self.shell.property_panel().is_open() && !had_domain {
            self.shell.update_property_panel(spec);
        } else {
            self.open_tool_panel(spec);
        }
        if !err_msg.is_empty() {
            let diag = Diagnostic::new(Severity::Error, "repl.rejected", err_msg);
            self.shell.property_panel_mut().push_diagnostic(diag);
        }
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
            PropertyPanelEvent::Confirm => self.confirm_panel_tool(),
            PropertyPanelEvent::Apply => self.commit_panel_tool(true),
            PropertyPanelEvent::Cancel => self.escape_active_interaction(),
            PropertyPanelEvent::OpenParameters => self.run_command_or_status("Manage.Parameters"),
            PropertyPanelEvent::QuantityTool { field_id, tool } => {
                self.start_quantity_tool(field_id, *tool);
            }
            PropertyPanelEvent::Preset(action) => self.apply_preset_action(action),
            PropertyPanelEvent::SelectorStyle { .. } => {}
        }
    }

    fn activate_panel_selector(&mut self, field_id: &str) {
        self.end_dimension_pick();
        let selector = Some(field_id.to_owned());
        self.shell
            .property_panel_mut()
            .set_active_selector(selector);
        let sketch3d_open = self.sketch3d_panels.active_panel().is_some();
        self.frame.sketch3d_selector_explicit = sketch3d_open;
        self.hold_view_for(field_id);
    }

    pub(super) fn apply_panel_field_change(&mut self, field_id: &str, value: PanelValue) {
        if self.shell.active_shell_panel().is_some() {
            self.edit_shell_panel_field(field_id, value);
            return;
        }
        if self.press_sketch_tool_button(field_id, &value)
            || self.browse_for_model(field_id)
            || self.press_table_button(field_id)
            || self.edit_label_text(field_id)
            || self.apply_sliceless_assembly_field_change(field_id, &value)
            || self.apply_sketch3d_field_edit(field_id, value.clone())
        {
            return;
        }
        self.keep_editor_choice(field_id, &value);
        self.apply_shared_panel_field_change(field_id, value);
    }

    /// Edit the shared property panel, then forward to the REPL tool.
    fn apply_shared_panel_field_change(&mut self, field_id: &str, value: PanelValue) {
        let _ = self
            .shell
            .property_panel_mut()
            .edit_field(field_id, value.clone());
        if self.is_head_owned_contextual_panel() {
            self.on_head_contextual_panel_field_changed(field_id, &value);
            return;
        }
        let local_panel = self.part_panel.is_active();
        if !local_panel || self.workspace.repl().active_tool().is_some() {
            self.forward_repl_field_change(field_id, value);
            self.follow_chain_toggles(field_id);
        }
    }

    pub(super) fn forward_repl_field_change(&mut self, field_id: &str, value: PanelValue) {
        let res = self
            .workspace
            .edit_active_tool_field(field_id, value.clone());
        self.follow_view_projection(field_id, &value);
        self.follow_transform_tool();
        self.keep_polygon_settings();
        if let Some(spec) = self.active_tool_panel_spec() {
            self.shell.update_property_panel(spec);
        }
        let refused = !res.error.is_empty();
        self.record_field_edit_feedback(res.error, res.prompt);
        if !refused {
            self.show_missing_click();
        }
    }

    pub(super) fn record_field_edit_feedback(&mut self, error: String, prompt: String) {
        if !error.is_empty() {
            let shown = if error.contains("minimum member size must be positive") {
                format!("{error} (0 mm)")
            } else {
                error
            };
            self.status_message = shown.clone();
            self.shell
                .property_panel_mut()
                .push_diagnostic(Diagnostic::new(Severity::Error, "panel.field", shown));
            return;
        }
        if !prompt.is_empty() {
            self.status_message = prompt;
        }
    }

    pub(super) fn commit_panel_tool(&mut self, keep_open: bool) {
        if self.commit_owned_declarative_panel(keep_open)
            || self.ask_for_sheet_location()
            || self.ask_about_dependent_views()
        {
            return;
        }
        let is_sketch = self.is_active_repl_sketch_tool();
        let used = self.new_feature_settings();
        match self.commit_open_tool(keep_open) {
            Ok(msg) => self.finish_panel_commit_ok(is_sketch, used, msg, keep_open),
            Err(err) => self.on_panel_commit_err(err),
        }
    }

    fn finish_panel_commit_ok(
        &mut self,
        is_sketch: bool,
        used: Option<(String, oblikovati_gui::panel_presets::PanelSettings)>,
        msg: String,
        keep_open: bool,
    ) {
        self.note_used_settings(used);
        if !is_sketch {
            self.clear_active_sketch_for_part_feature();
        }
        self.on_panel_commit_ok(msg, keep_open);
        self.continue_dimensions();
    }

    fn is_active_repl_sketch_tool(&self) -> bool {
        self.workspace
            .repl()
            .active_tool()
            .is_some_and(|t| super::prompt_modals::is_sketch_command_id(t.command_id()))
    }

    fn commit_open_tool(&mut self, keep_open: bool) -> Result<String, String> {
        if self.part_panel.is_active() && self.workspace.repl().active_tool().is_none() {
            return self.commit_part_panel(keep_open);
        }
        let committed = self.workspace.commit_active_tool(keep_open);
        committed.map_err(|err| err.to_string())
    }

    /// Commit the shell, assembly, sketch, or 3D sketch panel that owns OK/Apply, if one is open.
    fn commit_owned_declarative_panel(&mut self, keep_open: bool) -> bool {
        if self.shell.active_shell_panel().is_some() {
            self.commit_shell_panel(keep_open);
            return true;
        }
        if self.commit_head_owned_contextual_panel(keep_open) {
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
        if self.active_sketch_tool().is_some() {
            self.finish_sketch_tool(keep_open);
            return true;
        }
        if self.sketch3d_panels.active_panel().is_some() {
            self.commit_sketch3d_panel(keep_open);
            return true;
        }
        false
    }

    pub(super) fn on_panel_commit_ok(&mut self, msg: String, keep_open: bool) {
        self.status_message = msg;
        if self.part_panel.is_active() {
            self.clear_active_sketch_for_part_feature();
        }
        self.sync_panel_after_commit(keep_open);
        if let Err(err) = self.sync_display_from_workspace() {
            self.status_message = err;
        }
    }

    fn sync_panel_after_commit(&mut self, keep_open: bool) {
        if let Some(mut spec) = self.active_tool_panel_spec() {
            if keep_open {
                spec.actions.cancel_label = "Done";
            }
            self.shell.update_property_panel(spec);
        } else {
            let _ = self.part_panel.cancel();
            let _ = self.drawing_canvas.cancel();
            self.shell.close_property_panel();
        }
    }

    pub(super) fn on_panel_commit_err(&mut self, msg: String) {
        self.status_message = msg.clone();
        self.maybe_open_constraint_dialog_for_error(&msg);
        if self.frame.constraint_dialog.is_some() {
            return;
        }
        // The command line tool of a 3D sketch command has no selection fields, but its panel does.
        let has_own_panel = self.sketch3d_panels.active_panel().is_some();
        if !has_own_panel && let Some(spec) = self.active_tool_panel_spec() {
            self.shell.update_property_panel(spec);
        }
        self.shell
            .property_panel_mut()
            .push_diagnostic(Diagnostic::new(Severity::Error, "panel.commit", msg));
    }
}

/// The events of the next frame; a button or a wheel turn that follows a pointer move waits for one frame more.
///
/// Dear ImGui refuses the press on a tab while the pointer was above another control in the frame
/// before. A slow frame receives the move and the press together, and the click was lost (#4308).
/// The wheel waits too: the panel that the pointer left would take it until the next frame.
/// A release waits, because a window that the user drags would lose the last part of the move.
///
/// Example: `take_frame_events(&mut pending)` with a move and a press leaves the press in `pending`.
pub(super) fn take_frame_events(pending: &mut Vec<ViewportEvent>) -> Vec<ViewportEvent> {
    let mut moved = false;
    let next_after_move = pending.iter().position(|event| match event {
        ViewportEvent::Input(ViewportInput::Motion { .. }) => {
            moved = true;
            false
        }
        ViewportEvent::Input(ViewportInput::Button { .. } | ViewportInput::Wheel { .. }) => moved,
        _ => false,
    });
    let later = next_after_move.map(|index| pending.split_off(index));
    std::mem::replace(pending, later.unwrap_or_default())
}
