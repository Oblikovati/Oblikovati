// SPDX-License-Identifier: GPL-2.0-only
//! Clean `Workspace`-backed `DesktopRuntime` coordinating `Workspace`, `GuiFrameEngine`,
//! `KeyboardRouter`, active `InteractiveTool` / `PropertyPanelSpec`, scene upload, `AccessKit`,
//! and `DisplayHost` with zero kernel or legacy owner dependencies.

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_legacy;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
pub(crate) mod accessibility_ui;
mod accessors;
mod assembly_panels;
pub mod display_host;
mod document_camera;
mod drawing_canvas;
pub use drawing_canvas::DrawingViewEditTarget;
mod events;
mod express_producer;
pub mod input_routing;
#[cfg(target_os = "macos")]
pub(crate) mod macos_accessibility;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub(crate) mod native_automation;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub mod native_loop;
mod part_panels;
pub(crate) mod part_select_other;
pub mod scene_upload;
mod sketch3d_panels;
mod surfacing_panel;
#[cfg(test)]
mod tests;
pub mod updater_bridge;
#[cfg(test)]
pub(crate) mod updater_test_fakes;
mod updater_wire;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub mod wire_server;

pub use display_host::{DISPLAY_WIRE_METHODS, DisplayHost, DisplaySurface};
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use native_loop::{run_desktop_documents, run_desktop_documents_with_automation};
pub use updater_bridge::RuntimeUpdater;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
pub use wire_server::run_wire_stdio;

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
use crate::accessibility::frame::FrameSemantics;
use oblikovati_api::types::{
    ASSEMBLY_RIBBON, DRAWING_RIBBON, PART_RIBBON, PRESENTATION_RIBBON, PROJECT_FILE_EXTENSION,
    RibbonKey, ZERO_DOC_RIBBON,
};
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::{
    DocumentGuid, DocumentId, DocumentKind, FeatureId, GuidSource, IdentityTransitionError,
};
use oblikovati_gui::{
    BrowserFeatureRow, DeclarativeFrameContext, GuiFrameEngine, GuiFrameOutput,
    SoftwareUpdateSnapshot,
};
use oblikovati_viewport::{ViewportCamera, ViewportCapture, ViewportEvent, ViewportScene};
use oblikovati_workspace::{DocumentFiles, Workspace};
use std::path::{Path, PathBuf};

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

