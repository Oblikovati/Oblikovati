// SPDX-License-Identifier: GPL-2.0-only
//! `DesktopRuntime` connects `Workspace`, `GuiFrameEngine`, `KeyboardRouter`, the active tool or
//! panel, the scene upload, `AccessKit`, and `DisplayHost`, with no kernel dependency.

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_legacy;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_nodes;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_ui;
mod accessors;
mod addin_panels;
mod appearance_windows;
mod application_options;
mod assembly_feature_panels;
mod assembly_panels;
mod assembly_panels_commit;
mod assembly_panels_helpers;
mod assembly_simplify;
mod bill_window;
mod builtin_commands;
mod client_graphics;
mod command_start;
mod command_words;
mod component_copies;
mod component_creation;
mod component_pattern;
mod component_placement;
mod component_properties;
mod curve_overlay;
mod deferred_drawings;
mod desktop_open;
pub mod display_host;
mod document_camera;
mod document_loading;
mod document_projection;
mod document_settings;
mod drawing_canvas;
mod drawing_prompts;
mod gizmos;
pub use drawing_canvas::DrawingViewEditTarget;
mod analysis_commands;
mod analysis_specs;
mod analysis_study;
mod dimension_pick;
mod dimension_placement;
mod dimension_properties;
mod document_windows;
mod edge_groups;
mod edited_sketch;
mod escape;
mod events;
mod express_producer;
mod feature_preview;
mod frame_state;
mod free_move;
mod freeform_commands;
mod freeform_interaction;
mod freeform_specs;
mod gui_documents;
mod guid_source;
pub mod in_place_edit;
mod input_routing;
mod key_routing;
mod line_menu;
mod live_clipping;
#[cfg(target_os = "macos")]
pub(crate) mod macos_accessibility;
mod marking_menu;
mod model_selection;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub mod native_loop;
mod navigation;
mod object_looks;
mod origin_items;
mod panel_dispatch;
mod panel_parameters;
mod panel_presets;
mod parameter_projection;
mod part_panel_picks;
mod part_panels;
mod pick_filter;
mod placement_guides;
mod point_clouds;
mod pointed_component;
mod precise_triad;
mod project_files;
mod prompt_modals;
mod prompt_preferences;
mod recent_documents;
mod relationships;
pub mod scene_upload;
mod script_run;
mod section_view_modals;
mod section_view_picking;
mod selected_item_menu;
mod selection_presentation;
pub(crate) mod shell_actions;
mod shell_panel_apply;
mod shell_panel_apply_assets;
mod shell_panels;
mod shown_sheets;
mod sketch3d_dimension_commit;
mod sketch3d_line_helpers;
mod sketch3d_panels;
mod sketch3d_panels_commit;
mod sketch3d_panels_helpers;
mod sketch3d_picks;
mod sketch_annotations;
mod sketch_dimension_menu;
mod sketch_grid;
mod sketch_marks;
mod sketch_menu;
mod sketch_move_modals;
mod sketch_move_question;
mod sketch_overlay;
mod sketch_pick_cue;
mod sketch_preview;
mod sketch_tool_input;
mod sketch_transform_pages;
mod sketch_transform_session;
mod sketch_typed_sizes;
mod sketch_window;
mod spline_notice;
mod surface_shading;
mod template_catalog;
mod templates;
#[cfg(test)]
pub(crate) mod test_updater_fakes;
#[cfg(test)]
mod tests;
mod theme_files;
mod update_events;
pub mod updater_bridge;
mod updater_wire;
pub(crate) mod view_look;
mod view_mirror;
pub(crate) mod view_upload;
mod viewport_pick;
mod window_state;
mod window_tiles;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub mod wire_server;
mod work_overlay;

pub use display_host::{DISPLAY_WIRE_METHODS, DisplayHost, DisplaySurface};
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use native_loop::{run_desktop_documents, run_desktop_documents_with_automation};
pub use updater_bridge::RuntimeUpdater;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use wire_server::run_wire_stdio;

