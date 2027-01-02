// SPDX-License-Identifier: GPL-2.0-only
//! The work of each [`GuiShellAction`] on the live workspace (#4308).
//!
//! An action does its work, or the status line says by name that it is not available.

pub(in crate::runtime) mod assembly_menu;
pub(in crate::runtime) mod body_visibility;
mod browser;
pub(in crate::runtime) mod canvases;
mod catalog_dispatch;
pub(in crate::runtime) mod clean_up;
pub(in crate::runtime) mod close_loop;
mod closed_sketch_pick;
pub(in crate::runtime) mod command_names;
pub(super) mod components;
pub(in crate::runtime) mod created_marks;
mod curvature_settings;
mod curve_format;
mod dimension_value;
pub(super) mod documents;
mod drawing_sheets;
mod expand_instances;
pub(in crate::runtime) mod feature_dimensions;
pub(in crate::runtime) mod file_tools;
pub(in crate::runtime) mod layer_tools;
pub(in crate::runtime) mod material_editor;
pub(in crate::runtime) mod model_measure;
pub(in crate::runtime) mod model_state_table;
mod object_clipboard;
mod only_sketch;
mod panels;
mod parameter_files;
pub(super) mod parameters;
mod part_analysis;
pub(in crate::runtime) mod pictures;
pub(in crate::runtime) mod place_component;
mod preferences;
pub(in crate::runtime) mod properties;
mod query_edit;
mod representations;
pub(in crate::runtime) mod requests;
mod scene_delete;
pub(in crate::runtime) mod selection_sets;
pub(in crate::runtime) mod sheet_tools;
pub(in crate::runtime) mod sketch_doctor;
mod sketch_format_rows;
mod sketch_item_menu;
mod sketch_measure;
mod sketch_selection;
pub(in crate::runtime) mod sketch_spline_menu;
pub(in crate::runtime) mod sketch_text;
mod spatial_curve_menu;
mod spatial_curve_style;
pub(in crate::runtime) mod spatial_delete;
mod spatial_dimensions;
pub(in crate::runtime) mod spatial_edit;
mod spatial_mark_menu;
pub(in crate::runtime) mod spatial_marks;
pub(in crate::runtime) mod spatial_pick_cue;
mod spatial_polygon;
mod spatial_relation_plane;
pub(in crate::runtime) mod spatial_relations;
mod spatial_sketches;
mod spline_tension;
pub(in crate::runtime) mod studio_tools;
mod themes;
mod view_commands;
pub(super) use curve_format::CurveFormatSession;
pub(super) use view_commands::CenterOfGravity;

use super::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_TRANSACTION_ABORT, METHOD_TRANSACTION_BEGIN, METHOD_TRANSACTION_END,
    TransactionBeginArgs,
};
use oblikovati_foundation::DocumentSketchId;
use oblikovati_gui::{GuiShellAction, GuiSketchLineStyle, GuiViewCommand};
use oblikovati_workspace::DocumentFiles;
use requests::WireRequest;

