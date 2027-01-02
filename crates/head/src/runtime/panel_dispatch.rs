// SPDX-License-Identifier: GPL-2.0-only
//! Declarative bounded-context panel and shell-action dispatch for [`DesktopRuntime`].

use super::{
    DesktopRuntime, shape_primitives::sketch_plane,
    shell_actions::spatial_delete::DELETE_IN_SPATIAL_SKETCH, sketch_transform_session::PASTE,
    sketch_window::SELECT_ALL,
};
use oblikovati_command_core::{ModelItem, SelectorKind, ToolLaunchMode};
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{DrawingPanelKind, GuiOriginPlaneKind, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

/// Move is a session with prompts about constraints, and not a tool with one panel.
const SKETCH_MOVE: &str = "Sketch.Move";

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_open_declarative_panel(&mut self, command_id: &str) -> Result<bool, String> {
        if self.start_sheet_command(command_id)? || self.try_open_doc_or_part_panel(command_id) {
            return Ok(true);
        }
        if command_id == DELETE_IN_SPATIAL_SKETCH {
            return self.delete_spatial_selection().map(|()| true);
        }
        Ok(self.try_sketch_command(command_id)? || self.try_shading_command(command_id)?)
    }

    fn try_sketch_command(&mut self, command_id: &str) -> Result<bool, String> {
        match command_id {
            SKETCH_MOVE => self.begin_sketch_move(),
            PASTE => self.paste_sketch_geometry()?,
            SELECT_ALL => self.select_all_in_sketch()?,
            _ => return Ok(false),
        }
        Ok(true)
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
            if !self.tells_missing_geometry(kind) {
                self.open_part_panel(kind, ToolLaunchMode::Create);
            }
            return true;
        }
        if let Some(kind) = oblikovati_gui::ShellPanelKind::from_command_id(command_id) {
            self.open_shell_panel(kind);
            return true;
        }
        false
    }

    fn try_shading_command(&mut self, command_id: &str) -> Result<bool, String> {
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
        } else if matches!(
            action,
            GuiShellAction::ChooseSketchPlane | GuiShellAction::ChooseSketchPlaneForExtrude
        ) {
            return self.start_sketch_on_selection();
        } else {
            return false;
        }
        true
    }

    /// A work plane or a face that is already selected needs no choice in the window. False when
    /// the selection is not one plane; then the window asks for one.
    fn start_sketch_on_selection(&mut self) -> bool {
        let [item] = self.selected_model_items() else {
            return false;
        };
        let item = item.clone();
        let mut kinds = [SelectorKind::WorkPlane, SelectorKind::Face].into_iter();
        let plane = kinds.find_map(|kind| self.workspace.row_item(kind, &item).ok());
        let started = plane.is_some_and(|it| self.start_sketch_on_plane(sketch_plane(&it)).is_ok());
        if started {
            self.clear_model_selection();
        }
        started
    }

    /// The window ignores the choice of a sketch plane in a document that has no sketches, thus
    /// a typed command must tell the reason.
    pub(super) fn require_sketch_owner(&self, action: &GuiShellAction) -> Result<(), String> {
        let needs_owner = matches!(
            action,
            GuiShellAction::ChooseSketchPlane | GuiShellAction::ChooseSketchPlaneForExtrude
        );
        let kind = self
            .workspace
            .active_document()
            .map(|document| document.kind());
        match kind {
            Some(DocumentKind::Part | DocumentKind::Assembly) => Ok(()),
            _ if !needs_owner => Ok(()),
            other => Err(format!(
                "Start 2D Sketch: expected an open part or assembly, got {other:?}"
            )),
        }
    }

    /// The face or the work plane below the pointer has priority over an origin plane.
    fn start_sketch_at(&mut self, pixel: [i32; 2], origin: Option<GuiOriginPlaneKind>) {
        let face = match self.face_plane_at(pixel) {
            Ok(face) => face,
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

    fn face_plane_at(&mut self, pixel: [i32; 2]) -> Result<Option<String>, String> {
        if self.is_active_kind(DocumentKind::Assembly) {
            // An origin plane comes from the window, with the name that a sketch needs.
            return self
                .item_at(SelectorKind::WorkPlane, pixel)
                .map(|item| item.filter(|it| ModelItem::of(it).component_path().is_some()));
        }
        let face = self.pick_surface_at(pixel)?;
        let face = face.map(|found| format!("face:{}", found.face_key));
        // A visible work plane before the face or beside the model is also a place for a sketch.
        let plane = self.item_at(SelectorKind::WorkPlane, pixel)?;
        Ok(plane.or(face))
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
        let created = self.create_sketch_via_wire(plane)?;
        let _ = self.sync_display_from_workspace()?;
        let place = plane.split(':').next().unwrap_or(plane);
        self.status_message = format!("Started sketch on {place}");
        self.face_opened_sketch();
        Ok(created.sketch_index)
    }

    fn create_sketch_via_wire(
        &mut self,
        plane: &str,
    ) -> Result<oblikovati_api::wire::CreateSketchResult, String> {
        let args = oblikovati_api::wire::CreateSketchArgs {
            plane: plane.to_owned(),
            ..Default::default()
        };
        let req = serde_json::to_vec(&args)
            .map_err(|e| format!("start_sketch_on_plane {plane:?}: encode error: {e}"))?;
        let mut no_cap = || Err("start_sketch_on_plane: viewport capture unavailable".to_owned());
        let method = oblikovati_api::wire::METHOD_SKETCH_CREATE;
        let reply = self
            .dispatch_wire(method, &req, &mut no_cap)
            .map_err(|e| e.0)?;
        serde_json::from_slice(&reply)
            .map_err(|e| format!("start_sketch_on_plane {plane:?}: decode error: {e}"))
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
        GuiShellAction::StartSketchOnDatum(plane) => Some(plane.clone()),
        _ => None,
    }
}
