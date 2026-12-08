// SPDX-License-Identifier: GPL-2.0-only
//! Clean `Workspace`-backed `DesktopRuntime` coordinating `Workspace`, `DeclarativeDesktopShell`,
//! `KeyboardRouter`, active `InteractiveTool` / `PropertyPanelSpec`, scene upload, `AccessKit`,
//! and `DisplayHost` with zero kernel or legacy owner dependencies.

pub mod display_host;
mod events;
pub mod input_routing;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub mod native_loop;
pub mod scene_upload;
#[cfg(test)]
mod tests;
pub mod updater_bridge;
#[cfg(test)]
pub(crate) mod updater_test_fakes;
mod updater_wire;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub mod wire_server;

pub use display_host::{DISPLAY_WIRE_METHODS, DisplayHost, DisplaySurface};
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use native_loop::{run_desktop_documents, run_desktop_documents_with_automation};
pub use updater_bridge::RuntimeUpdater;
#[cfg(any(target_os = "linux", target_os = "windows"))]
pub use wire_server::run_wire_stdio;

#[cfg(any(target_os = "linux", target_os = "windows", test))]
use crate::accessibility::frame::FrameSemantics;
use oblikovati_api::types::{
    ASSEMBLY_RIBBON, DRAWING_RIBBON, PART_RIBBON, PRESENTATION_RIBBON, PROJECT_FILE_EXTENSION,
    RibbonKey, ZERO_DOC_RIBBON,
};
use oblikovati_command_core::{InteractiveTool, ToolLaunchMode};
use oblikovati_foundation::{
    DocumentGuid, DocumentId, DocumentKind, FeatureId, GuidSource, IdentityTransitionError,
};
use oblikovati_gui::{
    BrowserFeatureRow, DeclarativeDesktopShell, DeclarativeFrameInput, DeclarativeFrameOutput,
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
    shell: DeclarativeDesktopShell,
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
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Construct a fresh [`DesktopRuntime`] over `files` and application `version`.
    pub fn new(files: F, version: impl Into<String>) -> Result<Self, String> {
        let workspace = Workspace::new(files);
        let camera = scene_upload::build_viewport_camera(workspace.camera());
        let version = version.into();
        let updater = RuntimeUpdater::for_runtime(&version);
        let mut shell = DeclarativeDesktopShell::new()?;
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
        })
    }

    pub fn workspace(&self) -> &Workspace<F> {
        &self.workspace
    }

    pub fn workspace_mut(&mut self) -> &mut Workspace<F> {
        &mut self.workspace
    }

    pub fn shell(&self) -> &DeclarativeDesktopShell {
        &self.shell
    }

    pub fn shell_mut(&mut self) -> &mut DeclarativeDesktopShell {
        &mut self.shell
    }

    pub fn active_tool(&self) -> Option<&dyn InteractiveTool> {
        self.workspace.repl().active_tool()
    }

    pub fn current_scene(&self) -> &ViewportScene {
        &self.current_scene
    }

    pub fn current_camera(&self) -> ViewportCamera {
        self.current_camera
    }

    pub fn browser_rows(&self) -> &[BrowserFeatureRow] {
        &self.browser_rows
    }

    pub fn status_message(&self) -> &str {
        &self.status_message
    }

    pub fn window_title(&self) -> &str {
        &self.window_title
    }

    pub fn frames_rendered(&self) -> u64 {
        self.frames_rendered
    }

    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    pub fn request_exit(&mut self) {
        self.exit_requested = true;
    }

    pub fn auto_update_check(&self) -> bool {
        self.auto_update_check
    }

    pub fn set_auto_update_check(&mut self, enabled: bool) {
        self.auto_update_check = enabled;
    }

    /// Replace the runtime updater backend (e.g. for custom feed URLs or hermetic testing).
    pub fn set_updater(&mut self, updater: RuntimeUpdater) {
        let dirty = self.has_unsaved_documents();
        self.shell.set_update_snapshot(updater.snapshot(dirty));
        self.updater = updater;
    }

    /// Returns `true` when any open workspace document has unsaved edits.
    pub fn has_unsaved_documents(&self) -> bool {
        self.workspace
            .documents()
            .values()
            .any(|doc| doc.is_dirty())
    }

    /// Run a one-shot startup update check when `auto_update_check` is enabled.
    pub fn run_startup_update_check_if_enabled(&mut self) -> bool {
        if !self.auto_update_check || self.startup_update_checked {
            return false;
        }
        self.startup_update_checked = true;
        self.perform_update_check();
        true
    }

    /// Push a background-checked [`SoftwareUpdateSnapshot`] into the declarative shell.
    pub fn apply_update_snapshot(&mut self, snapshot: SoftwareUpdateSnapshot) {
        self.shell.set_update_snapshot(snapshot);
    }

    pub fn normal_debug(&self) -> bool {
        self.normal_debug
    }

    pub fn mesh_colors(&self) -> (bool, bool) {
        self.mesh_colors
    }

    pub fn take_scene_dirty(&mut self) -> bool {
        std::mem::take(&mut self.scene_dirty)
    }

    pub fn take_camera_dirty(&mut self) -> bool {
        std::mem::take(&mut self.camera_dirty)
    }

    /// Load `.opj` projects before opening documents (`.opd`, `.oad`, `.odd`).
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
    pub fn push_viewport_event(&mut self, event: ViewportEvent) {
        self.pending_events.push(event);
    }

    /// Synchronize cached `ViewportScene`, `ViewportCamera`, and Model Browser outline from `Workspace`.
    pub fn sync_display_from_workspace(&mut self) -> Result<bool, String> {
        let next_cam = scene_upload::build_viewport_camera(self.workspace.camera());
        if next_cam != self.current_camera {
            self.current_camera = next_cam;
            self.camera_dirty = true;
        }
        let stamp = self
            .workspace
            .active_document()
            .map(|doc| (doc.id(), doc.generation()));
        if stamp == self.last_scene_stamp {
            return Ok(false);
        }
        self.last_scene_stamp = stamp;
        let Some(snapshot) = self
            .workspace
            .active_display_snapshot()
            .map_err(|e| e.to_string())?
        else {
            self.current_scene = scene_upload::empty_viewport_scene();
            self.browser_rows.clear();
            self.window_title = "Oblikovati".into();
            self.scene_dirty = true;
            return Ok(true);
        };
        self.current_scene = scene_upload::build_viewport_scene(&snapshot);
        self.browser_rows = scene_upload::build_browser_rows(&snapshot.browser_features);
        self.window_title = format!("{} - Oblikovati", snapshot.title);
        self.scene_dirty = true;
        Ok(true)
    }

    /// Unified Model Browser Edit entry point (shared by right-click `"Edit Feature"` and double-click).
    pub fn open_feature_edit(&mut self, feature_id: FeatureId) -> Result<(), String> {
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
    pub fn start_command(&mut self, command_id: &str) -> Result<(), String> {
        if self.try_builtin_workspace_command(command_id)? {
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

    /// Execute one complete desktop frame step (input routing -> workspace sync -> declarative GUI -> events).
    pub fn step_frame(
        &mut self,
        extent: [u32; 2],
        framebuffer_scale: [f32; 2],
        delta_seconds: f32,
    ) -> Result<DeclarativeFrameOutput, String> {
        let raw_events = std::mem::take(&mut self.pending_events);
        let gui_events = self.route_viewport_events(&raw_events);
        self.sync_panel_visibility_from_repl();
        let _ = self.sync_display_from_workspace()?;
        let ribbon_key = active_ribbon_key(self.workspace.active_document().map(|d| d.kind()));
        let doc_title = self
            .workspace
            .active_document()
            .map(|d| d.display_name().to_owned())
            .unwrap_or_else(|| "Home".into());
        let output = self.shell.draw_frame(DeclarativeFrameInput {
            extent,
            framebuffer_scale,
            delta_seconds,
            events: &gui_events,
            document_title: &doc_title,
            ribbon_key: &ribbon_key,
            catalog: self.workspace.catalog(),
            repl: self.workspace.repl(),
            router: self.workspace.router(),
            browser_rows: &self.browser_rows,
            status: Some(&self.status_message),
        })?;
        self.want_text_input = output.want_text_input;
        self.popup_open = output.popup_open;
        self.frames_rendered = self.frames_rendered.saturating_add(1);
        for event in &output.events {
            self.handle_gui_event(event);
        }
        Ok(output)
    }

    /// Build the live `AccessKit` window frame semantics snapshot for screen readers and UI automation.
    #[cfg(any(target_os = "linux", target_os = "windows", test))]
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
        }
    }

    /// Build a live `AccessKit` [`accesskit::TreeUpdate`] for this runtime.
    #[cfg(any(target_os = "linux", target_os = "windows", test))]
    pub fn accessibility_tree(&self, extent: [u32; 2]) -> accesskit::TreeUpdate {
        self.frame_semantics(extent).tree()
    }

    /// Dispatch any canonical wire method via [`DisplayHost`] (complete [`WorkspaceHost`] + viewport methods).
    pub fn dispatch_wire(
        &mut self,
        method: &str,
        request: &[u8],
        capture: &mut dyn FnMut() -> Result<ViewportCapture, String>,
    ) -> Result<Vec<u8>, oblikovati_api::Error> {
        let has_unsaved = self.has_unsaved_documents();
        let mut adapter = RuntimeDisplayAdapter {
            capture,
            pending_events: &mut self.pending_events,
            normal_debug: &mut self.normal_debug,
            mesh_colors: &mut self.mesh_colors,
            updater: &mut self.updater,
            shell: &mut self.shell,
            exit_requested: &mut self.exit_requested,
            has_unsaved,
        };
        let host = DisplayHost::new(
            &mut self.workspace,
            &mut self.guids,
            &mut adapter,
            &self.version,
        );
        oblikovati_api::client::Caller::call(&host, method, request)
    }
}

