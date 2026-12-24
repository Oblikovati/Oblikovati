// SPDX-License-Identifier: GPL-2.0-only
//! Clean `Workspace`-backed `DesktopRuntime` coordinating `Workspace`, `GuiFrameEngine`,
//! `KeyboardRouter`, active `InteractiveTool` / `PropertyPanelSpec`, scene upload, `AccessKit`,
//! and `DisplayHost` with zero kernel or legacy owner dependencies.

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_legacy;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_ui;
mod accessors;
mod addin_panels;
mod application_options;
mod assembly_constraint_requests;
mod assembly_panels;
mod assembly_panels_commit;
mod assembly_panels_helpers;
mod builtin_commands;
mod client_graphics;
mod command_words;
mod component_creation;
mod desktop_open;
pub mod display_host;
mod document_camera;
mod document_loading;
mod document_projection;
mod drawing_canvas;
mod gizmos;
pub use drawing_canvas::DrawingViewEditTarget;
mod document_windows;
mod edited_sketch;
mod events;
mod express_producer;
mod feature_preview;
mod frame_state;
mod gui_documents;
mod guid_source;
pub mod in_place_edit;
mod input_routing;
mod key_routing;
mod live_clipping;
#[cfg(target_os = "macos")]
pub(crate) mod macos_accessibility;
mod marking_menu;
mod model_selection;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub mod native_loop;
mod navigation;
mod origin_items;
mod panel_dispatch;
mod parameter_projection;
mod part_panel_picks;
mod part_panels;
mod pick_filter;
mod point_clouds;
mod prompt_modals;
mod prompt_preferences;
mod recent_documents;
pub mod scene_upload;
mod script_run;
mod section_view_modals;
mod selection_presentation;
pub(crate) mod shell_actions;
mod shell_panel_apply;
mod shell_panel_apply_assets;
mod shell_panels;
mod shown_sheets;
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
mod sketch_overlay;
mod sketch_preview;
mod sketch_tool_input;
mod surface_shading;
mod template_catalog;
#[cfg(test)]
mod tests;
mod theme_files;
mod update_events;
pub mod updater_bridge;
#[cfg(test)]
pub(crate) mod updater_test_fakes;
mod updater_wire;
pub(crate) mod view_look;
pub(crate) mod view_upload;
mod viewport_pick;
mod window_state;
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
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{DocumentKind, FeatureId};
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
        Ok(Self::from_parts(
            workspace,
            version,
            updater,
            shell,
            producer_digest,
        ))
    }

    fn from_parts(
        workspace: Workspace<F>,
        version: String,
        updater: RuntimeUpdater,
        shell: GuiFrameEngine,
        producer_digest: express_producer::SharedProducerDigest,
    ) -> Self {
        Self {
            current_camera: scene_upload::build_viewport_camera(workspace.camera()),
            workspace,
            guids: DesktopGuidSource::default(),
            version,
            shell,
            current_scene: scene_upload::empty_viewport_scene(),
            status_message: "Ready".into(),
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

    /// Unified Model Browser Edit entry point (shared by right-click `"Edit Feature"` and double-click).
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.open_feature_edit(oblikovati_foundation::FeatureId::new(1).unwrap());
    /// ```
    pub fn open_feature_edit(&mut self, feature_id: FeatureId) -> Result<(), String> {
        if self.edit_drawing_view_by_feature_id(feature_id)? {
            return Ok(());
        }
        let doc_id = self
            .workspace
            .active_document_id()
            .ok_or_else(|| "edit feature: no active document".to_owned())?;
        let spec = self
            .workspace
            .edit_feature_in_repl(doc_id, feature_id)
            .map_err(|e| e.to_string())?;
        self.activate_repl_panel(spec);
        Ok(())
    }

    pub(super) fn dismiss_all_domain_panels(&mut self, escape_repl: bool) {
        if self.drawing_canvas.active_panel().is_some() {
            drop(self.drawing_canvas.cancel());
        }
        if self.assembly_viewport.active_panel().is_some() {
            self.assembly_viewport.cancel();
        }
        self.part_panel.cancel();
        self.sketch3d_panels.cancel();
        self.frame.sheet_tool.end();
        self.frame.sketch3d_selector_explicit = false;
        if escape_repl {
            drop(self.workspace.escape_command_line());
        }
    }

    fn activate_repl_panel(&mut self, spec: oblikovati_command_core::PropertyPanelSpec) {
        self.dismiss_all_domain_panels(false);
        self.status_message = self.active_tool_prompt_or(&spec.title);
        self.shell.open_property_panel(spec);
    }

    /// Start any catalog command by ID or alias, opening [`oblikovati_gui::GenericPropertyPanel`] when interactive.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.start_command("Part.Extrude");
    /// ```
    pub fn start_command(&mut self, command_id: &str) -> Result<(), String> {
        let command_id = shell_actions::command_names::panel_name(command_id);
        if self.workspace.start_addin_command(command_id)?
            || self.try_builtin_workspace_command(command_id)?
            || self.try_spatial_sketch_command(command_id)?
            || self.try_open_panel_choice(command_id)?
            || self.try_open_declarative_panel(command_id)?
            || self.try_start_repl_tool(command_id)
            || self.try_catalog_action(command_id)?
        {
            return Ok(());
        }
        if !self.workspace.repl().has_tool(command_id) {
            shell_actions::command_names::require_available(command_id)?;
        }
        // An open tool takes a word that is not a command as its input.
        let word = command_id.split_whitespace().next().unwrap_or_default();
        if self.workspace.catalog().resolve_id_or_alias(word).is_none() {
            return Err(format!("unknown command {word:?}"));
        }
        self.execute_command_line_fallback(command_id)
    }

    pub(super) fn try_start_repl_tool(&mut self, command_id: &str) -> bool {
        let Ok(spec) = self
            .workspace
            .start_command_in_repl(command_id, ToolLaunchMode::Create)
        else {
            return false;
        };
        self.activate_repl_panel(spec);
        self.prepare_sketch_tool(command_id);
        true
    }

    fn execute_command_line_fallback(&mut self, command_id: &str) -> Result<(), String> {
        let res = self.workspace.submit_command_line(command_id);
        if !res.error.is_empty() {
            return Err(res.error);
        }
        self.dismiss_all_domain_panels(false);
        if let Some(spec) = self.workspace.repl().active_tool().map(|t| t.panel_spec()) {
            self.shell.open_property_panel(spec);
        } else {
            self.shell.close_property_panel();
        }
        self.sync_display_from_workspace()?;
        self.status_message = if res.prompt.is_empty() {
            format!("Executed {command_id}")
        } else {
            res.prompt
        };
        Ok(())
    }

    fn active_tool_prompt_or(&self, fallback: &str) -> String {
        self.workspace
            .repl()
            .active_tool()
            .map(|t| t.prompt().to_owned())
            .unwrap_or_else(|| fallback.to_owned())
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
            self.render_shell_frame(extent, framebuffer_scale, delta_seconds, &gui_events)?;
        self.apply_frame_output(&output);
        self.count_loading_frame(loads, &mut output);
        Ok(output)
    }

    fn prepare_frame_inputs(&mut self) -> Result<Vec<oblikovati_gui::GuiInputEvent>, String> {
        let raw_events = events::take_frame_events(&mut self.frame.pending_events);
        let gui_events = self.route_viewport_events(&raw_events);
        self.sync_panel_visibility_from_repl();
        self.note_option_input(&raw_events);
        self.sync_display_options();
        self.note_open_files();
        let _ = self.sync_display_from_workspace()?;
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
        extent: [u32; 2],
        framebuffer_scale: [f32; 2],
        delta_seconds: f32,
        gui_events: &[oblikovati_gui::GuiInputEvent],
    ) -> Result<GuiFrameOutput, String> {
        let (ribbon_key, doc_title) = self.active_ribbon_and_title();
        self.refresh_document_projection();
        self.refresh_template_catalog();
        self.refresh_shown_sheets();
        self.refresh_theme();
        self.refresh_parameter_editor();
        self.refresh_selected_outlines();
        self.refresh_addin_panels();
        self.place_mini_toolbars();
        self.refresh_viewport_legends();
        let commands = self.build_frame_commands();
        let ctx = DeclarativeFrameContext {
            document_title: &doc_title,
            ribbon_key: &ribbon_key,
            catalog: self.workspace.catalog(),
            repl: self.workspace.repl(),
            router: self.workspace.router(),
            browser_rows: &self.frame.browser_rows,
        };
        self.shell.frame_with_declarative_commands(
            (extent, framebuffer_scale, delta_seconds),
            gui_events,
            Some(&self.status_message),
            &ctx,
            commands,
        )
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
        self.frame.want_text_input = output.capture.text;
        self.frame.popup_open = output.capture.popup;
        self.frame.navigation.gui_has_pointer = output.capture.pointer;
        self.frame.navigation.document_area = output.document_area;
        self.frame
            .accessible_widgets
            .clone_from(&output.accessible_widgets);
        self.frame.marks.shown.clone_from(&output.sketch_marks);
        self.frame.close_prompt.clone_from(&output.close_prompt);
        self.frame.frames_rendered = self.frame.frames_rendered.saturating_add(1);
        for event in &output.declarative_events {
            self.handle_gui_event(event);
        }
        for action in &output.actions {
            match action {
                oblikovati_gui::GuiShellAction::OpenDocument(request) => {
                    self.show_and_open(request.clone())
                }
                _ => self.handle_shell_action(action),
            }
        }
        for action in &output.parameter_actions {
            self.handle_parameter_action(action);
        }
        self.sync_display_options();
        self.save_changed_options();
        self.workspace.set_status_text(&self.status_message);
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
        if let Some(reply) = self.try_pick_wire(method, request) {
            return reply;
        }
        if method == oblikovati_api::wire::METHOD_COMMAND_LINE_SUBMIT {
            return self.dispatch_wire_command_line_submit(request);
        }
        let reply = if method == oblikovati_api::wire::METHOD_COMMANDS_EXECUTE {
            self.dispatch_wire_command_execute(request, capture)?
        } else {
            self.call_display_host_checked(method, request, capture)?
        };
        self.follow_sketch_edit(method, &reply);
        self.sync_camera_from_workspace();
        self.adopt_workspace_status(&before);
        Ok(reply)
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

fn active_ribbon_key(kind: Option<DocumentKind>) -> RibbonKey {
    match kind {
        Some(DocumentKind::Part) => PART_RIBBON,
        Some(DocumentKind::Assembly) => ASSEMBLY_RIBBON,
        Some(DocumentKind::Drawing) => DRAWING_RIBBON,
        Some(DocumentKind::Presentation) => PRESENTATION_RIBBON,
        None => ZERO_DOC_RIBBON,
    }
}