use frame_state::RuntimeFrameState;
use guid_source::DesktopGuidSource;
use oblikovati_api::types::{
    ASSEMBLY_RIBBON, DRAWING_RIBBON, PART_RIBBON, PRESENTATION_RIBBON, RibbonKey, ZERO_DOC_RIBBON,
};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{DeclarativeFrameContext, GuiFrameEngine, GuiFrameOutput};
use oblikovati_viewport::{ViewportCamera, ViewportCapture, ViewportScene};
use oblikovati_workspace::{DocumentFiles, Workspace};

/// Live `Workspace`-backed desktop runtime powering the `oblikovati` binary.
pub struct DesktopRuntime<F: DocumentFiles> {
    workspace: Workspace<F>,
    guids: DesktopGuidSource,
    version: String,
    shell: GuiFrameEngine,
    current_scene: ViewportScene,
    current_camera: ViewportCamera,
    status_message: String,
    updater: RuntimeUpdater,
    assembly_viewport: oblikovati_gui::AssemblyViewportInteraction,
    drawing_canvas: oblikovati_gui::DrawingCanvasInteraction,
    part_panel: oblikovati_gui::PartPanelInteraction,
    sketch3d_panels: oblikovati_gui::Sketch3DPanelInteraction,
    frame: RuntimeFrameState,
    producer_digest: express_producer::SharedProducerDigest,
    script_engine: script_run::ScriptEngine,
}

