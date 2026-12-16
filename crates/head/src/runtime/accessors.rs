// SPDX-License-Identifier: GPL-2.0-only
//! Read/write state accessors for [`DesktopRuntime`].

use super::DesktopRuntime;
use oblikovati_command_core::{InteractiveTool, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::FeatureId;
use oblikovati_gui::{BrowserFeatureRow, GuiFrameEngine};
use oblikovati_viewport::{ViewportCamera, ViewportScene};
use oblikovati_workspace::{DocumentFiles, Workspace};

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
        &self.browser_rows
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
        &self.window_title
    }

    /// Return the cumulative count of desktop frames stepped by this runtime.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert_eq!(rt.frames_rendered(), 0);
    /// ```
    pub fn frames_rendered(&self) -> u64 {
        self.frames_rendered
    }

    /// Return `true` when window close or exit has been requested.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert!(!rt.exit_requested());
    /// ```
    pub fn exit_requested(&self) -> bool {
        self.exit_requested
    }

    /// Mark the runtime for clean shutdown on the next loop iteration.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); rt.request_exit();
    /// ```
    pub fn request_exit(&mut self) {
        self.exit_requested = true;
    }

    /// Return whether automatic startup software-update checks are enabled.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.auto_update_check();
    /// ```
    pub fn auto_update_check(&self) -> bool {
        self.auto_update_check
    }

    /// Enable or disable automatic startup software-update checks.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); rt.set_auto_update_check(false);
    /// ```
    pub fn set_auto_update_check(&mut self, enabled: bool) {
        self.auto_update_check = enabled;
    }

    /// Return whether surface-normal diagnostic shading is enabled.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); assert!(!rt.normal_debug());
    /// ```
    pub fn normal_debug(&self) -> bool {
        self.normal_debug
    }

    /// Return the `(face_colors, edge_colors)` mesh diagnostic flags.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.mesh_colors();
    /// ```
    pub fn mesh_colors(&self) -> (bool, bool) {
        self.mesh_colors
    }

    /// Take and clear the scene-dirty flag indicating a GPU scene upload is required.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.take_scene_dirty();
    /// ```
    pub fn take_scene_dirty(&mut self) -> bool {
        std::mem::take(&mut self.scene_dirty)
    }

    /// Return `true` when a pending workspace camera update has not yet been uploaded to the GPU.
    ///
    /// # Example
    /// ```no_run
    /// let rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// assert!(rt.camera_dirty());
    /// ```
    pub fn camera_dirty(&self) -> bool {
        self.camera_dirty
    }

    /// Take and clear the camera-dirty flag indicating a GPU camera upload is required.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.take_camera_dirty();
    /// ```
    pub fn take_camera_dirty(&mut self) -> bool {
        std::mem::take(&mut self.camera_dirty)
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
        if self.camera_dirty || camera == self.current_camera {
            return;
        }
        let state = super::scene_upload::camera_state_from_viewport(&camera);
        let projection = oblikovati_workspace::CameraState::resolve_projection(
            state.orthographic,
            self.workspace.camera_projection(),
        );
        *self.workspace.camera_mut() = state;
        self.workspace.set_camera_projection(projection);
        self.current_camera = camera;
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
        self.activate_repl_spec(spec);
        Ok(())
    }

    fn activate_repl_spec(&mut self, spec: PropertyPanelSpec) {
        self.status_message = self
            .workspace
            .repl()
            .active_tool()
            .map(|t| t.prompt().to_owned())
            .unwrap_or_else(|| spec.title.clone());
        self.shell.open_property_panel(spec);
    }

    /// Start any catalog command by ID or alias, opening [`oblikovati_gui::GenericPropertyPanel`] when interactive.
    ///
    /// # Example
    /// ```no_run
    /// let mut rt = oblikovati_head::runtime::DesktopRuntime::new(oblikovati_workspace::MemoryDocumentFiles::default(), "0.170.0").unwrap(); let _ = rt.start_command("Part.Extrude");
    /// ```
    pub fn start_command(&mut self, command_id: &str) -> Result<(), String> {
        if self.try_builtin_workspace_command(command_id)? || self.try_open_domain_panel(command_id)
        {
            return Ok(());
        }
        if let Ok(spec) = self
            .workspace
            .start_command_in_repl(command_id, ToolLaunchMode::Create)
        {
            self.activate_repl_spec(spec);
            return Ok(());
        }
        self.submit_non_panel_command(command_id)
    }

    fn try_open_domain_panel(&mut self, command_id: &str) -> bool {
        if let Some(kind) = oblikovati_gui::DrawingPanelKind::from_command_id(command_id) {
            self.open_drawing_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        if let Some(kind) = oblikovati_gui::AssemblyPanelKind::from_command_id(command_id) {
            self.open_assembly_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        if let Some(kind) = oblikovati_gui::PartPanelKind::from_command_id(command_id) {
            self.open_part_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        self.try_open_sketch3d_or_surfacing(command_id)
    }

    fn try_open_sketch3d_or_surfacing(&mut self, command_id: &str) -> bool {
        if let Some(kind) = oblikovati_gui::Sketch3DPanelKind::from_command_id(command_id) {
            self.open_sketch3d_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        if let Some(kind) = oblikovati_gui::SurfacingPanelKind::from_command_id(command_id) {
            self.open_surfacing_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        false
    }

    fn submit_non_panel_command(&mut self, command_id: &str) -> Result<(), String> {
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
}