struct RuntimeDisplayAdapter<'a> {
    capture: &'a mut dyn FnMut() -> Result<ViewportCapture, String>,
    pending_events: &'a mut Vec<ViewportEvent>,
    normal_debug: &'a mut bool,
    mesh_colors: &'a mut (bool, bool),
    updater: &'a mut RuntimeUpdater,
    shell: &'a mut DeclarativeDesktopShell,
    exit_requested: &'a mut bool,
    has_unsaved: bool,
}

impl DisplaySurface for RuntimeDisplayAdapter<'_> {
    fn capture_framebuffer(&mut self) -> Result<ViewportCapture, String> {
        (self.capture)()
    }

    fn push_event(&mut self, event: ViewportEvent) {
        self.pending_events.push(event);
    }

    fn set_normal_debug(&mut self, on: bool) {
        *self.normal_debug = on;
    }

    fn set_mesh_colors(&mut self, on: bool, per_triangle: bool) {
        *self.mesh_colors = (on, per_triangle);
    }

    fn handle_updater_wire(
        &mut self,
        method: &str,
        request: &[u8],
    ) -> Option<Result<Vec<u8>, oblikovati_api::Error>> {
        updater_wire::dispatch_runtime_updater(
            self.updater,
            self.shell,
            self.exit_requested,
            self.has_unsaved,
            method,
            request,
        )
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
