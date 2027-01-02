// SPDX-License-Identifier: GPL-2.0-only
//! One frame of the engine: read the input, draw the stages, and collect the output.
use super::*;
use crate::accessibility::AccessibleCaptureGuard;
use crate::declarative::frame_stage::{DrawnFrame, FrameStage, FrameStart};
use crate::{GuiFrameActivity, GuiInputCapture};
#[path = "feature_actions.rs"]
pub(super) mod feature_actions;

type ViewScale = ([f32; 2], [u32; 2]);
type Actions = Vec<GuiShellAction>;
type FrameOutputIo = (crate::GuiFrame, GuiInputCapture, GuiFrameActivity);

impl GuiFrameEngine {
    pub(super) fn draw_controls(
        &mut self,
        request: &GuiFrameRequest,
        declarative_ctx: Option<&crate::DeclarativeFrameContext<'_>>,
    ) -> Result<GuiFrameOutput, String> {
        let (start, actions) = self.start_frame(request)?;
        self.sync_spatial_center_point(&request.commands);
        let accessible_capture = crate::accessibility::begin_frame_capture();
        let stage = self.frame_stage(request, actions);
        let drawn = stage.draw(&start, declarative_ctx)?;
        self.record_spatial_center_point(&request.commands, &drawn.actions);
        self.frame_state
            .known_documents
            .clone_from(&request.commands.documents);
        self.known_document_type = request.commands.document_type;
        self.finish_frame(request, accessible_capture, drawn)
    }

    fn record_spatial_center_point(
        &mut self,
        commands: &GuiCommandState,
        actions: &[GuiShellAction],
    ) {
        if commands.active_spatial_sketch.is_some()
            && actions.contains(&GuiShellAction::ToggleCenterPointFormat)
        {
            self.icons.presentation.spatial_center_point =
                !self.icons.presentation.spatial_center_point;
        }
    }

    fn sync_spatial_center_point(&mut self, commands: &GuiCommandState) {
        if commands.active_spatial_sketch != self.frame_state.spatial_sketch {
            self.frame_state.spatial_sketch = commands.active_spatial_sketch;
            self.icons.presentation.spatial_center_point = commands.center_point_format;
        } else if commands.center_point_format != self.frame_state.last_host_center_point {
            self.icons.presentation.spatial_center_point = commands.center_point_format;
        }
        self.frame_state.last_host_center_point = commands.center_point_format;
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
        let actions = self.take_frame_actions(request);
        let start = FrameStart {
            seed_asset_dock,
            keys,
            was_open,
        };
        Ok((start, actions))
    }

    fn take_frame_actions(&mut self, request: &GuiFrameRequest) -> Vec<GuiShellAction> {
        let mut actions = std::mem::take(&mut self.frame_state.requested_actions);
        self.prepare_dock_owners(&request.commands, &mut actions);
        let pointer = workspace_layout::workspace_pointer(&self.context, request);
        crate::widget_abi::prepare_dock_hit_test(pointer);
        actions
    }

    /// Lend each part of the engine to the stages.
    fn frame_stage<'a>(&'a mut self, req: &'a GuiFrameRequest, acts: Actions) -> FrameStage<'a> {
        FrameStage {
            ui: self.context.frame(),
            request: req,
            actions: acts,
            declarative_events: Vec::new(),
            icons: &self.icons.presentation,
            workspace: &mut self.workspace,
            ribbon: &mut self.ribbon,
            surfaces: &mut self.declarative,
            parameters: &mut self.parameter_editor,
            quick_access: &mut self.quick_access,
            command_search: &mut self.command_search,
            orientation: &mut self.orientation,
            panels: &mut self.panels,
            state: &mut self.frame_state,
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
        let prompt = self.panels.document_files.close_prompt_semantics();
        let draws = self.capture_controls(request.extent)?;
        let widgets = collect_frame_widgets(request, accessible_capture, &drawn, scale);
        let input = self.finish_frame_input(request, &drawn)?;
        let mut output =
            self.frame_output((scale, request.extent), (draws, input.0, input.1), drawn);
        output.close_prompt = super::close_prompt_scale::scale_optional(prompt, scale);
        output.accessible_widgets = widgets;
        Ok(output)
    }

    fn finish_frame_input(
        &mut self,
        request: &GuiFrameRequest,
        drawn: &DrawnFrame,
    ) -> Result<(GuiInputCapture, GuiFrameActivity), String> {
        let more = drawn.cancelled_pick || self.workspace_needs_frame(drawn.home_was_active);
        let flags = [drawn.popup_open, drawn.docks_changed, more];
        let over = (
            self.frame_state.dimension_value_editor.over_label,
            false,
            false,
        );
        self.finalize_frame_activity(request, flags, over)
    }

    fn frame_output(&self, v: ViewScale, io: FrameOutputIo, d: DrawnFrame) -> GuiFrameOutput {
        GuiFrameOutput {
            window_action: d.window_action,
            window_controls: d.window_controls,
            close_prompt: None,
            accessible_widgets: Vec::new(),
            accessibility_popup_active: self.frame_state.popup_was_open,
            draws: io.0,
            actions: d.actions,
            declarative_events: d.declarative_events,
            parameter_actions: d.parameter_actions,
            sketch_marks: d.sketch_marks,
            extrude_profile_target: None,
            capture: io.1,
            sketch_double_click: d.sketch_double_click,
            activity: io.2,
            document_area: d.area.framebuffer_region(v.0, v.1),
            window_tiles: self.panels.document_tabs.tiles.output(v.0, v.1),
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
