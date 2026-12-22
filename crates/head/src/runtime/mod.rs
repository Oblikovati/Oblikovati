// SPDX-License-Identifier: GPL-2.0-only
//! Clean `Workspace`-backed `DesktopRuntime` coordinating `Workspace`, `GuiFrameEngine`,
//! `KeyboardRouter`, active `InteractiveTool` / `PropertyPanelSpec`, scene upload, `AccessKit`,
//! and `DisplayHost` with zero kernel or legacy owner dependencies.

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_legacy;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_ui;
mod accessors;
mod assembly_constraint_requests;
mod assembly_panels;
mod assembly_panels_commit;
mod assembly_panels_helpers;
mod builtin_commands;
pub mod display_host;
mod document_camera;
mod drawing_canvas;
pub use drawing_canvas::DrawingViewEditTarget;
mod events;
mod express_producer;
mod gui_documents;
pub mod input_routing;
mod key_routing;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod live_clipping;
#[cfg(target_os = "macos")]
pub(crate) mod macos_accessibility;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub(crate) mod native_automation;
pub mod native_loop;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod native_shell_surfaces;
mod panel_dispatch;
mod part_panels;
pub(crate) mod part_select_other;
mod prompt_modals;
mod prompt_preferences;
pub mod scene_upload;
mod section_view_modals;
mod shell_panel_apply;
mod shell_panel_apply_assets;
mod shell_panels;
mod sketch3d_panels;
mod sketch3d_panels_commit;
mod sketch3d_panels_helpers;
mod sketch_move_modals;
mod sketch_panel_commit;
mod sketch_panel_commit_adv;
mod sketch_panel_commit_ops;
mod sketch_panel_commit_primitives;
mod sketch_panels;
mod surfacing_panel;
#[cfg(test)]
mod tests;
pub mod updater_bridge;
#[cfg(test)]
pub(crate) mod updater_test_fakes;
mod updater_wire;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod viewport_pick;
mod wire_events;
pub mod wire_server;

pub use display_host::{DISPLAY_WIRE_METHODS, DisplayHost, DisplaySurface};
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use native_loop::{run_desktop_documents, run_desktop_documents_with_automation};
pub use updater_bridge::RuntimeUpdater;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use wire_server::run_wire_stdio;

use oblikovati_api::types::{
    ASSEMBLY_RIBBON, DRAWING_RIBBON, PART_RIBBON, PRESENTATION_RIBBON, RibbonKey, ZERO_DOC_RIBBON,
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{
    DocumentGuid, DocumentId, DocumentKind, FeatureId, GuidSource, IdentityTransitionError,
};
use oblikovati_gui::{BrowserFeatureRow, DeclarativeFrameContext, GuiFrameEngine, GuiFrameOutput};
use oblikovati_viewport::{ViewportCamera, ViewportCapture, ViewportEvent, ViewportScene};
use oblikovati_workspace::{DocumentFiles, Workspace};

/// Deterministic offline GUID source for desktop document sessions.
struct DesktopGuidSource {
    counter: u64,
}

impl Default for DesktopGuidSource {
    fn default() -> Self {
        Self { counter: 1 }
    }
}

impl GuidSource for DesktopGuidSource {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        let n = self.counter;
        self.counter = self.counter.wrapping_add(1);
        format!("4f424c4b-5654-4000-8000-{n:012x}").parse().map_err(
            |e: oblikovati_foundation::DocumentGuidError| {
                IdentityTransitionError::Randomness(e.to_string())
            },
        )
    }
}

