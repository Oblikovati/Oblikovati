// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, edge/loop picking, and crease/uncrease lifecycle for Freeform Crease Edges (#3918).
use super::crease_mesh::{
    FreeformEdgeId, FreeformEdgeSegment, compute_edge_loop, extract_box_control_edges,
    pick_nearest_edge, push_crease_overlay_triangles,
};
use crate::owner::*;
use oblikovati_gui::{GuiFreeformCreaseMode, GuiFreeformCreaseState};
use oblikovati_model::feature::{
    FeatureId, freeform::FreeformPrimitive, part::PartFeatureDefinition,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::{BTreeMap, BTreeSet};

const EDGE_PICK_TOLERANCE_CM: f64 = 1.5;

type FreeformEdgeTopology = (Vec<FreeformEdgeSegment>, BTreeMap<usize, Vec<[usize; 4]>>);

#[derive(Default)]
pub(in crate::owner) struct FreeformCreaseOwnerState {
    pub(in crate::owner) mode: Option<GuiFreeformCreaseMode>,
    pub(in crate::owner) selected_edges: BTreeSet<FreeformEdgeId>,
    pub(in crate::owner) loop_selected: bool,
    pub(in crate::owner) creased_by_form: BTreeMap<(u64, FeatureId), BTreeSet<FreeformEdgeId>>,
}

impl FreeformCreaseOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.mode = None;
        self.selected_edges.clear();
        self.loop_selected = false;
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
    pub(in crate::owner) fn gui_freeform_crease_state(
        &self,
        document: u64,
    ) -> Option<GuiFreeformCreaseState> {
        let form_id = self.active_freeform_for(document)?;
        let state = &self.create_features.freeform.crease;
        let creased_edge_count = state
            .creased_by_form
            .get(&(document, form_id))
            .map_or(0, BTreeSet::len);
        Some(GuiFreeformCreaseState {
            mode: state.mode,
            selected_edge_count: state.selected_edges.len(),
            loop_selected: state.loop_selected,
            creased_edge_count,
        })
    }

    pub(super) fn begin_freeform_crease(
        &mut self,
        mode: GuiFreeformCreaseMode,
    ) -> Result<bool, String> {
        if self.create_features.freeform.active_form.is_none() {
            return Ok(false);
        }
        self.create_features.freeform.crease.mode = Some(mode);
        self.create_features.freeform.crease.selected_edges.clear();
        self.create_features.freeform.crease.loop_selected = false;
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn commit_freeform_crease(&mut self) -> Result<bool, String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form else {
            return Ok(false);
        };
        let Some(mode) = self.create_features.freeform.crease.mode else {
            return Ok(false);
        };
        let selected: Vec<FreeformEdgeId> = self
            .create_features
            .freeform
            .crease
            .selected_edges
            .iter()
            .copied()
            .collect();
        if selected.is_empty() {
            return Ok(false);
        }
        let entry = self
            .create_features
            .freeform
            .crease
            .creased_by_form
            .entry((document, form_id))
            .or_default();
        match mode {
            GuiFreeformCreaseMode::Crease => {
                for id in selected {
                    entry.insert(id);
                }
            }
            GuiFreeformCreaseMode::Uncrease => {
                for id in selected {
                    entry.remove(&id);
                }
            }
        }
        self.create_features.freeform.crease.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn cancel_freeform_crease(&mut self) -> Result<bool, String> {
        let was_active = self.create_features.freeform.crease.mode.is_some()
            || !self
                .create_features
                .freeform
                .crease
                .selected_edges
                .is_empty();
        self.create_features.freeform.crease.clear_draft();
        if was_active {
            self.refresh_active_freeform_overlay()?;
        }
        Ok(was_active)
    }

    pub(in crate::owner) fn pick_freeform_crease_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        let Some(mode) = self.create_features.freeform.crease.mode else {
            return Ok(None);
        };
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let (edges, _) = self.active_freeform_edges_and_quads(document, form_id)?;
        let eligible: Vec<FreeformEdgeSegment> = match mode {
            GuiFreeformCreaseMode::Crease => edges,
            GuiFreeformCreaseMode::Uncrease => {
                let creased = self
                    .create_features
                    .freeform
                    .crease
                    .creased_by_form
                    .get(&(document, form_id));
                edges
                    .into_iter()
                    .filter(|e| creased.is_some_and(|set| set.contains(&e.id)))
                    .collect()
            }
        };
        let Some(picked) = pick_nearest_edge(line, &eligible, EDGE_PICK_TOLERANCE_CM) else {
            return Ok(Some(false));
        };
        let state = &mut self.create_features.freeform.crease;
        state.selected_edges.insert(picked);
        state.loop_selected = false;
        self.refresh_active_freeform_overlay()?;
        Ok(Some(true))
    }

    pub(in crate::owner) fn double_click_freeform_crease_at(
        &mut self,
        pixel: [i32; 2],
        window: &dyn crate::HeadWindow,
    ) -> Result<bool, String> {
        let Some(mode) = self.create_features.freeform.crease.mode else {
            return Ok(false);
        };
        let Some((document, form_id)) = self.create_features.freeform.active_form else {
            return Ok(false);
        };
        let line = window.view_line(pixel)?;
        let (edges, quads_by_prim) = self.active_freeform_edges_and_quads(document, form_id)?;
        let eligible: Vec<FreeformEdgeSegment> = match mode {
            GuiFreeformCreaseMode::Crease => edges,
            GuiFreeformCreaseMode::Uncrease => {
                let creased = self
                    .create_features
                    .freeform
                    .crease
                    .creased_by_form
                    .get(&(document, form_id));
                edges
                    .into_iter()
                    .filter(|e| creased.is_some_and(|set| set.contains(&e.id)))
                    .collect()
            }
        };
        let Some(picked) = pick_nearest_edge(line, &eligible, EDGE_PICK_TOLERANCE_CM) else {
            return Ok(false);
        };
        let Some(quads) = quads_by_prim.get(&picked.0) else {
            return Ok(false);
        };
        let loop_ids = compute_edge_loop(quads, picked.0, (picked.1, picked.2));
        let state = &mut self.create_features.freeform.crease;
        state.selected_edges.clear();
        for id in loop_ids {
            if mode == GuiFreeformCreaseMode::Crease
                || state
                    .creased_by_form
                    .get(&(document, form_id))
                    .is_some_and(|set| set.contains(&id))
            {
                state.selected_edges.insert(id);
            }
        }
        state.loop_selected = state.selected_edges.len() > 1;
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(super) fn has_freeform_crease_overlay(&self, document: u64, form_id: FeatureId) -> bool {
        let state = &self.create_features.freeform.crease;
        !state.selected_edges.is_empty()
            || state
                .creased_by_form
                .get(&(document, form_id))
                .is_some_and(|set| !set.is_empty())
    }

    pub(super) fn append_freeform_crease_overlay(
        &self,
        document: u64,
        form_id: FeatureId,
        out: &mut Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        if !self.has_freeform_crease_overlay(document, form_id) {
            return Ok(());
        }
        let (edges, _) = self.active_freeform_edges_and_quads(document, form_id)?;
        let state = &self.create_features.freeform.crease;
        let empty = BTreeSet::new();
        let creased = state
            .creased_by_form
            .get(&(document, form_id))
            .unwrap_or(&empty);
        push_crease_overlay_triangles(out, &edges, creased, &state.selected_edges);
        Ok(())
    }

    pub(super) fn active_freeform_edges_and_quads(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<FreeformEdgeTopology, String> {
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok((Vec::new(), BTreeMap::new()));
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok((Vec::new(), BTreeMap::new()));
        };
        let mut all_edges = Vec::new();
        let mut quads_by_prim = BTreeMap::new();
        for (prim_idx, primitive) in def.primitives().iter().enumerate() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                let (edges, quads) = extract_box_control_edges(prim_idx, &plane, spec);
                all_edges.extend(edges);
                quads_by_prim.insert(prim_idx, quads);
            }
        }
        Ok((all_edges, quads_by_prim))
    }
}
