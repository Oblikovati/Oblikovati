// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, face-set picking, and bridge preview/commit lifecycle for Freeform Bridge (#3918).
use super::{
    bridge_mesh::{
        FINISHED_BRIDGE_COLOR, FreeformFaceId, FreeformQuadFace, SIDE1_HIGHLIGHT_COLOR,
        SIDE2_HIGHLIGHT_COLOR, extract_box_control_faces, pick_nearest_face,
        push_bridge_span_triangles, push_face_highlight,
    },
    mesh::{FREEFORM_PURPLE, FREEFORM_PURPLE_TRANSLUCENT},
};
use crate::owner::*;
use oblikovati_gui::{GuiFreeformBridgeAction, GuiFreeformBridgeSide, GuiFreeformBridgeState};
use oblikovati_model::feature::{
    FeatureId, freeform::FreeformPrimitive, part::PartFeatureDefinition,
};
use oblikovati_viewport::ViewportTriangle;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug)]
pub(in crate::owner) struct CommittedFreeformBridge {
    pub(super) side1: FreeformFaceId,
    pub(super) side2: FreeformFaceId,
    pub(super) faces: u32,
    pub(super) twists: f64,
}

pub(in crate::owner) struct FreeformBridgeOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) active_side: GuiFreeformBridgeSide,
    pub(in crate::owner) side1_faces: BTreeSet<FreeformFaceId>,
    pub(in crate::owner) side2_faces: BTreeSet<FreeformFaceId>,
    pub(in crate::owner) faces: u32,
    pub(in crate::owner) twists: f64,
    pub(in crate::owner) committed_by_form:
        BTreeMap<(u64, FeatureId), Vec<CommittedFreeformBridge>>,
}

impl Default for FreeformBridgeOwnerState {
    fn default() -> Self {
        Self {
            active: false,
            active_side: GuiFreeformBridgeSide::Side1,
            side1_faces: BTreeSet::new(),
            side2_faces: BTreeSet::new(),
            faces: 2,
            twists: 0.0,
            committed_by_form: BTreeMap::new(),
        }
    }
}

