// SPDX-License-Identifier: GPL-2.0-only
//! Read/write state accessors for [`DesktopRuntime`].

use super::{DesktopRuntime, RuntimeUpdater};
use oblikovati_api::types::PROJECT_FILE_EXTENSION;
use oblikovati_command_core::InteractiveTool;
use oblikovati_gui::{BrowserFeatureRow, GuiFrameEngine, SoftwareUpdateSnapshot};
use oblikovati_viewport::{ViewportCamera, ViewportEvent, ViewportScene};
use oblikovati_workspace::{DocumentFiles, Workspace};
use std::path::{Path, PathBuf};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Borrow the active [`Workspace`].
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.workspace();
    /// ```
    pub fn workspace(&self) -> &Workspace<F> {
        &self.workspace
    }

    /// Borrow the active [`Workspace`] mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.workspace_mut();
    /// ```
    pub fn workspace_mut(&mut self) -> &mut Workspace<F> {
        &mut self.workspace
    }

    /// Borrow the declarative [`GuiFrameEngine`] shell.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.shell();
    /// ```
    pub fn shell(&self) -> &GuiFrameEngine {
        &self.shell
    }

    /// Borrow the declarative [`GuiFrameEngine`] shell mutably.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.shell_mut();
    /// ```
    pub fn shell_mut(&mut self) -> &mut GuiFrameEngine {
        &mut self.shell
    }

    /// Return the currently active interactive tool in the workspace REPL, if any.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert!(rt.active_tool().is_none());
    /// ```
    pub fn active_tool(&self) -> Option<&dyn InteractiveTool> {
        self.workspace.repl().active_tool()
    }

    /// Borrow the cached [`ViewportScene`] uploaded for the active document.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.current_scene();
    /// ```
    pub fn current_scene(&self) -> &ViewportScene {
        &self.current_scene
    }

    /// Return the active [`ViewportCamera`] synchronized from the workspace.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.current_camera();
    /// ```
    pub fn current_camera(&self) -> ViewportCamera {
        self.current_camera
    }

    /// Borrow the current Model Browser rows for the active document.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert!(rt.browser_rows().is_empty());
    /// ```
    pub fn browser_rows(&self) -> &[BrowserFeatureRow] {
        &self.frame.browser_rows
    }

    /// Return the current status-bar text shown at the bottom of the desktop shell.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.status_message();
    /// ```
    pub fn status_message(&self) -> &str {
        &self.status_message
    }

    /// Return the current desktop window title.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.window_title();
    /// ```
    pub fn window_title(&self) -> &str {
        &self.frame.window_title
    }

    /// Return the cumulative count of desktop frames stepped by this runtime.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert_eq!(rt.frames_rendered(), 0);
    /// ```
    pub fn frames_rendered(&self) -> u64 {
        self.frame.frames_rendered
    }

    /// Return `true` when window close or exit has been requested.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert!(!rt.exit_requested());
    /// ```
    pub fn exit_requested(&self) -> bool {
        self.frame.exit_requested
    }

    /// Tell who draws the frame of the window. A browser tab has its own buttons to close it.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); rt.set_window_chrome(oblikovati_gui::GuiWindowChrome::Browser);
    /// ```
    pub fn set_window_chrome(&mut self, chrome: oblikovati_gui::GuiWindowChrome) {
        self.frame.window_chrome = chrome;
    }

    /// Return whether automatic startup software-update checks are enabled.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.auto_update_check();
    /// ```
    pub fn auto_update_check(&self) -> bool {
        self.frame.auto_update_check
    }

    /// Enable or disable automatic startup software-update checks.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); rt.set_auto_update_check(false);
    /// ```
    pub fn set_auto_update_check(&mut self, enabled: bool) {
        self.frame.auto_update_check = enabled;
    }

    /// Return whether surface-normal diagnostic shading is enabled.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert!(!rt.normal_debug());
    /// ```
    pub fn normal_debug(&self) -> bool {
        self.frame.normal_debug
    }

    /// Return the `(face_colors, edge_colors)` mesh diagnostic flags.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.mesh_colors();
    /// ```
    pub fn mesh_colors(&self) -> (bool, bool) {
        self.frame.mesh_colors
    }

    /// Take and clear the scene-dirty flag indicating a GPU scene upload is required.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.take_scene_dirty();
    /// ```
    pub fn take_scene_dirty(&mut self) -> bool {
        let dirty = self.frame.scene_dirty;
        if dirty {
            self.frame.scene_dirty = false;
        }
        dirty
    }

    /// Return `true` when a pending workspace camera update has not yet been uploaded to the GPU.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.camera_dirty());
    /// ```
    pub fn camera_dirty(&self) -> bool {
        self.frame.camera_dirty
    }

    /// Take and clear the camera-dirty flag indicating a GPU camera upload is required.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.take_camera_dirty();
    /// ```
    pub fn take_camera_dirty(&mut self) -> bool {
        std::mem::take(&mut self.frame.camera_dirty)
    }

    /// Stage a live [`ViewportCamera`] pose back into the active workspace document so saves persist it.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _ = rt.take_camera_dirty();
    /// rt.sync_viewport_camera(oblikovati_viewport::ViewportCamera::default().isometric());
    /// ```
    pub fn sync_viewport_camera(&mut self, camera: ViewportCamera) {
        if self.frame.camera_dirty || camera == self.current_camera {
            return;
        }
        let shown = self.workspace.camera();
        let state = super::view_tools::optics::camera_of_picture(&camera, shown);
        let projection = oblikovati_workspace::CameraState::resolve_projection(
            state.orthographic,
            self.workspace.camera_projection(),
        );
        *self.workspace.camera_mut() = state;
        self.workspace.set_camera_projection(projection);
        self.current_camera = camera;
    }

    /// Build the live `AccessKit` window frame semantics snapshot for screen readers and UI automation.
    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    pub(crate) fn frame_semantics(
        &self,
        extent: [u32; 2],
    ) -> crate::accessibility::frame::FrameSemantics {
        let width = f64::from(extent[0].max(1));
        crate::accessibility::frame::FrameSemantics {
            title: self.frame.window_title.clone(),
            maximized: self.frame.window_maximized,
            enabled: true,
            bounds: Some([
                [width - 138.0, 0.0, width - 92.0, 32.0],
                [width - 92.0, 0.0, width - 46.0, 32.0],
                [width - 46.0, 0.0, width, 32.0],
            ]),
            focused: None,
            prompt: self.frame.close_prompt.clone(),
            ui_nodes: self.collect_ui_nodes(extent),
        }
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    fn collect_ui_nodes(
        &self,
        extent: [u32; 2],
    ) -> Vec<super::accessibility_nodes::UiAccessibleNode> {
        let mut nodes = self.base_ui_nodes(extent);
        if let Some(prompt) = &self.frame.close_prompt {
            let kind = close_prompt_kind(prompt);
            let freq = self.frame.prompt_preferences.frequency(kind).label();
            append_close_prompt_text_nodes(&mut nodes, prompt, freq);
        }
        nodes
    }

    #[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
    fn base_ui_nodes(&self, extent: [u32; 2]) -> Vec<super::accessibility_nodes::UiAccessibleNode> {
        if !self.frame.accessible_widgets.is_empty() {
            return super::accessibility_ui::collect_gui_widgets_ui_nodes(
                &self.frame.accessible_widgets,
            );
        }
        super::accessibility_legacy::collect_runtime_fallback_nodes(
            &self.shell,
            &self.frame.browser_rows,
            &self.status_message,
            extent,
        )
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
        self.append_shell_accessibility_nodes(&mut tree, extent);
        tree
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

    /// Return the active modal save-changes close prompt snapshot, if one is open.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.close_prompt().is_none());
    /// ```
    pub fn close_prompt(&self) -> Option<&oblikovati_gui::GuiClosePrompt> {
        self.frame.close_prompt.as_ref()
    }

    /// Answer the active modal save-changes close prompt from accessibility or tests.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// rt.answer_close_prompt(oblikovati_gui::GuiClosePromptChoice::Cancel);
    /// ```
    pub fn answer_close_prompt(&mut self, choice: oblikovati_gui::GuiClosePromptChoice) {
        let is_exit = self
            .frame
            .close_prompt
            .as_ref()
            .is_some_and(|p| p.title == "Exit environment");
        if is_exit && choice == oblikovati_gui::GuiClosePromptChoice::ContinueSketch {
            self.consume_once_prompt(oblikovati_foundation::ApplicationPrompt::ExitEnvironment);
        }
        self.shell.answer_close_prompt(choice);
    }

    /// Trigger a non-blocking one-shot startup update check when `auto_update_check` is enabled.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.run_startup_update_check_if_enabled();
    /// ```
    pub fn run_startup_update_check_if_enabled(&mut self) -> bool {
        if !self.frame.auto_update_check || self.frame.startup_update_checked {
            return false;
        }
        self.frame.startup_update_checked = true;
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
        self.load_startup_projects(projects)?;
        self.persist_active_project();
        for doc_path in documents {
            self.workspace
                .open_document(&doc_path, &self.version, &mut self.guids)
                .map_err(|e| format!("{}: {e}", doc_path.display()))?;
        }
        self.sync_display_from_workspace()?;
        Ok(())
    }

    fn load_startup_projects(&mut self, projects: Vec<PathBuf>) -> Result<(), String> {
        let mut loaded = Vec::with_capacity(projects.len());
        for project in projects.into_iter().rev() {
            self.workspace
                .load_project_file(&project)
                .map_err(|e| format!("{}: {e}", project.display()))?;
            if let Some(mut p) = super::template_catalog::shown_project(self.workspace.project()) {
                p.active = false;
                loaded.push(p);
            }
        }
        loaded.reverse();
        if let Some(first) = loaded.first_mut() {
            first.active = true;
            self.frame.known_projects = loaded;
        }
        Ok(())
    }

    fn persist_active_project(&self) {
        let Some(project_file) = self.workspace.project().file().map(Path::to_path_buf) else {
            return;
        };
        if let Some(options) = self.frame.prompt_prefs_path.as_deref() {
            let _ = super::prompt_preferences::save_section(
                options,
                "active_project_file",
                &project_file,
            );
        }
    }
    /// The number that the API and the GUI give to the active document.
    pub(crate) fn active_document_number(&self) -> Option<u64> {
        self.workspace.active_document_id().map(|id| id.raw())
    }

    /// Queue a raw [`ViewportEvent`] for processing on the next frame step.
    ///
    /// # Example
    /// ```no_run
    /// fn push(rt: &mut oblikovati_head::runtime::DesktopRuntime<oblikovati_workspace::MemoryDocumentFiles>, ev: oblikovati_viewport::ViewportEvent) { rt.push_viewport_event(ev); }
    /// ```
    pub fn push_viewport_event(&mut self, event: ViewportEvent) {
        self.frame.pending_events.push(event);
    }

    pub(crate) fn sync_window_extent(&mut self, extent: [u32; 2]) {
        self.frame.pick.extent = Some(extent);
        self.workspace
            .set_window_frame(i64::from(extent[0]), i64::from(extent[1]));
    }
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn append_close_prompt_text_nodes(
    nodes: &mut Vec<super::accessibility_nodes::UiAccessibleNode>,
    prompt: &oblikovati_gui::GuiClosePrompt,
    frequency_label: &str,
) {
    use super::accessibility_nodes::UiAccessibleNode;
    use accesskit::Role;
    let [x0, y0, x1, _y1] = prompt.bounds.map(f64::from);
    let right = x1.max(x0 + 280.0);
    let message = [x0, y0, right, y0 + 24.0];
    nodes.push(UiAccessibleNode::new(&prompt.message, Role::Label, message));
    let frequency = [x0, y0 + 24.0, right, y0 + 48.0];
    nodes.push(UiAccessibleNode::new(
        frequency_label,
        Role::ComboBox,
        frequency,
    ));
}

#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos", test))]
fn close_prompt_kind(
    prompt: &oblikovati_gui::GuiClosePrompt,
) -> oblikovati_foundation::ApplicationPrompt {
    if prompt.title == "Exit environment" {
        oblikovati_foundation::ApplicationPrompt::ExitEnvironment
    } else {
        oblikovati_foundation::ApplicationPrompt::SaveChanges
    }
}

fn is_project_path(path: &Path) -> bool {
    let expected = PROJECT_FILE_EXTENSION.trim_start_matches('.');
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case(expected))
}
