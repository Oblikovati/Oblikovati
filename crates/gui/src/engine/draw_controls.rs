// SPDX-License-Identifier: GPL-2.0-only
//! One frame of the engine: read the input, draw the stages, and collect the output.
use super::*;
use crate::accessibility::AccessibleCaptureGuard;
use crate::declarative::frame_stage::{DrawnFrame, FrameStage, FrameStart};
use crate::{GuiFrameActivity, GuiInputCapture};
#[path = "feature_actions.rs"]
pub(super) mod feature_actions;

impl GuiFrameEngine {
    pub(super) fn draw_controls(
        &mut self,
        request: &GuiFrameRequest,
        declarative_ctx: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> Result<GuiFrameOutput, String> {
        let (start, actions) = self.start_frame(request)?;
        let accessible_capture = crate::accessibility::begin_frame_capture();
        let stage = self.frame_stage(request, actions);
        let drawn = stage.draw(&start, declarative_ctx)?;
        self.known_documents.clone_from(&request.commands.documents);
        self.known_document_type = request.commands.document_type;
        self.finish_frame(request, accessible_capture, drawn)
    }

    fn start_frame(
        &mut self,
        request: &GuiFrameRequest,
    ) -> Result<(FrameStart, Vec<GuiShellAction>), String> {
        let commands = &request.commands;
        self.parameter_editor
            .synchronize_document(commands.document)?;
        let seed_asset_dock = self.prepare_workspace_frame(commands);
        let keys = self.prepare_control_inputs(request);
        self.sync_tool_visibility(commands);
        let was_open = self.workspace.tool_visibility;
        let mut actions = std::mem::take(&mut self.requested_actions);
        self.prepare_dock_owners(commands, &mut actions);
        crate::widget_abi::prepare_dock_hit_test(workspace_layout::workspace_pointer(
            &self.context,
            request,
        ));
        Ok((
            FrameStart {
                seed_asset_dock,
                keys,
                was_open,
            },
            actions,
        ))
    }

    /// Lend each part of the engine to the stages. The list is long because the parts are.
    fn frame_stage<'a>(
        &'a mut self,
        request: &'a GuiFrameRequest,
        actions: Vec<GuiShellAction>,
    ) -> FrameStage<'a> {
        FrameStage {
            ui: self.context.frame(),
            request,
            actions,
            declarative_events: Vec::new(),
            icons: &self.icons.presentation,
            dock_lifecycle: &mut self.dock_lifecycle,
            workspace: &mut self.workspace,
            files: &mut self.document_files,
            home: &mut self.home,
            ribbon: &mut self.ribbon,
            surfaces: &mut self.declarative,
            parameters: &mut self.parameter_editor,
            theme_editor: &mut self.theme_editor,
            preferences: &mut self.preferences,
            quick_access: &mut self.quick_access,
            command_search: &mut self.command_search,
            plane_selection: &mut self.plane_selection,
            selection_filter: &mut self.selection_filter,
            history: &mut self.history_browser,
            metadata: &mut self.metadata,
            tabs: &mut self.document_tabs,
            workspaces: &mut self.workspaces,
            orientation: &mut self.orientation,
            dimension_editor: &mut self.dimension_value_editor,
            window_frame: &mut self.window_frame_interaction,
            accessible_focus: &mut self.accessible_focus,
            selector_gesture: &mut self.selector_context_gesture,
            extrusion_shortcut: &mut self.pending_extrusion_shortcut,
            popup_was_open: &mut self.popup_was_open,
        }
    }

    /// Render the frame, and read what the host needs from its controls.
    fn finish_frame(
        &mut self,
        request: &GuiFrameRequest,
        accessible_capture: AccessibleCaptureGuard,
        drawn: DrawnFrame,
    ) -> Result<GuiFrameOutput, String> {
        let scale = request.layout_scale();
        let prompt = self.document_files.close_prompt_semantics();
        let draws = self.capture_controls(request.extent)?;
        let widgets = collect_frame_widgets(request, accessible_capture, &drawn, scale);
        let more = drawn.cancelled_pick || self.workspace_needs_frame(drawn.home_was_active);
        let flags = [drawn.popup_open, drawn.docks_changed, more];
        let over = (self.dimension_value_editor.over_label, false, false);
        let input = self.finalize_frame_activity(request, flags, over)?;
        let mut output = self.frame_output(request, (draws, input), drawn);
        output.close_prompt = super::close_prompt_scale::scale_optional(prompt, scale);
        output.accessible_widgets = widgets;
        Ok(output)
    }

    fn frame_output(
        &self,
        request: &GuiFrameRequest,
        (draws, (capture, activity)): (crate::GuiFrame, (GuiInputCapture, GuiFrameActivity)),
        drawn: DrawnFrame,
    ) -> GuiFrameOutput {
        let (scale, extent) = (request.layout_scale(), request.extent);
        GuiFrameOutput {
            window_action: drawn.window_action,
            window_controls: drawn.window_controls,
            close_prompt: None,
            accessible_widgets: Vec::new(),
            accessibility_popup_active: self.popup_was_open,
            draws,
            actions: drawn.actions,
            declarative_events: drawn.declarative_events,
            parameter_actions: drawn.parameter_actions,
            sketch_marks: drawn.sketch_marks,
            extrude_profile_target: None,
            capture,
            sketch_double_click: drawn.sketch_double_click,
            activity,
            document_area: drawn.area.framebuffer_region(scale, extent),
            window_tiles: self.document_tabs.tiles.output(scale, extent),
        }
    }
}

fn collect_frame_widgets(
    request: &GuiFrameRequest,
    accessible_capture: AccessibleCaptureGuard,
    drawn: &DrawnFrame,
    scale: [f32; 2],
) -> Vec<crate::GuiAccessibleWidget> {
    let mut widgets = crate::accessibility::finish_frame_capture(accessible_capture, scale);
    crate::sketch::constraint_glyphs::describe_glyphs(request, &drawn.sketch_marks, &mut widgets);
    widgets
}
