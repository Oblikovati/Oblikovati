// SPDX-License-Identifier: GPL-2.0-only
//! Interactive 3D Sketch Mirror tool state, viewport picking, plane preview, and apply logic.
use super::line::SpatialLineToolState;
use super::trim::pick_trim_line;
use oblikovati_gui::{
    GuiOriginPlaneKind, GuiSpatialLastCommand, GuiSpatialMirrorPickMode, GuiSpatialMirrorState,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId, sketch::SketchEntityId, spatial_sketch::SpatialMirrorPlane,
    theme::Rgba,
};
use oblikovati_viewport::ViewportDatumPlane;

pub(in crate::owner) const MIRROR_SELECT_PROMPT: &str = "Select geometry to mirror";
pub(in crate::owner) const MIRROR_PLANE_PROMPT: &str = "Select plane to mirror about";

const MIRROR_PLANE_FILL: Rgba = Rgba {
    r: 0.20,
    g: 0.56,
    b: 0.96,
    a: 0.28,
};
const MIRROR_PLANE_BORDER: Rgba = Rgba {
    r: 0.24,
    g: 0.64,
    b: 1.0,
    a: 0.90,
};

#[derive(Default)]
pub(in crate::owner) struct SpatialMirrorToolState {
    pub active: bool,
    pub pick_mode: GuiSpatialMirrorPickMode,
    pub selected_lines: Vec<(DocumentSketchId, SketchEntityId)>,
    pub selected_plane: Option<GuiOriginPlaneKind>,
}

impl SpatialMirrorToolState {
    pub(in crate::owner) fn reset_for_sketch(&mut self) {
        self.active = false;
        self.pick_mode = GuiSpatialMirrorPickMode::Select;
        self.selected_lines.clear();
        self.selected_plane = None;
    }

    pub(in crate::owner) fn status_prompt(&self) -> Option<&'static str> {
        if !self.active {
            return None;
        }
        Some(match self.pick_mode {
            GuiSpatialMirrorPickMode::Select => MIRROR_SELECT_PROMPT,
            GuiSpatialMirrorPickMode::MirrorPlane => MIRROR_PLANE_PROMPT,
        })
    }

    pub(in crate::owner) fn is_selected_line(
        &self,
        sketch_id: DocumentSketchId,
        line_id: SketchEntityId,
    ) -> bool {
        self.active && self.selected_lines.contains(&(sketch_id, line_id))
    }

    pub(in crate::owner) fn can_apply(&self) -> bool {
        self.active && !self.selected_lines.is_empty() && self.selected_plane.is_some()
    }

    pub(in crate::owner) fn gui_state(&self) -> GuiSpatialMirrorState {
        GuiSpatialMirrorState {
            active: self.active,
            pick_mode: self.pick_mode,
            selected_source_count: self.selected_lines.len(),
            selected_plane: self.selected_plane,
            can_apply: self.can_apply(),
        }
    }
}

pub(in crate::owner) fn append_mirror_plane_overlay(
    planes: &mut Vec<ViewportDatumPlane>,
    state: &SpatialLineToolState,
) {
    if !state.mirror.active {
        return;
    }
    let Some(plane_kind) = state.mirror.selected_plane else {
        return;
    };
    super::shared::push_origin_plane_datum(
        planes,
        plane_kind,
        12.0,
        MIRROR_PLANE_FILL,
        MIRROR_PLANE_BORDER,
    );
}

fn origin_mirror_plane(kind: GuiOriginPlaneKind) -> SpatialMirrorPlane {
    match kind {
        GuiOriginPlaneKind::Xy => SpatialMirrorPlane::xy(),
        GuiOriginPlaneKind::Xz => SpatialMirrorPlane::xz(),
        GuiOriginPlaneKind::Yz => SpatialMirrorPlane::yz(),
    }
}