/// Live `Workspace`-backed desktop runtime powering the `oblikovati` binary.
pub struct DesktopRuntime<F: DocumentFiles> {
    workspace: Workspace<F>,
    guids: DesktopGuidSource,
    version: String,
    shell: GuiFrameEngine,
    last_scene_stamp: Option<(DocumentId, u64)>,
    current_scene: ViewportScene,
    current_camera: ViewportCamera,
    scene_dirty: bool,
    camera_dirty: bool,
    browser_rows: Vec<BrowserFeatureRow>,
    pending_events: Vec<ViewportEvent>,
    status_message: String,
    window_title: String,
    normal_debug: bool,
    mesh_colors: (bool, bool),
    want_text_input: bool,
    popup_open: bool,
    frames_rendered: u64,
    exit_requested: bool,
    auto_update_check: bool,
    startup_update_checked: bool,
    updater: RuntimeUpdater,
    assembly_viewport: oblikovati_gui::AssemblyViewportInteraction,
    drawing_canvas: oblikovati_gui::DrawingCanvasInteraction,
    part_panel: oblikovati_gui::PartPanelInteraction,
    sketch3d_panels: oblikovati_gui::Sketch3DPanelInteraction,
    last_drawing_click: Option<([i32; 2], std::time::Instant)>,
    active_surfacing_panel: Option<oblikovati_gui::SurfacingPanelKind>,
    accessible_widgets: Vec<oblikovati_gui::GuiAccessibleWidget>,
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
        let producer_digest = express_producer::attach_producer_digest(&mut workspace);
        let camera = scene_upload::build_viewport_camera(workspace.camera());
        let version = version.into();
        let updater = RuntimeUpdater::for_runtime(&version);
        let mut shell = GuiFrameEngine::new()?;
        shell.set_update_snapshot(updater.snapshot(false));
        Ok(Self {
            workspace,
            guids: DesktopGuidSource::default(),
            version,
            shell,
            last_scene_stamp: None,
            current_scene: scene_upload::empty_viewport_scene(),
            current_camera: camera,
            scene_dirty: true,
            camera_dirty: true,
            browser_rows: Vec::new(),
            pending_events: Vec::new(),
            status_message: "Ready".into(),
            window_title: "Oblikovati".into(),
            normal_debug: false,
            mesh_colors: (false, false),
            want_text_input: false,
            popup_open: false,
            frames_rendered: 0,
            exit_requested: false,
            auto_update_check: std::env::var("OBLIKOVATI_DISABLE_AUTO_UPDATE")
                .map(|v| v != "1")
                .unwrap_or(true),
            startup_update_checked: false,
            updater,
            assembly_viewport: oblikovati_gui::AssemblyViewportInteraction::default(),
            drawing_canvas: oblikovati_gui::DrawingCanvasInteraction::default(),
            part_panel: oblikovati_gui::PartPanelInteraction::default(),
            sketch3d_panels: oblikovati_gui::Sketch3DPanelInteraction::default(),
            last_drawing_click: None,
            active_surfacing_panel: None,
            accessible_widgets: Vec::new(),
            producer_digest,
        })
    }

    /// Replace the runtime updater backend (e.g. for custom feed URLs or hermetic testing).
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); rt.set_updater(oblikovati_head::runtime::updater_bridge::RuntimeUpdater::for_runtime("0.170.0"));
    /// ```
    pub fn set_updater(&mut self, updater: RuntimeUpdater) {
        let dirty = self.has_unsaved_documents();
        self.shell.set_update_snapshot(updater.snapshot(dirty));
        self.updater = updater;
    }

    /// Returns `true` when any open workspace document has unsaved edits.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert!(!rt.has_unsaved_documents());
    /// ```
    pub fn has_unsaved_documents(&self) -> bool {
        self.workspace
            .documents()
            .values()
            .any(|doc| doc.is_dirty())
    }

    /// Trigger a non-blocking one-shot startup update check when `auto_update_check` is enabled.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.run_startup_update_check_if_enabled();
    /// ```
    pub fn run_startup_update_check_if_enabled(&mut self) -> bool {
        if !self.auto_update_check || self.startup_update_checked {
            return false;
        }
        self.startup_update_checked = true;
        self.updater.spawn_background_check();
        true
    }

    /// Push a background-checked [`SoftwareUpdateSnapshot`] into the declarative shell.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); rt.apply_update_snapshot(oblikovati_gui::SoftwareUpdateSnapshot::default());
    /// ```
    pub fn apply_update_snapshot(&mut self, snapshot: SoftwareUpdateSnapshot) {
        self.shell.set_update_snapshot(snapshot);
    }

    /// Load `.opj` projects before opening documents (`.opd`, `.oad`, `.odd`).
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); rt.open_initial_paths(&[]).unwrap();
    /// ```
    pub fn open_initial_paths(&mut self, paths: &[PathBuf]) -> Result<(), String> {
        let (projects, documents): (Vec<_>, Vec<_>) = paths
            .iter()
            .cloned()
            .partition(|path| is_project_path(path));
        for project in projects {
            self.workspace
                .load_project_file(&project)
                .map_err(|e| format!("{}: {e}", project.display()))?;
        }
        for doc_path in documents {
            self.workspace
                .open_document(&doc_path, &self.version, &mut self.guids)
                .map_err(|e| format!("{}: {e}", doc_path.display()))?;
        }
        self.sync_display_from_workspace()?;
        Ok(())
    }

    /// Queue a raw [`ViewportEvent`] for processing on the next frame step.
    ///
    /// # Example
    /// ```no_run
    /// fn push(rt: &mut oblikovati_head::runtime::DesktopRuntime<oblikovati_workspace::MemoryDocumentFiles>, ev: oblikovati_viewport::ViewportEvent) { rt.push_viewport_event(ev); }
    /// ```
    pub fn push_viewport_event(&mut self, event: ViewportEvent) {
        self.pending_events.push(event);
    }

    /// Synchronize cached `ViewportScene`, `ViewportCamera`, and Model Browser outline from `Workspace`.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.sync_display_from_workspace();
    /// ```
    pub fn sync_display_from_workspace(&mut self) -> Result<bool, String> {
        self.sync_camera_from_workspace();
        let stamp = self
            .workspace
            .active_document()
            .map(|doc| (doc.id(), doc.generation()));
        if stamp == self.last_scene_stamp {
            return Ok(false);
        }
        self.last_scene_stamp = stamp;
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
        self.status_message = self
            .workspace
            .repl()
            .active_tool()
            .map(|t| t.prompt().to_owned())
            .unwrap_or_else(|| spec.title.clone());
        self.shell.open_property_panel(spec);
        Ok(())
    }

    /// Start any catalog command by ID or alias, opening [`oblikovati_gui::GenericPropertyPanel`] when interactive.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.start_command("Part.Extrude");
    /// ```
    pub fn start_command(&mut self, command_id: &str) -> Result<(), String> {
        if self.try_builtin_workspace_command(command_id)? {
            return Ok(());
        }
        if let Some(kind) = oblikovati_gui::DrawingPanelKind::from_command_id(command_id) {
            self.open_drawing_panel(kind, ToolLaunchMode::Create);
            return Ok(());
        }
        if let Some(kind) = oblikovati_gui::AssemblyPanelKind::from_command_id(command_id) {
            self.open_assembly_panel(kind, ToolLaunchMode::Create);
            return Ok(());
        }
        if let Some(kind) = oblikovati_gui::PartPanelKind::from_command_id(command_id) {
            self.open_part_panel(kind, ToolLaunchMode::Create);
            return Ok(());
        }
        if let Some(kind) = oblikovati_gui::Sketch3DPanelKind::from_command_id(command_id) {
            self.open_sketch3d_panel(kind, ToolLaunchMode::Create);
            return Ok(());
        }
        if let Some(kind) = oblikovati_gui::SurfacingPanelKind::from_command_id(command_id) {
            self.open_surfacing_panel(kind, ToolLaunchMode::Create);
            return Ok(());
        }
        if let Ok(spec) = self
            .workspace
            .start_command_in_repl(command_id, ToolLaunchMode::Create)
        {
            self.status_message = self
                .workspace
                .repl()
                .active_tool()
                .map(|t| t.prompt().to_owned())
                .unwrap_or_else(|| spec.title.clone());
            self.shell.open_property_panel(spec);
            return Ok(());
        }
        let res = self.workspace.submit_command_line(command_id);
        if !res.error.is_empty() {
            return Err(res.error);
        }
        self.sync_panel_visibility_from_repl();
        let _ = self.sync_display_from_workspace();
        self.status_message = if res.prompt.is_empty() {
            format!("Executed {command_id}")
        } else {
            res.prompt
        };
        Ok(())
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
        let raw_events = std::mem::take(&mut self.pending_events);
        if let Some((snap, detail)) = self
            .updater
            .poll_background_check(self.has_unsaved_documents())
        {
            self.shell.set_update_snapshot(snap);
            self.status_message = detail;
        }
        let gui_events = self.route_viewport_events(&raw_events);
        self.sync_panel_visibility_from_repl();
        let _ = self.sync_display_from_workspace()?;
        let ribbon_key = active_ribbon_key(self.workspace.active_document().map(|d| d.kind()));
        let doc_title = self
            .workspace
            .active_document()
            .map(|d| d.display_name().to_owned())
            .unwrap_or_else(|| "Home".into());
        let output = self.shell.frame_with_declarative(
            extent,
            framebuffer_scale,
            delta_seconds,
            &gui_events,
            Some(&self.status_message),
            &DeclarativeFrameContext {
                document_title: &doc_title,
                ribbon_key: &ribbon_key,
                catalog: self.workspace.catalog(),
                repl: self.workspace.repl(),
                router: self.workspace.router(),
                browser_rows: &self.browser_rows,
            },
        )?;
        self.want_text_input = output.capture.text;
        self.popup_open = output.capture.popup;
        self.accessible_widgets = output.accessible_widgets.clone();
        self.frames_rendered = self.frames_rendered.saturating_add(1);
        for event in &output.declarative_events {
            self.handle_gui_event(event);
        }
        for action in &output.actions {
            self.handle_shell_action(action);
        }
        Ok(output)
    }

    /// Build the live `AccessKit` window frame semantics snapshot for screen readers and UI automation.
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(crate) fn frame_semantics(&self, extent: [u32; 2]) -> FrameSemantics {
        let width = f64::from(extent[0].max(1));
        FrameSemantics {
            title: self.window_title.clone(),
            maximized: false,
            enabled: true,
            bounds: [
                [width - 138.0, 0.0, width - 92.0, 32.0],
                [width - 92.0, 0.0, width - 46.0, 32.0],
                [width - 46.0, 0.0, width, 32.0],
            ],
            focused: None,
            prompt: None,
            ui_nodes: if !self.accessible_widgets.is_empty() {
                accessibility_ui::collect_gui_widgets_ui_nodes(&self.accessible_widgets)
            } else {
                accessibility_legacy::collect_runtime_fallback_nodes(
                    &self.shell,
                    &self.browser_rows,
                    &self.status_message,
                    extent,
                )
            },
        }
    }

    /// Build a live `AccessKit` [`accesskit::TreeUpdate`] for this runtime.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.accessibility_tree([1280, 800]);
    /// ```
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub fn accessibility_tree(&self, extent: [u32; 2]) -> accesskit::TreeUpdate {
        let mut tree = self.frame_semantics(extent).tree();
        self.append_drawing_accessibility_nodes(&mut tree, extent);
        self.append_part_accessibility_nodes(&mut tree, extent);
        tree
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
        let reply = self.call_display_host(method, request, capture)?;
        self.sync_camera_from_workspace();
        Ok(reply)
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

fn is_project_path(path: &Path) -> bool {
    let expected = PROJECT_FILE_EXTENSION.trim_start_matches('.');
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(expected))
}
