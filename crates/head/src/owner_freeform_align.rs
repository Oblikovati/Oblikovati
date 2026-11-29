// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, vertex/symmetry-plane picking, and alignment preview/commit lifecycle (#3918).
use super::align_mesh::{
    AlignPlaneFrame, AlignTransform, SYMMETRY_HIGHLIGHT_COLOR, SymmetryPlaneQuad,
    TARGET_PLANE_COLOR, VERTEX_HIGHLIGHT_COLOR, compute_plane_align_transform,
    compute_vertex_align_transform, extract_box_control_vertices, extract_box_symmetry_planes,
    pick_nearest_symmetry_plane, pick_nearest_vertex, push_target_plane_indicator,
    push_vertex_marker,
};
use super::mesh::push_world_quad;
use crate::owner::*;
use oblikovati_gui::{
    GuiFreeformAlignAction, GuiFreeformAlignMode, GuiFreeformAlignSelector, GuiFreeformAlignState,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    FeatureId, freeform::FreeformPrimitive, part::PartFeatureDefinition,
    work_plane::WorkPlaneOrigin,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::BTreeMap;

#[derive(Default)]
pub(in crate::owner) struct FreeformAlignOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) mode: GuiFreeformAlignMode,
    pub(in crate::owner) active_selector: GuiFreeformAlignSelector,
    pub(in crate::owner) selected_vertex: Option<[f64; 3]>,
    pub(in crate::owner) selected_symmetry: Option<SymmetryPlaneQuad>,
    pub(in crate::owner) target_plane: Option<AlignPlaneFrame>,
    pub(in crate::owner) flip: bool,
    pub(in crate::owner) committed_by_form: BTreeMap<(u64, FeatureId), (AlignTransform, usize)>,
}