impl<F: DocumentFiles> DesktopRuntime<F> {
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
        if let Err(issue) = self.run_action(action) {
            self.status_message = issue;
        }
    }

    /// Commands that are one GUI action, for example `Sketch.Finish` and `Manage.Update`.
    pub(super) fn try_catalog_action(&mut self, command: &str) -> Result<bool, String> {
        match self.resolve_catalog_shell_action(command) {
            None => Ok(false),
            Some(action) if panels::panel_command(&action) == Some(command) => Ok(false),
            Some(GuiShellAction::OpenPreciseInput) if self.active_sketch().is_none() => {
                Err("Precise Input: expected an open sketch; edit a sketch first".into())
            }
            Some(action) if self.steer_sheet(&action) => Ok(true),
            Some(action) if is_gui_only(&action) => {
                self.require_model_view(&action)?;
                self.require_sketch_owner(&action)?;
                self.shell.request_action(action);
                Ok(true)
            }
            Some(action) => self.run_action(&action).map(|()| true),
        }
    }

    fn resolve_catalog_shell_action(&self, command: &str) -> Option<GuiShellAction> {
        let canonical = self
            .workspace
            .catalog()
            .resolve_id_or_alias(command)
            .map_or(command, |desc| desc.id.as_str());
        catalog_dispatch::resolve_shell_action(canonical)
            .or_else(|| catalog_dispatch::resolve_shell_action(command))
    }

    pub(super) fn run_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        let handled = self.try_document_shell_action(action)
            || self.try_view_shell_action(action)
            || self.try_canvas_shell_action(action);
        if handled {
            return Ok(());
        }
        self.run_shell_action(action)
    }

    fn run_shell_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        if let GuiShellAction::RunAddInRow(command) = action {
            self.run_command_or_status(command);
            return Ok(());
        }
        if let Some(command) = panels::panel_command(action) {
            return self.start_command(command);
        }
        let request = self.sketch_visibility_request(action);
        if let Some(request) = request.or_else(|| requests::wire_request(action)) {
            return self.run_request(&request?);
        }
        if let Some(done) = self.try_delegated_shell_action(action) {
            return done;
        }
        self.run_direct_shell_action(action)
    }

    fn try_delegated_shell_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        self.selection_action(action)
            .or_else(|| self.sketch_selection_action(action))
            .or_else(|| self.sketch_window_action(action))
            .or_else(|| self.only_sketch_action(action))
            .or_else(|| self.relation_mark_action(action))
            .or_else(|| self.property_action(action))
            .or_else(|| self.pick_filter_action(action))
            .or_else(|| self.selection_view_action(action))
            .or_else(|| self.preference_action(action))
            .or_else(|| self.theme_action(action))
            .or_else(|| self.picture_action(action))
    }

    /// The windows of the sketch commands.
    fn sketch_window_action(&mut self, action: &GuiShellAction) -> Option<Result<(), String>> {
        self.curvature_settings_action(action)
            .or_else(|| self.sketch_image_action(action))
            .or_else(|| self.sketch_import_action(action))
            .or_else(|| self.curve_format_action(action))
            .or_else(|| self.spatial_curve_style_action(action))
            .or_else(|| self.path_text_action(action))
            .or_else(|| self.spline_tension_action(action))
            .or_else(|| self.sketch_doctor_action(action))
    }

    fn run_direct_shell_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        use GuiShellAction as A;
        match action {
            A::SetSketchLineStyle { .. } | A::SetBlockStyle { .. } => self.set_line_style(action),
            A::BrowserChoice { document, choice } => self.run_browser_choice(*document, choice),
            A::EditSketch { document, sketch } => self.edit_sketch(*document, *sketch),
            A::SetSketchOptions(opts) => self.change_sketch_options(opts),
            A::PickSheet(pick) => self.pick_on_sheet(pick),
            A::OpenSheetMenu(pick) => self.open_sheet_menu(pick),
            A::EditText(edit) => self.edit_text(edit),
            A::AnswerDrawingPrompt(accepted) => self.answer_drawing_prompt(*accepted),
            A::RunCommand(command) => self.start_command(command),
            A::EditDimensionValue(value) => self.edit_and_prompt_dimension(value),
            _ => self.run_misc_shell_action(action),
        }
    }

    fn set_line_style(&mut self, action: &GuiShellAction) -> Result<(), String> {
        use GuiShellAction as A;
        match action {
            A::SetSketchLineStyle {
                document,
                sketch,
                style,
            } => self.set_sketch_line_style(*document, *sketch, style),
            A::SetBlockStyle {
                document,
                block,
                style,
            } => self.set_block_style(*document, block, style),
            other => Err(format!(
                "{other:?}: expected an action that sets a line style"
            )),
        }
    }

    fn run_misc_shell_action(&mut self, action: &GuiShellAction) -> Result<(), String> {
        match action {
            GuiShellAction::CancelModelFile => {
                self.frame.drawing_prompt.chooses_model = false;
                self.frame.chooses_link_source = false;
                Ok(())
            }
            GuiShellAction::PointAtSheet(drawing, at) => self.point_at_sheet(*drawing, *at),
            GuiShellAction::Material(request) => self.material_action(request),
            GuiShellAction::OpenProject(_)
            | GuiShellAction::CreateProject(_)
            | GuiShellAction::SaveProject(_) => self.project_action(action),
            GuiShellAction::ModelStateTable { document, request } => {
                self.model_state_table_action(*document, request)
            }
            _ => self.run_file_action(action),
        }
    }

    fn point_at_sheet(&mut self, drawing: u64, at: [f64; 2]) -> Result<(), String> {
        self.require_active(drawing)?;
        self.frame.sheet_tool.point_at(at);
        Ok(())
    }

    fn edit_and_prompt_dimension(
        &mut self,
        value: &oblikovati_gui::GuiDimensionValue,
    ) -> Result<(), String> {
        let edited = self.edit_dimension_value(value);
        self.frame.dimension_edit_stage = self.dimension_tool_is_active();
        // The editor closed when it sent the value; the user corrects the text there.
        let shown = edited.inspect_err(|cause| self.shell.reject_dimension_edit(value, cause));
        self.prompt_after_refused_size(shown)
    }

    /// One API call that changes the document, made by another part of the window.
    pub(super) fn run_wire_change(
        &mut self,
        method: &'static str,
        args: &impl serde::Serialize,
    ) -> Result<(), String> {
        self.run_request(&WireRequest::new(method, args)?)
    }

    /// Call the API as an add-in does, then show the result.
    pub(in crate::runtime) fn run_request(&mut self, request: &WireRequest) -> Result<(), String> {
        self.request_reply(request)?;
        self.sync_display_from_workspace().map(|_| ())
    }

    /// Several calls that the user sees as one change are one undo step.
    fn run_as_one_step(&mut self, label: &str, requests: &[WireRequest]) -> Result<(), String> {
        self.in_one_step(label, |rt| {
            let mut requests = requests.iter();
            requests.try_for_each(|request| rt.request_reply(request).map(|_| ()))
        })
    }

    /// All changes of `work` are one undo step; a refusal takes them back.
    pub(in crate::runtime) fn in_one_step(
        &mut self,
        label: &str,
        work: impl FnOnce(&mut Self) -> Result<(), String>,
    ) -> Result<(), String> {
        let begin = TransactionBeginArgs {
            label: label.into(),
        };
        self.request_reply(&WireRequest::new(METHOD_TRANSACTION_BEGIN, &begin)?)?;
        let done = work(self);
        let close = match &done {
            Ok(()) => METHOD_TRANSACTION_END,
            Err(_) => METHOD_TRANSACTION_ABORT,
        };
        let closed = self.request_reply(&WireRequest::without_arguments(close));
        self.sync_display_from_workspace()?;
        done.and(closed.map(|_| ()))
    }

    fn set_sketch_line_style(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
        style: &GuiSketchLineStyle,
    ) -> Result<(), String> {
        self.require_active(document)?;
        let requests = requests::line_style_requests(self.sketch_index(sketch)?, style)?;
        self.run_as_one_step("Sketch Line Style", &requests)
    }

    pub(in crate::runtime) fn request_reply(
        &mut self,
        request: &WireRequest,
    ) -> Result<Vec<u8>, String> {
        let method = request.method;
        let mut no_capture = || Err(format!("{method}: a GUI action takes no picture"));
        self.dispatch_wire(method, &request.body, &mut no_capture)
            .map_err(|cause| cause.0)
    }

    /// The API works on the active document. A late action must not change another document.
    pub(in crate::runtime) fn require_active(&self, document: u64) -> Result<(), String> {
        let active = self.workspace.active_document_id().map(|id| id.raw());
        if active == Some(document) {
            return Ok(());
        }
        Err(format!(
            "document {document}: expected the active document, which is {active:?}"
        ))
    }
}

/// Say which action has no implementation in this version.
pub(super) fn unavailable(action: &impl std::fmt::Debug) -> String {
    let text = format!("{action:?}");
    let end = text.find(|c: char| !c.is_alphanumeric());
    let name = &text[..end.unwrap_or(text.len())];
    format!("{name} is not available in this version")
}

/// Actions that the GUI does itself; the host has no work for them.
fn is_gui_only(action: &GuiShellAction) -> bool {
    matches!(
        action,
        GuiShellAction::ShowHome
            | GuiShellAction::OpenIProperties
            | GuiShellAction::OpenHistoryBrowser
            | GuiShellAction::OpenInferenceScope
            | GuiShellAction::OpenPreciseInput
            | GuiShellAction::OpenSelectionFilter
            | GuiShellAction::ChooseSketchPlane
            | GuiShellAction::ChooseSketchPlaneForExtrude
            | GuiShellAction::ViewCommand(
                GuiViewCommand::Prompt(None) | GuiViewCommand::Navigate(_)
            )
    )
}