/// Per-frame and transient UI/window state grouped on [`DesktopRuntime`].
#[derive(Default)]
struct RuntimeFrameState {
    last_scene_stamp: Option<(DocumentId, u64, u64)>,
    scene_dirty: bool,
    camera_dirty: bool,
    browser_rows: Vec<BrowserFeatureRow>,
    pending_events: Vec<ViewportEvent>,
    window_title: String,
    normal_debug: bool,
    mesh_colors: (bool, bool),
    want_text_input: bool,
    popup_open: bool,
    frames_rendered: u64,
    exit_requested: bool,
    auto_update_check: bool,
    startup_update_checked: bool,
    last_drawing_click: Option<([i32; 2], std::time::Instant)>,
    accessible_widgets: Vec<oblikovati_gui::GuiAccessibleWidget>,
    close_prompt: Option<oblikovati_gui::GuiClosePrompt>,
    sketch3d_selector_explicit: bool,
    prompt_prefs_path: Option<std::path::PathBuf>,
    prompt_preferences: oblikovati_foundation::PromptPreferences,
    active_sketch_doc: Option<DocumentId>,
    shown_once_prompts: std::collections::BTreeSet<oblikovati_foundation::ApplicationPrompt>,
    last_constraint_command: Option<String>,
    applied_sketch_constraints: std::collections::BTreeSet<(DocumentId, i64, String, Vec<u64>)>,
    section_view: oblikovati_gui::GuiSectionViewState,
    section_planes: [section_view_modals::SectionPlaneDraft; 2],
    constraint_dialog: Option<oblikovati_gui::GuiConstraintDialogState>,
    sketch_move: Option<oblikovati_gui::GuiSketchMoveStatus>,
    sketch_move_picked: Vec<u64>,
    sketch_move_base: Option<[f64; 2]>,
    sketch_move_approved_geom: bool,
    pick: viewport_pick::ViewportPickState,
}

impl RuntimeFrameState {
    fn from_env() -> Self {
        let auto_update_check = std::env::var("OBLIKOVATI_DISABLE_AUTO_UPDATE")
            .map(|v| v != "1")
            .unwrap_or(true);
        Self {
            scene_dirty: true,
            camera_dirty: true,
            window_title: "Oblikovati".into(),
            auto_update_check,
            ..Self::default()
        }
    }
}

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
    sketch_panels: oblikovati_gui::SketchPanelInteraction,
    frame: RuntimeFrameState,
    producer_digest: express_producer::SharedProducerDigest,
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
            sketch_panels: Default::default(),
            frame: RuntimeFrameState::from_env(),
            producer_digest,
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
            drop(self.assembly_viewport.cancel());
        }
        self.part_panel.cancel();
        self.sketch3d_panels.cancel();
        drop(self.sketch_panels.cancel());
        drop(self.shell.sketch_panels_mut().cancel());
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
        if self.try_builtin_workspace_command(command_id)?
            || self.try_open_declarative_panel(command_id)?
            || self.try_start_repl_tool(command_id)
        {
            return Ok(());
        }
        self.execute_command_line_fallback(command_id)
    }

    fn try_start_repl_tool(&mut self, command_id: &str) -> bool {
        let Ok(spec) = self
            .workspace
            .start_command_in_repl(command_id, ToolLaunchMode::Create)
        else {
            return false;
        };
        self.activate_repl_panel(spec);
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
        self.sync_window_extent(extent);
        self.poll_background_update_check();
        let gui_events = self.prepare_frame_inputs()?;
        let output =
            self.render_shell_frame(extent, framebuffer_scale, delta_seconds, &gui_events)?;
        self.apply_frame_output(&output);
        Ok(output)
    }

    fn prepare_frame_inputs(&mut self) -> Result<Vec<oblikovati_gui::GuiInputEvent>, String> {
        let raw_events = std::mem::take(&mut self.frame.pending_events);
        let gui_events = self.route_viewport_events(&raw_events);
        self.sync_panel_visibility_from_repl();
        let _ = self.sync_display_from_workspace()?;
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
        self.frame
            .accessible_widgets
            .clone_from(&output.accessible_widgets);
        self.frame.close_prompt.clone_from(&output.close_prompt);
        self.frame.frames_rendered = self.frame.frames_rendered.saturating_add(1);
        for event in &output.declarative_events {
            self.handle_gui_event(event);
        }
        for action in &output.actions {
            self.handle_shell_action(action);
        }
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
        self.workspace.set_status_text(&self.status_message);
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
        self.sync_active_sketch_doc_after_wire(method);
        self.sync_camera_from_workspace();
        self.status_message = self.workspace.status_text().to_owned();
        Ok(reply)
    }

    fn sync_active_sketch_doc_after_wire(&mut self, method: &str) {
        if method == oblikovati_api::wire::METHOD_SKETCH_CREATE {
            self.clear_sketch_operation_prompts();
            self.frame.active_sketch_doc = self.workspace.active_document_id();
            return;
        }
        if method == oblikovati_api::wire::METHOD_FEATURES_ADD {
            self.clear_active_sketch_for_part_feature();
            return;
        }
        if let Some(doc_id) = self.frame.active_sketch_doc
            && !self.workspace.documents().contains_key(&doc_id)
        {
            self.frame.active_sketch_doc = None;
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