impl_desktop_owner! {
    pub(in crate::owner) fn start_spatial_mirror(&mut self) -> bool {
        let st = self.reset_spatial_tool_state();
        st.mirror.active = true;
        st.mirror.pick_mode = GuiSpatialMirrorPickMode::Select;
        st.mirror.selected_lines.clear();
        st.mirror.selected_plane = None;
        st.last_command_was_line = false;
        st.arc.last_command = GuiSpatialLastCommand::Mirror;
        true
    }

    pub(in crate::owner) fn set_spatial_mirror_pick_mode(
        &mut self,
        mode: GuiSpatialMirrorPickMode,
    ) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        if !st.mirror.active {
            return false;
        }
        st.mirror.pick_mode = mode;
        true
    }

    pub(in crate::owner) fn pick_spatial_mirror_origin_plane(
        &mut self,
        plane: GuiOriginPlaneKind,
    ) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        if !st.mirror.active {
            return false;
        }
        st.mirror.selected_plane = Some(plane);
        st.mirror.pick_mode = GuiSpatialMirrorPickMode::MirrorPlane;
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn close_spatial_mirror(&mut self) -> bool {
        let st = &mut self.create_features.spatial_sketch.line;
        if !st.mirror.active {
            return false;
        }
        st.mirror.reset_for_sketch();
        st.pick_cue = None;
        self.part_scenes.invalidate_presentation();
        true
    }

    pub(in crate::owner) fn pick_spatial_mirror(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        ray: [[f64; 3]; 2],
        tol: f64,
    ) -> Result<bool, String> {
        if self.create_features.spatial_sketch.line.mirror.pick_mode
            != GuiSpatialMirrorPickMode::Select
        {
            return Ok(false);
        }
        let picked = {
            let session = self.workspace_session(document)?;
            let Some(spatial) = session.snapshot().sketches.spatial(sketch_id) else {
                return Ok(false);
            };
            let sketch_name = spatial.name().unwrap_or("3D Sketch").to_owned();
            pick_trim_line(spatial, ray, tol).map(|(line_id, _)| (line_id, sketch_name))
        };
        let Some((line_id, sketch_name)) = picked else {
            return Ok(false);
        };
        let st = &mut self.create_features.spatial_sketch.line;
        let key = (sketch_id, line_id);
        if !st.mirror.selected_lines.contains(&key) {
            st.mirror.selected_lines.push(key);
        }
        st.pick_cue = Some(format!("1. Curve ({sketch_name})"));
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }

    pub(in crate::owner) fn apply_spatial_mirror(&mut self) -> Result<bool, String> {
        let Some(document) = self.files.workspace().active_document() else {
            return Ok(false);
        };
        let Some(sketch_id) = self.active_spatial_sketch_for(document) else {
            return Ok(false);
        };
        let (plane_kind, line_ids) = {
            let st = &self.create_features.spatial_sketch.line.mirror;
            let Some(plane) = st.selected_plane else {
                return Ok(false);
            };
            let ids: Vec<SketchEntityId> = st
                .selected_lines
                .iter()
                .filter(|(sid, _)| *sid == sketch_id)
                .map(|(_, lid)| *lid)
                .collect();
            if ids.is_empty() {
                return Ok(false);
            }
            (plane, ids)
        };
        let source_count = line_ids.len();
        let mirror_plane = origin_mirror_plane(plane_kind);
        let applied =
            self.try_update_spatial_sketch(document, sketch_id, "Mirror 3D Sketch", |current, ids| {
                Ok(current
                    .mirror_lines(&line_ids, mirror_plane, || {
                        ids.allocate_sketch_entity()
                            .map_err(|cause| cause.to_string())
                    })?
                    .map(|(updated, _)| updated))
            })?;
        if applied {
            let st = &mut self.create_features.spatial_sketch.line;
            st.mirror.selected_plane = None;
            st.mirror.selected_lines.clear();
            st.mirror.pick_mode = if source_count == 1 {
                GuiSpatialMirrorPickMode::MirrorPlane
            } else {
                GuiSpatialMirrorPickMode::Select
            };
            st.pick_cue = None;
            st.last_command_was_line = false;
            st.arc.last_command = GuiSpatialLastCommand::Mirror;
            self.part_scenes.invalidate_presentation();
        }
        Ok(applied)
    }
}
