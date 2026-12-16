// SPDX-License-Identifier: GPL-2.0-only
//! Declarative bounded-context panel and shell-action dispatch for [`DesktopRuntime`].

use super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DrawingPanelKind, GuiOriginPlaneKind, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_open_declarative_panel(&mut self, command_id: &str) -> Result<bool, String> {
        if self.try_open_doc_or_part_panel(command_id) {
            return Ok(true);
        }
        self.try_open_sketch_or_surface_panel(command_id)
    }

    fn try_open_doc_or_part_panel(&mut self, command_id: &str) -> bool {
        if let Some(kind) = DrawingPanelKind::from_command_id(command_id) {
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
        if let Some(kind) = oblikovati_gui::ShellPanelKind::from_command_id(command_id) {
            self.open_shell_panel(kind);
            return true;
        }
        false
    }

    fn try_open_sketch_or_surface_panel(&mut self, command_id: &str) -> Result<bool, String> {
        if let Some(kind) = oblikovati_gui::SketchPanelKind::from_command_id(command_id) {
            self.open_sketch_panel(kind, ToolLaunchMode::Create);
            return Ok(true);
        }
        if let Some(kind) = oblikovati_gui::Sketch3DPanelKind::from_command_id(command_id) {
            self.open_sketch3d_panel(kind, ToolLaunchMode::Create);
            return Ok(true);
        }
        if let Some(kind) = oblikovati_gui::SurfacingPanelKind::from_command_id(command_id) {
            self.open_surfacing_panel(kind, ToolLaunchMode::Create)?;
            return Ok(true);
        }
        Ok(false)
    }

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
        if self.try_document_shell_action(action) {
            return;
        }
        if let Some(plane) = sketch_plane_from_shell_action(action) {
            self.start_sketch_or_status(&plane);
            return;
        }
        if let GuiShellAction::EditDrawingDetailProperties(req) = action {
            self.edit_drawing_view_or_status(&req.view_name);
            return;
        }
        if let Some(kind) = drawing_panel_from_shell_action(action) {
            self.open_drawing_panel(kind, ToolLaunchMode::Create);
        }
    }

    fn edit_drawing_view_or_status(&mut self, view_name: &str) {
        if let Err(err) = self.edit_drawing_view(view_name) {
            self.status_message = err;
        }
    }

    fn start_sketch_or_status(&mut self, plane: &str) {
        if let Err(err) = self.start_sketch_on_plane(plane) {
            self.status_message = err;
        }
    }

    /// Start a 2D sketch on an origin plane (`XY`/`XZ`/`YZ`) or custom work plane (`Work Plane1` / `plane/<id>`) (#4301).
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_head::runtime::DesktopRuntime;
    /// # use oblikovati_workspace::MemoryDocumentFiles;
    /// let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    /// let _idx = rt.start_sketch_on_plane("XY");
    /// ```
    pub fn start_sketch_on_plane(&mut self, plane: &str) -> Result<i64, String> {
        let req = serde_json::to_vec(&oblikovati_api::wire::CreateSketchArgs {
            plane: plane.to_owned(),
            ..Default::default()
        })
        .map_err(|err| format!("start_sketch_on_plane {plane:?}: encode error: {err}"))?;
        let mut no_cap = || Err("start_sketch_on_plane: viewport capture unavailable".to_owned());
        let reply = self
            .dispatch_wire(
                oblikovati_api::wire::METHOD_SKETCH_CREATE,
                &req,
                &mut no_cap,
            )
            .map_err(|err| err.0)?;
        let created: oblikovati_api::wire::CreateSketchResult = serde_json::from_slice(&reply)
            .map_err(|err| format!("start_sketch_on_plane {plane:?}: decode error: {err}"))?;
        let _ = self.sync_display_from_workspace()?;
        self.status_message = format!("Started sketch on {plane}");
        Ok(created.sketch_index)
    }
}

fn origin_plane_name(kind: GuiOriginPlaneKind) -> &'static str {
    match kind {
        GuiOriginPlaneKind::Xy => "XY",
        GuiOriginPlaneKind::Xz => "XZ",
        GuiOriginPlaneKind::Yz => "YZ",
    }
}

fn sketch_plane_from_shell_action(action: &GuiShellAction) -> Option<String> {
    match action {
        GuiShellAction::StartSketchOn(origin) => Some(origin_plane_name(*origin).to_owned()),
        GuiShellAction::StartSketchOnWorkPlane(id) => Some(format!("plane/{}", id.0)),
        GuiShellAction::StartSketchOnSelectedFace { key, .. } => Some(format!("face:{key}")),
        GuiShellAction::StartSketchAt {
            origin_plane: Some(origin),
            ..
        } => Some(origin_plane_name(*origin).to_owned()),
        _ => None,
    }
}

fn drawing_panel_from_shell_action(action: &GuiShellAction) -> Option<DrawingPanelKind> {
    match action {
        GuiShellAction::CreateDrawingBaseView(_) => Some(DrawingPanelKind::BaseView),
        GuiShellAction::CreateDrawingProjectedViews(_) => Some(DrawingPanelKind::ProjectedView),
        GuiShellAction::CreateDrawingAuxiliaryView(_) => Some(DrawingPanelKind::AuxiliaryView),
        GuiShellAction::CreateDrawingDetailView(_) => Some(DrawingPanelKind::DetailView),
        GuiShellAction::DrawingSection(_) => Some(DrawingPanelKind::SectionView),
        GuiShellAction::DrawingBreak(_) => Some(DrawingPanelKind::BreakView),
        GuiShellAction::DrawingBreakOut(_) => Some(DrawingPanelKind::BreakOutView),
        GuiShellAction::DrawingSlice(_) => Some(DrawingPanelKind::SliceView),
        GuiShellAction::DrawingOverlay(_) => Some(DrawingPanelKind::OverlayView),
        _ => None,
    }
}
