// SPDX-License-Identifier: GPL-2.0-only
//! Event routing, GUI event handling, and interactive tool lifecycle methods on [`DesktopRuntime`].

use super::{DesktopRuntime, input_routing};
use oblikovati_api::types::BASE_ENVIRONMENT;
use oblikovati_command_core::{InteractiveTool, RouteDecision, RouterContext, ToolStepOutcome};
use oblikovati_gui::{DeclarativeGuiEvent, GuiInputEvent, PropertyPanelEvent};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn route_viewport_events(&mut self, events: &[ViewportEvent]) -> Vec<GuiInputEvent> {
        let mut gui_events = Vec::new();
        for event in events {
            if matches!(event, ViewportEvent::CloseRequested) {
                self.exit_requested = true;
                continue;
            }
            if let ViewportEvent::Input(ViewportInput::PhysicalKey {
                key,
                pressed,
                modifiers,
                ..
            }) = event
                && self.route_physical_key(*key, *modifiers, *pressed)
            {
                continue;
            }
            gui_events.extend(input_routing::viewport_event_to_gui(event));
        }
        gui_events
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
            ribbon_keytips_active: false,
            active_tool: None,
            active_environment: BASE_ENVIRONMENT,
        };
        if let Some(tool) = self.active_tool.as_deref() {
            ctx = ctx.with_active_tool(tool);
        }
        let key_event = input_routing::key_input_event(key, modifiers, pressed);
        let decision = self.workspace.route_key(&key_event, &ctx);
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
        match event {
            DeclarativeGuiEvent::ExecuteCommand(id) => {
                if let Err(err) = self.start_command(id) {
                    self.status_message = err;
                }
            }
            DeclarativeGuiEvent::SubmitCommandLine(line) => self.submit_repl_line(line),
            DeclarativeGuiEvent::EscapeCommandLine => self.escape_active_interaction(),
            DeclarativeGuiEvent::PropertyPanel(panel_event) => {
                self.handle_property_panel_event(panel_event);
            }
            DeclarativeGuiEvent::EditFeature(feature_id) => {
                if let Err(err) = self.open_feature_edit(*feature_id) {
                    self.status_message = err;
                }
            }
            DeclarativeGuiEvent::PinToQuickAccess(id) => {
                self.shell.quick_access_mut().pin(id.clone());
            }
            DeclarativeGuiEvent::UnpinFromQuickAccess(id) => {
                self.shell.quick_access_mut().unpin(id);
            }
            DeclarativeGuiEvent::RebindOperation {
                operation_id,
                chord,
            } => {
                if let Err(err) = self.workspace.router_mut().rebind(operation_id, *chord) {
                    self.status_message = err.to_string();
                }
            }
        }
    }

    fn submit_repl_line(&mut self, line: &str) {
        let res = self.workspace.submit_command_line(line);
        if !res.error.is_empty() {
            self.status_message = res.error;
        } else if !res.prompt.is_empty() {
            self.status_message = res.prompt;
        }
        if let Some(tool) = self.workspace.repl().active_tool() {
            self.shell.update_property_panel(tool.panel_spec());
        }
    }

    fn escape_active_interaction(&mut self) {
        let res = self.workspace.escape_command_line();
        if let Some(mut tool) = self.active_tool.take() {
            let outcome = tool.on_escape();
            self.apply_tool_outcome(tool, outcome);
        } else if !res.prompt.is_empty() {
            self.status_message = res.prompt;
        } else {
            self.status_message = "Ready".into();
        }
    }

    fn handle_property_panel_event(&mut self, event: &PropertyPanelEvent) {
        let Some(mut tool) = self.active_tool.take() else {
            if matches!(event, PropertyPanelEvent::Cancel) {
                self.shell.close_property_panel();
            }
            return;
        };
        let outcome = match event {
            PropertyPanelEvent::FieldChanged { field_id, value } => {
                tool.on_panel_edit(field_id, value.clone())
            }
            PropertyPanelEvent::Ok | PropertyPanelEvent::Apply => tool.on_enter(),
            PropertyPanelEvent::Cancel => tool.on_escape(),
            PropertyPanelEvent::SelectorActivated { .. }
            | PropertyPanelEvent::PresetSelected(_) => ToolStepOutcome::Continue {
                prompt: tool.prompt().to_owned(),
                message: None,
            },
        };
        self.apply_tool_outcome(tool, outcome);
    }

    fn apply_tool_outcome(&mut self, tool: Box<dyn InteractiveTool>, outcome: ToolStepOutcome) {
        match outcome {
            ToolStepOutcome::Continue { prompt, .. } => {
                self.status_message = prompt;
                self.shell.update_property_panel(tool.panel_spec());
                self.active_tool = Some(tool);
            }
            ToolStepOutcome::Committed { message } | ToolStepOutcome::Cancelled { message } => {
                self.status_message = message;
                self.shell.close_property_panel();
            }
            ToolStepOutcome::Rejected { reason } => {
                self.status_message = reason;
                self.shell.update_property_panel(tool.panel_spec());
                self.active_tool = Some(tool);
            }
        }
    }

    pub(super) fn try_builtin_workspace_command(
        &mut self,
        command_id: &str,
    ) -> Result<bool, String> {
        let Some(active) = self.workspace.active_document_id() else {
            return Ok(false);
        };
        match command_id {
            "Edit.Undo" => {
                self.workspace.undo(active).map_err(|e| e.to_string())?;
                self.status_message = "Undid last edit".into();
                Ok(true)
            }
            "Edit.Redo" => {
                self.workspace.redo(active).map_err(|e| e.to_string())?;
                self.status_message = "Redid edit".into();
                Ok(true)
            }
            "File.Save" => {
                self.workspace
                    .save_document(active, &self.version, &mut self.guids)
                    .map_err(|e| e.to_string())?;
                self.status_message = "Saved document".into();
                Ok(true)
            }
            "Cancel" | "Command.Cancel" => {
                self.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
                Ok(true)
            }
            _ => Ok(false),
        }
    }
}