impl FreeformAlignOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.mode = GuiFreeformAlignMode::Vertex;
        self.active_selector = GuiFreeformAlignSelector::Geometry;
        self.selected_vertex = None;
        self.selected_symmetry = None;
        self.target_plane = None;
        self.flip = false;
    }

    pub(super) fn geometry_selected(&self) -> bool {
        match self.mode {
            GuiFreeformAlignMode::Vertex => self.selected_vertex.is_some(),
            GuiFreeformAlignMode::SymmetryPlane => self.selected_symmetry.is_some(),
        }
    }

    pub(super) fn geometry_label(&self) -> Option<String> {
        match self.mode {
            GuiFreeformAlignMode::Vertex => self.selected_vertex.map(|_| "Vertex".to_string()),
            GuiFreeformAlignMode::SymmetryPlane => self
                .selected_symmetry
                .as_ref()
                .map(|q| q.frame.label.to_string()),
        }
    }

    pub(super) fn preview_delta(&self) -> Option<AlignTransform> {
        if !self.active {
            return None;
        }
        let target = self.target_plane.as_ref()?;
        match self.mode {
            GuiFreeformAlignMode::Vertex => {
                let vertex = self.selected_vertex?;
                Some(compute_vertex_align_transform(vertex, target, self.flip))
            }
            GuiFreeformAlignMode::SymmetryPlane => {
                let sym = self.selected_symmetry.as_ref()?;
                Some(compute_plane_align_transform(&sym.frame, target, self.flip))
            }
        }
    }

    pub(super) fn preview_valid(&self) -> bool {
        self.preview_delta().is_some()
    }
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn gui_freeform_align_state(
        &self,
        document: u64,
    ) -> Option<GuiFreeformAlignState> {
        let form_id = self.active_freeform_for(document)?;
        let state = &self.create_features.freeform.align;
        let committed_alignment_count = state
            .committed_by_form
            .get(&(document, form_id))
            .map_or(0, |(_, count)| *count);
        Some(GuiFreeformAlignState {
            active: state.active,
            mode: state.mode,
            active_selector: state.active_selector,
            geometry_selected: state.geometry_selected(),
            geometry_label: state.geometry_label(),
            target_plane_label: state
                .target_plane
                .as_ref()
                .map(|plane| plane.label.to_string()),
            flip: state.flip,
            preview_valid: state.preview_valid(),
            committed_alignment_count,
        })
    }

    pub(super) fn freeform_align_command(
        &mut self,
        action: GuiFreeformAlignAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformAlignAction::Begin => {
                if self.create_features.freeform.active_form.is_none() {
                    return Ok(false);
                }
                let align = &mut self.create_features.freeform.align;
                align.clear_draft();
                align.active = true;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformAlignAction::SetMode(mode) => {
                let align = &mut self.create_features.freeform.align;
                if align.active && align.mode != mode {
                    align.mode = mode;
                    align.active_selector = GuiFreeformAlignSelector::Geometry;
                    align.selected_vertex = None;
                    align.selected_symmetry = None;
                    align.target_plane = None;
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(false)
            }
            GuiFreeformAlignAction::SetActiveSelector(selector) => {
                self.create_features.freeform.align.active_selector = selector;
                Ok(false)
            }
            GuiFreeformAlignAction::PickOriginPlane(kind) => {
                self.pick_freeform_align_origin_plane(kind)
            }
            GuiFreeformAlignAction::ToggleFlip => {
                let align = &mut self.create_features.freeform.align;
                if align.active {
                    align.flip = !align.flip;
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(false)
            }
            GuiFreeformAlignAction::Commit => self.commit_freeform_align(),
            GuiFreeformAlignAction::Cancel => {
                let was_active = self.create_features.freeform.align.active;
                self.create_features.freeform.align.clear_draft();
                if was_active {
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(was_active)
            }
        }
    }

    fn pick_freeform_align_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.align.active {
            return Ok(false);
        }
        let origin = match kind {
            GuiOriginPlaneKind::Xy => WorkPlaneOrigin::XY,
            GuiOriginPlaneKind::Xz => WorkPlaneOrigin::XZ,
            GuiOriginPlaneKind::Yz => WorkPlaneOrigin::YZ,
        };
        let frame = AlignPlaneFrame::from_sketch_plane(&origin.plane(), kind.label());
        self.create_features.freeform.align.target_plane = Some(frame);
        self.create_features.freeform.align.active_selector = GuiFreeformAlignSelector::TargetPlane;
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    fn commit_freeform_align(&mut self) -> Result<bool, String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form else {
            return Ok(false);
        };
        let Some(delta) = self.create_features.freeform.align.preview_delta() else {
            return Ok(false);
        };
        let entry = self
            .create_features
            .freeform
            .align
            .committed_by_form
            .entry((document, form_id))
            .or_insert_with(|| (AlignTransform::identity(), 0));
        entry.0 = delta.compose(&entry.0);
        entry.1 += 1;
        self.create_features.freeform.align.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(in crate::owner) fn pick_freeform_align_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        let align = &self.create_features.freeform.align;
        if !align.active || align.active_selector != GuiFreeformAlignSelector::Geometry {
            return Ok(None);
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let mode = align.mode;
        let committed = self.committed_freeform_align_transform(document, form_id);
        match mode {
            GuiFreeformAlignMode::Vertex => {
                let vertices = self.freeform_control_vertices(document, form_id, &committed)?;
                let Some(picked) = pick_nearest_vertex(line, &vertices) else {
                    return Ok(Some(false));
                };
                let align = &mut self.create_features.freeform.align;
                align.selected_vertex = Some(picked);
                align.active_selector = GuiFreeformAlignSelector::TargetPlane;
            }
            GuiFreeformAlignMode::SymmetryPlane => {
                let planes = self.freeform_symmetry_planes(document, form_id, &committed)?;
                let Some(picked) = pick_nearest_symmetry_plane(line, &planes) else {
                    return Ok(Some(false));
                };
                let align = &mut self.create_features.freeform.align;
                align.selected_symmetry = Some(picked);
                align.active_selector = GuiFreeformAlignSelector::TargetPlane;
            }
        }
        self.refresh_active_freeform_overlay()?;
        Ok(Some(true))
    }

    pub(super) fn committed_freeform_align_transform(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> AlignTransform {
        self.create_features
            .freeform
            .align
            .committed_by_form
            .get(&(document, form_id))
            .map_or_else(AlignTransform::identity, |(tx, _)| *tx)
    }

    pub(super) fn effective_freeform_align_transform(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> AlignTransform {
        let base = self.committed_freeform_align_transform(document, form_id);
        match self.create_features.freeform.align.preview_delta() {
            Some(delta) => delta.compose(&base),
            None => base,
        }
    }

    pub(super) fn has_freeform_align_overlay(&self, document: u64, form_id: FeatureId) -> bool {
        let state = &self.create_features.freeform.align;
        state.active
            || state
                .committed_by_form
                .get(&(document, form_id))
                .is_some_and(|(_, count)| *count > 0)
    }

    pub(super) fn append_freeform_align_overlay(
        &self,
        _document: u64,
        _form_id: FeatureId,
        out: &mut Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        let state = &self.create_features.freeform.align;
        if !state.active {
            return Ok(());
        }
        let delta = state
            .preview_delta()
            .unwrap_or_else(AlignTransform::identity);
        if let Some(vertex) = state.selected_vertex {
            push_vertex_marker(out, delta.apply_point(vertex), 0.22, VERTEX_HIGHLIGHT_COLOR);
        }
        if let Some(sym) = &state.selected_symmetry {
            let corners = sym.corners.map(|c| delta.apply_point(c));
            push_world_quad(out, corners, SYMMETRY_HIGHLIGHT_COLOR);
        }
        if let Some(target) = &state.target_plane {
            push_target_plane_indicator(out, target, 4.5, TARGET_PLANE_COLOR);
        }
        Ok(())
    }

    fn freeform_control_vertices(
        &self,
        document: u64,
        form_id: FeatureId,
        transform: &AlignTransform,
    ) -> Result<Vec<[f64; 3]>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok(Vec::new());
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok(Vec::new());
        };
        let mut vertices = Vec::new();
        for primitive in def.primitives() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                vertices.extend(extract_box_control_vertices(&plane, spec, transform));
            }
        }
        Ok(vertices)
    }

    fn freeform_symmetry_planes(
        &self,
        document: u64,
        form_id: FeatureId,
        transform: &AlignTransform,
    ) -> Result<Vec<SymmetryPlaneQuad>, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok(Vec::new());
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok(Vec::new());
        };
        let mut planes = Vec::new();
        for primitive in def.primitives() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                planes.extend(extract_box_symmetry_planes(&plane, spec, transform));
            }
        }
        Ok(planes)
    }
}
