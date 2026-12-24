// SPDX-License-Identifier: GPL-2.0-only
//! Declarative bounded-context panel and shell-action dispatch for [`DesktopRuntime`].

use super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DrawingPanelKind, GuiOriginPlaneKind, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

/// Move is a session with prompts about constraints, and not a tool with one panel.
const SKETCH_MOVE: &str = "Sketch.Move";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_open_declarative_panel(&mut self, command_id: &str) -> Result<bool, String> {
        if self.start_sheet_command(command_id)? || self.try_open_doc_or_part_panel(command_id) {
            return Ok(true);
        }
        self.try_sketch_or_shading_command(command_id)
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

    fn try_sketch_or_shading_command(&mut self, command_id: &str) -> Result<bool, String> {
        if command_id == SKETCH_MOVE {
            self.begin_sketch_move();
            return Ok(true);
        }
        if let Some(kind) = self.resolve_sketch3d_panel_kind(command_id) {
            self.open_sketch3d_panel_from_command(kind);
            return Ok(true);
        }
        if let Some(mode) = super::surface_shading::shading_mode(command_id) {
            self.toggle_surface_shading(mode)?;
            return Ok(true);
        }
        if command_id == super::surface_shading::CURVATURE_COMB {
            self.toggle_curvature_combs()?;
            return Ok(true);
        }
        Ok(false)
    }

    /// Actions of the sketch plane choice and of the drawing canvas.
    pub(super) fn try_canvas_shell_action(&mut self, action: &GuiShellAction) -> bool {
        if let Some(plane) = sketch_plane_from_shell_action(action) {
            self.start_sketch_or_status(&plane);
        } else if let GuiShellAction::StartSketchAt {
            pixel,
            origin_plane,
            ..
        } = action
        {
            self.start_sketch_at(*pixel, *origin_plane);
        } else if let Some(kind) = drawing_panel_from_shell_action(action) {
            self.open_drawing_panel(kind, ToolLaunchMode::Create);
        } else {
            return false;
        }
        true
    }

    /// The face below the pointer hides an origin plane, thus the face has priority.
    fn start_sketch_at(&mut self, pixel: [i32; 2], origin: Option<GuiOriginPlaneKind>) {
        let face = match self.pick_surface_at(pixel) {
            Ok(pick) => pick.map(|found| format!("face:{}", found.face_key)),
            Err(error) => {
                self.status_message = error;
                return;
            }
        };
        match face.or(origin.map(|kind| origin_plane_name(kind).to_owned())) {
            Some(plane) => self.start_sketch_or_status(&plane),
            None => {
                self.status_message =
                    "No face or plane at this point. Select a planar face.".into();
            }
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
        let place = plane.split(':').next().unwrap_or(plane);
        self.status_message = format!("Started sketch on {place}");
        self.face_opened_sketch();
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
        _ => None,
    }
}

use super::drawing_canvas::drawing_panel_from_shell_action;
