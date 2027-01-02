// SPDX-License-Identifier: GPL-2.0-only
//! Shell built-in commands handled by [`DesktopRuntime`] before the workspace command catalog:
//! Software Update, Home view, Cancel, and active-document Undo, Redo, and Save (#4304).

use super::{DesktopRuntime, shell_actions::command_names};
use oblikovati_api::wire::CloseDocumentArgs;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, GuiShellAction, PropertyPanelEvent};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn open_software_update_modal(&mut self) {
        let dirty = self.has_unsaved_documents();
        self.shell.set_update_snapshot(self.updater.snapshot(dirty));
        self.shell.software_update_mut().set_open(true);
        self.status_message = "Software Update".into();
    }

    pub(super) fn try_builtin_workspace_command(
        &mut self,
        command_id: &str,
    ) -> Result<bool, String> {
        if self.try_ui_builtin_command(command_id)
            || self.try_sketch_and_view_builtin(command_id)?
            || self.try_assembly_builtin(command_id)?
        {
            return Ok(true);
        }
        self.try_active_document_builtin_command(command_id)
    }

    fn try_ui_builtin_command(&mut self, command_id: &str) -> bool {
        match command_id {
            "Help.CheckForUpdates" => self.open_software_update_modal(),
            "File.New" => self.open_new_document_modal(),
            // `Tool.Cancel` is the ID that `KeyboardRouter` binds to Escape.
            "Cancel" | "Command.Cancel" | "Tool.Cancel" => {
                if !self.is_in_equation_field() && !self.keeps_panel_open_on_escape() {
                    self.escape_active_interaction();
                }
            }
            "Tools.CommandBar" | "View.CommandWindow" => self.toggle_builtin_command_window(),
            "Tools.ApplyApplicationOptions" => return self.shell.press_apply_of_options(),
            "Manage.Parameters" => self.open_parameters_panel(),
            "Tools.AppearanceBrowser" => {
                self.appearance_action(&oblikovati_gui::GuiAppearanceAction::OpenBrowser);
            }
            _ => return false,
        }
        true
    }

    fn toggle_builtin_command_window(&mut self) {
        let window = self.shell.command_window_mut();
        window.set_open(!window.is_open());
    }

    fn open_parameters_panel(&mut self) {
        self.shell.set_parameters_open(true);
        self.status_message = "Parameters".into();
    }

    fn open_new_document_modal(&mut self) {
        self.shell.request_new();
        self.status_message = "New document".into();
    }

    fn try_sketch_and_view_builtin(&mut self, command_id: &str) -> Result<bool, String> {
        Ok(self.try_view_command(command_id)
            || self.try_display_mode_command(command_id)
            || self.try_visibility_command(command_id)?
            || self.try_sketch_builtin(command_id)?
            || self.try_line_menu_command(command_id)
            || self.try_open_priority_menu(command_id)?
            || self.try_return_command(command_id)?
            || self.try_start_measure(command_id)?
            || self.try_subdiv_check(command_id)?
            || self.try_start_spatial_relation(command_id)?
            || self.try_start_spatial_edit(command_id)?
            || self.try_spatial_marks_command(command_id)?
            || self.try_selection_command(command_id)?
            || self.try_select_tangencies(command_id)?
            || self.try_freeform_command(command_id)
            || self.try_analysis_command(command_id))
    }

    fn try_sketch_builtin(&mut self, command_id: &str) -> Result<bool, String> {
        Ok(self.try_toggle_sketch_marks(command_id)?
            || self.try_toggle_dimension_edit(command_id)?
            || self.try_sketch_projection_command(command_id)?
            || self.try_sketch_spline_command(command_id)?
            || self.try_sketch_image_command(command_id)?
            || self.try_sketch_import_command(command_id)?
            || self.try_curve_format_command(command_id)?
            || self.try_path_text_command(command_id)?)
    }

    fn try_assembly_builtin(&mut self, command_id: &str) -> Result<bool, String> {
        Ok(self.try_component_creation_command(command_id)?
            || self.try_relationship_command(command_id)?
            || self.try_pattern_command(command_id)?
            || self.try_copy_command(command_id)?
            || self.try_simplify_command(command_id)?
            || self.try_bill_command(command_id)?
            || self.try_free_move_command(command_id)?
            || self.try_place_command(command_id)?)
    }

    /// Open a panel with one choice made, for example a constraint of the type "Flush".
    pub(super) fn try_open_panel_choice(&mut self, command_id: &str) -> Result<bool, String> {
        let Some((panel, field, choice)) = command_names::panel_choice(command_id) else {
            return Ok(false);
        };
        let opened = self.try_open_declarative_panel(panel)? || self.try_start_repl_tool(panel);
        self.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
            PropertyPanelEvent::FieldChanged {
                field_id: field.into(),
                value: PanelValue::Choice(choice.into()),
            },
        ));
        Ok(opened)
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
            "Edit.Undo" => self.builtin_undo(),
            "Edit.Redo" => self.builtin_redo(),
            "File.Save" => self.save_or_prompt_save_as(active).map(|()| true),
            "View.Close" => {
                let (id, force) = (active.raw(), false);
                self.handle_shell_action(&GuiShellAction::CloseDocument(CloseDocumentArgs {
                    id,
                    force,
                }));
                Ok(true)
            }
            _ => self.try_sheet_command(command_id),
        }
    }
}
