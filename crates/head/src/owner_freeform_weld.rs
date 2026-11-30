// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, vertex picking, and weld preview/commit lifecycle for Freeform Weld Vertices (#3918).
#[path = "owner_freeform_weld_mesh.rs"]
pub(super) mod mesh;

use crate::owner::*;
use mesh::{
    FreeformVertexId, FreeformVertexSample, build_freeform_box_welded_display_triangles,
    compute_weld_overrides, extract_box_control_vertices, pick_nearest_vertex,
    push_weld_overlay_markers,
};
use oblikovati_gui::{GuiFreeformWeldMode, GuiFreeformWeldState};
use oblikovati_model::feature::{
    FeatureId, freeform::FreeformPrimitive, part::PartFeatureDefinition,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::BTreeMap;

const VERTEX_PICK_TOLERANCE_CM: f64 = 1.5;

#[derive(Default)]
pub(in crate::owner) struct FreeformWeldOwnerState {
    pub(in crate::owner) mode: Option<GuiFreeformWeldMode>,
    pub(in crate::owner) tolerance_mm: f64,
    pub(in crate::owner) selected_vertices: Vec<FreeformVertexId>,
    pub(in crate::owner) welded_by_form:
        BTreeMap<(u64, FeatureId), BTreeMap<FreeformVertexId, [f64; 3]>>,
    pub(in crate::owner) welded_pairs_by_form: BTreeMap<(u64, FeatureId), usize>,
}

impl FreeformWeldOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.mode = None;
        self.selected_vertices.clear();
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
    pub(in crate::owner) fn gui_freeform_weld_state(
        &self,
        document: u64,
    ) -> Option<GuiFreeformWeldState> {
        let form_id = self.active_freeform_for(document)?;
        let state = &self.create_features.freeform.weld;
        let welded_pair_count = state
            .welded_pairs_by_form
            .get(&(document, form_id))
            .copied()
            .unwrap_or(0);
        Some(GuiFreeformWeldState {
            mode: state.mode,
            selected_vertex_count: state.selected_vertices.len(),
            welded_pair_count,
            tolerance_mm: state.tolerance_mm,
        })
    }

    pub(super) fn begin_freeform_weld(
        &mut self,
        mode: GuiFreeformWeldMode,
        tolerance_mm: f64,
    ) -> Result<bool, String> {
        if self.create_features.freeform.active_form.is_none() {
            return Ok(false);
        }
        let state = &mut self.create_features.freeform.weld;
        state.mode = Some(mode);
        state.tolerance_mm = tolerance_mm;
        state.selected_vertices.clear();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn set_freeform_weld_mode(
        &mut self,
        mode: GuiFreeformWeldMode,
        tolerance_mm: f64,
    ) -> Result<bool, String> {
        if self.create_features.freeform.active_form.is_none() {
            return Ok(false);
        }
        let state = &mut self.create_features.freeform.weld;
        state.mode = Some(mode);
        state.tolerance_mm = tolerance_mm;
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn commit_freeform_weld(&mut self) -> Result<bool, String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form else {
            return Ok(false);
        };
        let Some(mode) = self.create_features.freeform.weld.mode else {
            return Ok(false);
        };
        let selected = self.create_features.freeform.weld.selected_vertices.clone();
        if selected.len() < 2 {
            return Ok(false);
        }
        let tolerance_cm = self.create_features.freeform.weld.tolerance_mm * 0.1;
        let vertices = self.active_freeform_vertices(document, form_id)?;
        let overrides = compute_weld_overrides(mode, tolerance_cm, &vertices, &selected);
        let entry = self
            .create_features
            .freeform
            .weld
            .welded_by_form
            .entry((document, form_id))
            .or_default();
        for (id, pos) in overrides {
            entry.insert(id, pos);
        }
        *self
            .create_features
            .freeform
            .weld
            .welded_pairs_by_form
            .entry((document, form_id))
            .or_default() += 1;
        self.create_features.freeform.weld.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn cancel_freeform_weld(&mut self) -> Result<bool, String> {
        let was_active = self.create_features.freeform.weld.mode.is_some()
            || !self
                .create_features
                .freeform
                .weld
                .selected_vertices
                .is_empty();
        self.create_features.freeform.weld.clear_draft();
        if was_active {
            self.refresh_active_freeform_overlay()?;
        }
        Ok(was_active)
    }

    pub(in crate::owner) fn pick_freeform_weld_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if self.create_features.freeform.weld.mode.is_none() {
            return Ok(None);
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let vertices = self.active_freeform_vertices(document, form_id)?;
        let Some(picked) = pick_nearest_vertex(line, &vertices, VERTEX_PICK_TOLERANCE_CM) else {
            return Ok(Some(false));
        };
        let selected = &mut self.create_features.freeform.weld.selected_vertices;
        if !selected.contains(&picked) {
            selected.push(picked);
        }
        self.refresh_active_freeform_overlay()?;
        Ok(Some(true))
    }

    pub(super) fn has_freeform_weld_overlay(&self, document: u64, form_id: FeatureId) -> bool {
        let state = &self.create_features.freeform.weld;
        !state.selected_vertices.is_empty()
            || state
                .welded_by_form
                .get(&(document, form_id))
                .is_some_and(|map| !map.is_empty())
    }

    pub(super) fn effective_freeform_weld_overrides(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<BTreeMap<FreeformVertexId, [f64; 3]>, String> {
        let state = &self.create_features.freeform.weld;
        let mut combined = state
            .welded_by_form
            .get(&(document, form_id))
            .cloned()
            .unwrap_or_default();
        if let Some(mode) = state.mode
            && state.selected_vertices.len() >= 2
        {
            let vertices = self.active_freeform_vertices(document, form_id)?;
            let tolerance_cm = state.tolerance_mm * 0.1;
            let preview =
                compute_weld_overrides(mode, tolerance_cm, &vertices, &state.selected_vertices);
            for (id, pos) in preview {
                combined.insert(id, pos);
            }
        }
        Ok(combined)
    }

    pub(super) fn build_freeform_box_with_welds(
        &self,
        (document, form_id, primitive_index): (u64, FeatureId, usize),
        plane: &oblikovati_model::sketch::SketchPlane,
        spec: &oblikovati_model::feature::freeform::FreeformBoxSpec,
        (smooth, translucent): (bool, bool),
    ) -> Result<Vec<ViewportTriangle>, String> {
        let overrides = self.effective_freeform_weld_overrides(document, form_id)?;
        Ok(build_freeform_box_welded_display_triangles(
            plane,
            spec,
            smooth,
            translucent,
            primitive_index,
            &overrides,
        ))
    }

    pub(super) fn append_freeform_weld_overlay(
        &self,
        document: u64,
        form_id: FeatureId,
        out: &mut Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        let state = &self.create_features.freeform.weld;
        let Some(mode) = state.mode else {
            return Ok(());
        };
        if state.selected_vertices.is_empty() {
            return Ok(());
        }
        let vertices = self.active_freeform_vertices(document, form_id)?;
        push_weld_overlay_markers(out, &vertices, &state.selected_vertices, mode);
        Ok(())
    }

    fn active_freeform_vertices(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<Vec<FreeformVertexSample>, String> {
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
        let empty = BTreeMap::new();
        let committed = self
            .create_features
            .freeform
            .weld
            .welded_by_form
            .get(&(document, form_id))
            .unwrap_or(&empty);
        let mut all_vertices = Vec::new();
        for (prim_idx, primitive) in def.primitives().iter().enumerate() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                all_vertices.extend(extract_box_control_vertices(
                    prim_idx, &plane, spec, committed,
                ));
            }
        }
        Ok(all_vertices)
    }
}