type RuntimeCore<F> = (
    Workspace<F>,
    String,
    RuntimeUpdater,
    GuiFrameEngine,
    express_producer::SharedProducerDigest,
);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Construct a fresh [`DesktopRuntime`] over `files` and application `version`.
    ///
    /// # Example
    /// ```no_run
    /// let _rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// ```
    pub fn new(files: F, version: impl Into<String>) -> Result<Self, String> {
        let mut workspace = Workspace::new(files);
        workspace.set_guid_source(DesktopGuidSource { counter: 1 << 32 });
        let producer_digest = express_producer::attach_producer_digest(&mut workspace);
        let version = version.into();
        let updater = RuntimeUpdater::for_runtime(&version);
        let mut shell = GuiFrameEngine::new()?;
        shell.set_update_snapshot(updater.snapshot(false));
        Ok(Self::from_parts((
            workspace,
            version,
            updater,
            shell,
            producer_digest,
        )))
    }

    fn from_parts(core: RuntimeCore<F>) -> Self {
        let (workspace, version, updater, shell, producer_digest) = core;
        Self {
            current_camera: scene_upload::build_viewport_camera(workspace.camera()),
            status_message: workspace.startup_status(),
            workspace,
            guids: DesktopGuidSource::default(),
            version,
            shell,
            current_scene: scene_upload::empty_viewport_scene(),
            updater,
            assembly_viewport: Default::default(),
            drawing_canvas: Default::default(),
            part_panel: Default::default(),
            sketch3d_panels: Default::default(),
            frame: RuntimeFrameState::from_env(),
            producer_digest,
            script_engine: script_run::own_engine(),
        }
    }

    /// Synchronize cached `ViewportScene`, `ViewportCamera`, and Model Browser outline from `Workspace`.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.sync_display_from_workspace();
    /// ```
    pub fn sync_display_from_workspace(&mut self) -> Result<bool, String> {
        self.sync_camera_from_workspace();
        self.follow_sketch_environment();
        let clip_revision = self.workspace.live_clipping().1;
        let stamp = self
            .workspace
            .active_document()
            .map(|doc| (doc.id(), doc.generation(), clip_revision));
        if stamp == self.frame.last_scene_stamp {
            self.follow_opened_marks();
            return Ok(false);
        }
        self.frame.last_scene_stamp = stamp;
        let snapshot = self
            .workspace
            .active_display_snapshot()
            .map_err(|e| e.to_string())?;
        self.apply_display_snapshot(snapshot);
        Ok(true)
    }

    /// Execute one complete desktop frame step (input routing -> workspace sync -> `GuiFrameEngine` -> events).
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.step_frame([1280, 800], [1.0, 1.0], 0.016);
    /// ```
    pub fn step_frame(
        &mut self,
        extent: [u32; 2],
        framebuffer_scale: [f32; 2],
        delta_seconds: f32,
    ) -> Result<GuiFrameOutput, String> {
        self.open_shown_file();
        self.sync_window_extent(extent);
        self.poll_background_update_check();
        let gui_events = self.prepare_frame_inputs()?;
        let loads = self.loading_file().is_some();
        let mut output =
            self.render_shell_frame((extent, framebuffer_scale, delta_seconds), &gui_events)?;
        self.apply_frame_output(&output);
        self.persist_selected_template();
        self.finish_frame(loads, delta_seconds, &mut output);
        Ok(output)
    }

    fn prepare_frame_inputs(&mut self) -> Result<Vec<oblikovati_gui::GuiInputEvent>, String> {
        let raw_events = events::take_frame_events(&mut self.frame.pending_events);
        let raw_events = self.take_sketch_text_presses(raw_events);
        let gui_events = self.route_viewport_events(&raw_events);
        self.sync_panel_visibility_from_repl();
        self.note_option_input(&raw_events);
        self.sync_display_options();
        self.note_open_files();
        let _ = self.sync_display_from_workspace()?;
        self.offer_panel_parameters();
        self.refresh_feature_preview()?;
        self.refresh_sketch_preview();
        Ok(gui_events)
    }

    fn poll_background_update_check(&mut self) {
        if let Some((snap, detail)) = self
            .updater
            .poll_background_check(self.has_unsaved_documents())
        {
            self.shell.set_update_snapshot(snap);
            self.status_message = detail;
        }
    }

    fn render_shell_frame(
        &mut self,
        frame: ([u32; 2], [f32; 2], f32),
        gui_events: &[oblikovati_gui::GuiInputEvent],
    ) -> Result<GuiFrameOutput, String> {
        let (ribbon_key, doc_title) = self.active_ribbon_and_title();
        self.refresh_shell_views();
        let commands = self.build_frame_commands();
        let ctx = frame_context(
            &doc_title,
            &ribbon_key,
            &self.workspace,
            &self.frame.browser_rows,
        );
        let status = Some(self.status_message.as_str());
        self.shell
            .frame_with_declarative_commands(frame, gui_events, status, &ctx, commands)
    }

    fn refresh_shell_views(&mut self) {
        self.refresh_document_projection();
        self.refresh_appearance_windows();
        self.refresh_material_editor();
        self.refresh_template_catalog();
        self.refresh_shown_sheets();
        self.refresh_theme();
        self.refresh_parameter_editor();
        self.refresh_selected_outlines();
        self.refresh_pointed_component();
        self.refresh_addin_panels();
        self.place_mini_toolbars();
        self.refresh_viewport_legends();
    }

    fn active_ribbon_and_title(&self) -> (RibbonKey, String) {
        let active = self.workspace.active_document();
        let ribbon_key = active_ribbon_key(active.map(|d| d.kind()));
        let title = active
            .map(|d| d.display_name().to_owned())
            .unwrap_or_else(|| "Home".into());
        (ribbon_key, title)
    }

    fn apply_frame_output(&mut self, output: &GuiFrameOutput) {
        self.record_frame_capture_state(output);
        self.dispatch_frame_output_events(output);
        self.sync_display_options();
        self.save_changed_options();
        self.workspace.set_status_text(&self.status_message);
    }

    fn record_frame_capture_state(&mut self, output: &GuiFrameOutput) {
        self.frame.want_text_input = output.capture.text;
        self.frame.popup_open = output.capture.popup;
        self.frame.browser_has_arrows = output.capture.arrows;
        self.frame.navigation.gui_has_pointer = output.capture.pointer;
        self.follow_window_tiles(output);
        self.frame.navigation.document_area = output.document_area;
        self.frame
            .accessible_widgets
            .clone_from(&output.accessible_widgets);
        self.frame.marks.shown.clone_from(&output.sketch_marks);
        self.frame.close_prompt.clone_from(&output.close_prompt);
        self.frame.frames_rendered = self.frame.frames_rendered.saturating_add(1);
    }

    fn dispatch_frame_output_events(&mut self, output: &GuiFrameOutput) {
        for event in &output.declarative_events {
            self.handle_gui_event(event);
        }
        for action in &output.actions {
            match action {
                oblikovati_gui::GuiShellAction::OpenDocument(req) => {
                    self.show_and_open(req.clone())
                }
                _ => self.handle_shell_action(action),
            }
        }
        for action in &output.parameter_actions {
            self.handle_parameter_action(action);
        }
    }

    /// Dispatch any canonical wire method via [`DisplayHost`] (complete [`WorkspaceHost`] + viewport methods).
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.dispatch_wire("documents.list", b"{}", &mut || Err("none".into()));
    /// ```
    pub fn dispatch_wire(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        if method == oblikovati_api::wire::METHOD_SCRIPT_RUN {
            return self.dispatch_script_run(request, capture);
        }
        self.frame.wire_calls += 1;
        let before = self.status_message.clone();
        self.workspace.set_status_text(&before);
        if let Some(reply) = self.try_intercept_wire(method, request) {
            return reply;
        }
        let reply = self.call_wire_backend(method, request, capture)?;
        let reply = self.enrich_workspace_layout_reply(method, reply)?;
        self.finish_wire_call(method, &reply, &before);
        Ok(reply)
    }

    fn finish_wire_call(&mut self, method: &str, reply: &[u8], before: &str) {
        self.follow_sketch_edit(method, reply);
        self.sync_head_contextual_panel_selection(method, reply);
        self.sync_camera_from_workspace();
        self.adopt_workspace_status(before);
        if matches!(
            method,
            "documents.open" | "documents.close" | "documents.create" | "documents.activate"
        ) {
            self.sync_section_view_for_active_document();
        }
        if matches!(method, "documents.open" | "documents.close") {
            self.status_message = "Ready".into();
        } else if matches!(method, "documents.save" | "documents.saveAs") {
            self.status_message = "Saved document".into();
        }
    }

    fn try_intercept_wire(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, oblikovati_api::Error>> {
        if let Some(reply) = self.try_pick_wire(method, request) {
            return Some(reply);
        }
        (method == oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT)
            .then(|| self.dispatch_wire_command_line_submit(request))
    }

    fn call_wire_backend(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        if method == oblikovati_api::wire::METHOD_COMMANDS_EXECUTE {
            return self.dispatch_wire_command_execute(request, capture);
        }
        self.call_display_host_checked(method, request, capture)
    }

    /// Show a new text of the workspace. Without one, a message of the window itself stays, for
    /// example the prompt of a panel that the call opened.
    fn adopt_workspace_status(&mut self, before: &str) {
        if self.workspace.status_text() == before {
            self.workspace.set_status_text(&self.status_message);
        } else {
            self.status_message = self.workspace.status_text().to_owned();
        }
    }
}

fn frame_context<'a, F: DocumentFiles>(
    document_title: &'a str,
    ribbon_key: &'a RibbonKey,
    workspace: &'a Workspace<F>,
    browser_rows: &'a [oblikovati_gui::BrowserFeatureRow],
) -> DeclarativeFrameContext<'a> {
    DeclarativeFrameContext {
        document_title,
        ribbon_key,
        catalog: workspace.catalog(),
        repl: workspace.repl(),
        router: workspace.router(),
        browser_rows,
    }
}

fn active_ribbon_key(kind: Option<DocumentKind>) -> RibbonKey {
    match kind {
        Some(DocumentKind::Part) => PART_RIBBON,
        Some(DocumentKind::Assembly) => ASSEMBLY_RIBBON,
        Some(DocumentKind::Drawing) => DRAWING_RIBBON,
        Some(DocumentKind::Presentation) => PRESENTATION_RIBBON,
        None => ZERO_DOC_RIBBON,
    }
}