impl FreeformBridgeOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.active_side = GuiFreeformBridgeSide::Side1;
        self.side1_faces.clear();
        self.side2_faces.clear();
        self.faces = 2;
        self.twists = 0.0;
    }

    pub(super) fn preview_valid(&self) -> bool {
        self.active
            && !self.side1_faces.is_empty()
            && !self.side2_faces.is_empty()
            && self.faces >= 1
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
    pub(in crate::owner) fn gui_freeform_bridge_state(
        &self,
        document: u64,
    ) -> Option<GuiFreeformBridgeState> {
        let form_id = self.active_freeform_for(document)?;
        let state = &self.create_features.freeform.bridge;
        let committed_bridge_count = state
            .committed_by_form
            .get(&(document, form_id))
            .map_or(0, Vec::len);
        Some(GuiFreeformBridgeState {
            active: state.active,
            active_side: state.active_side,
            side1_count: state.side1_faces.len(),
            side2_count: state.side2_faces.len(),
            faces: state.faces,
            twists: state.twists,
            preview_valid: state.preview_valid(),
            committed_bridge_count,
        })
    }

    pub(super) fn freeform_bridge_command(
        &mut self,
        action: GuiFreeformBridgeAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformBridgeAction::Begin => {
                if self.create_features.freeform.active_form.is_none() {
                    return Ok(false);
                }
                let bridge = &mut self.create_features.freeform.bridge;
                bridge.clear_draft();
                bridge.active = true;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformBridgeAction::SetActiveSide(side) => {
                self.create_features.freeform.bridge.active_side = side;
                Ok(false)
            }
            GuiFreeformBridgeAction::SetFaces(faces) => {
                self.create_features.freeform.bridge.faces = faces.clamp(1, 32);
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
            GuiFreeformBridgeAction::SetTwists(twists) => {
                if twists.is_finite() {
                    self.create_features.freeform.bridge.twists = twists;
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(false)
            }
            GuiFreeformBridgeAction::Commit => self.commit_freeform_bridge(),
            GuiFreeformBridgeAction::Cancel => {
                let was_active = self.create_features.freeform.bridge.active;
                self.create_features.freeform.bridge.clear_draft();
                if was_active {
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(was_active)
            }
        }
    }

    fn commit_freeform_bridge(&mut self) -> Result<bool, String> {
        let Some((document, form_id)) = self.create_features.freeform.active_form else {
            return Ok(false);
        };
        let bridge = &mut self.create_features.freeform.bridge;
        if !bridge.preview_valid() {
            return Ok(false);
        }
        let Some(&side1) = bridge.side1_faces.iter().next() else {
            return Ok(false);
        };
        let Some(&side2) = bridge.side2_faces.iter().next() else {
            return Ok(false);
        };
        let committed = CommittedFreeformBridge {
            side1,
            side2,
            faces: bridge.faces,
            twists: bridge.twists,
        };
        bridge
            .committed_by_form
            .entry((document, form_id))
            .or_default()
            .push(committed);
        bridge.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(in crate::owner) fn pick_freeform_bridge_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.bridge.active {
            return Ok(None);
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let faces = self.freeform_control_faces(document, form_id)?;
        let Some(picked) = pick_nearest_face(line, &faces) else {
            return Ok(Some(false));
        };
        let bridge = &mut self.create_features.freeform.bridge;
        match bridge.active_side {
            GuiFreeformBridgeSide::Side1 => {
                bridge.side2_faces.remove(&picked);
                bridge.side1_faces.insert(picked);
            }
            GuiFreeformBridgeSide::Side2 => {
                bridge.side1_faces.remove(&picked);
                bridge.side2_faces.insert(picked);
            }
        }
        self.refresh_active_freeform_overlay()?;
        Ok(Some(true))
    }

    pub(super) fn has_freeform_bridge_overlay(&self, document: u64, form_id: FeatureId) -> bool {
        let state = &self.create_features.freeform.bridge;
        !state.side1_faces.is_empty()
            || !state.side2_faces.is_empty()
            || state
                .committed_by_form
                .get(&(document, form_id))
                .is_some_and(|list| !list.is_empty())
    }

    pub(super) fn append_freeform_bridge_overlay(
        &self,
        document: u64,
        form_id: FeatureId,
        out: &mut Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        if !self.has_freeform_bridge_overlay(document, form_id) {
            return Ok(());
        }
        let faces = self.freeform_control_faces(document, form_id)?;
        let by_id: BTreeMap<FreeformFaceId, &FreeformQuadFace> =
            faces.iter().map(|f| (f.id, f)).collect();
        let state = &self.create_features.freeform.bridge;
        let surface_color = if self.create_features.freeform.translucent {
            FREEFORM_PURPLE_TRANSLUCENT
        } else {
            FREEFORM_PURPLE
        };

        if let Some(committed) = state.committed_by_form.get(&(document, form_id)) {
            for item in committed {
                if let (Some(&s1), Some(&s2)) = (by_id.get(&item.side1), by_id.get(&item.side2)) {
                    push_bridge_span_triangles(
                        out,
                        s1,
                        s2,
                        item.faces,
                        item.twists,
                        surface_color,
                        false,
                    );
                }
            }
        }
        for id in &state.side1_faces {
            if let Some(&face) = by_id.get(id) {
                push_face_highlight(out, face, SIDE1_HIGHLIGHT_COLOR);
            }
        }
        for id in &state.side2_faces {
            if let Some(&face) = by_id.get(id) {
                push_face_highlight(out, face, SIDE2_HIGHLIGHT_COLOR);
            }
        }
        if state.preview_valid()
            && let (Some(&s1_id), Some(&s2_id)) = (
                state.side1_faces.iter().next(),
                state.side2_faces.iter().next(),
            )
            && let (Some(&s1), Some(&s2)) = (by_id.get(&s1_id), by_id.get(&s2_id))
        {
            push_bridge_span_triangles(out, s1, s2, state.faces, state.twists, surface_color, true);
        }
        Ok(())
    }

    pub(in crate::owner) fn append_finished_freeform_bridges(
        &self,
        document: u64,
        out: &mut Vec<ViewportTriangle>,
    ) -> Result<(), String> {
        if self.create_features.freeform.active_form.is_some() {
            return Ok(());
        }
        let entries: Vec<(FeatureId, Vec<CommittedFreeformBridge>)> = self
            .create_features
            .freeform
            .bridge
            .committed_by_form
            .iter()
            .filter(|((doc, _), list)| *doc == document && !list.is_empty())
            .map(|((_, form_id), list)| (*form_id, list.clone()))
            .collect();
        for (form_id, bridges) in entries {
            let faces = self.freeform_control_faces(document, form_id)?;
            let by_id: BTreeMap<FreeformFaceId, &FreeformQuadFace> =
                faces.iter().map(|f| (f.id, f)).collect();
            for item in &bridges {
                if let (Some(&s1), Some(&s2)) = (by_id.get(&item.side1), by_id.get(&item.side2)) {
                    push_bridge_span_triangles(
                        out,
                        s1,
                        s2,
                        item.faces,
                        item.twists,
                        FINISHED_BRIDGE_COLOR,
                        false,
                    );
                }
            }
        }
        Ok(())
    }

    fn freeform_control_faces(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Result<Vec<FreeformQuadFace>, String> {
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
        let mut all_faces = Vec::new();
        for (prim_idx, primitive) in def.primitives().iter().enumerate() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                all_faces.extend(extract_box_control_faces(prim_idx, &plane, spec));
            }
        }
        Ok(all_faces)
    }
}
