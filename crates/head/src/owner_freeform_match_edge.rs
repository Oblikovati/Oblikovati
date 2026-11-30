// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, preview, and failure recovery for Freeform Match Edge (#3918).
use super::crease_mesh::{FreeformEdgeId, pick_nearest_edge};
use super::match_edge_mesh::{compute_achieved_tolerance_mm, push_match_edge_preview_triangles};
use crate::owner::*;
use oblikovati_gui::{
    GuiFreeformMatchEdgeAction, GuiFreeformMatchEdgeContinuity, GuiFreeformMatchEdgePickTarget,
    GuiFreeformMatchEdgeState,
};
use oblikovati_model::feature::FeatureId;
use oblikovati_viewport::ViewportTriangle;

const EDGE_PICK_TOLERANCE_CM: f64 = 1.5;
const TARGET_EDGE_PICK_TOLERANCE_CM: f64 = 1.25;

#[derive(Clone, Debug)]
pub(in crate::owner) struct SelectedTargetEdge {
    pub(crate) segments: Vec<[[f64; 3]; 2]>,
}

pub(in crate::owner) struct FreeformMatchEdgeOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_target: GuiFreeformMatchEdgePickTarget,
    pub(in crate::owner) selected_freeform_edge: Option<(FreeformEdgeId, [[f64; 3]; 2], bool)>,
    pub(in crate::owner) selected_target_edge: Option<SelectedTargetEdge>,
    pub(in crate::owner) continuity: GuiFreeformMatchEdgeContinuity,
    pub(in crate::owner) tangent_scale: f64,
    pub(in crate::owner) requested_tolerance_mm: f64,
    pub(in crate::owner) target_chain: bool,
    pub(in crate::owner) flipped: bool,
    pub(in crate::owner) commit_error: Option<String>,
}

impl Default for FreeformMatchEdgeOwnerState {
    fn default() -> Self {
        Self {
            active: false,
            pick_target: GuiFreeformMatchEdgePickTarget::FreeformEdge,
            selected_freeform_edge: None,
            selected_target_edge: None,
            continuity: GuiFreeformMatchEdgeContinuity::Tangent,
            tangent_scale: 1.0,
            requested_tolerance_mm: 0.001,
            target_chain: false,
            flipped: false,
            commit_error: None,
        }
    }
}

impl FreeformMatchEdgeOwnerState {
    pub(super) fn clear_draft(&mut self) {
        *self = Self::default();
    }

    fn achieved_tolerance_mm(&self) -> Option<f64> {
        let (_, src, _) = self.selected_freeform_edge?;
        let target = self.selected_target_edge.as_ref()?;
        Some(compute_achieved_tolerance_mm(
            self.continuity,
            src,
            &target.segments,
            self.tangent_scale,
            self.flipped,
        ))
    }

    fn preview_active(&self) -> bool {
        self.active && self.selected_freeform_edge.is_some() && self.selected_target_edge.is_some()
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
    pub(in crate::owner) fn gui_freeform_match_edge_state(
        &self,
        document: u64,
    ) -> Option<GuiFreeformMatchEdgeState> {
        let _form_id = self.active_freeform_for(document)?;
        let st = &self.create_features.freeform.match_edge;
        Some(GuiFreeformMatchEdgeState {
            active: st.active,
            pick_target: st.pick_target,
            freeform_edge_count: usize::from(st.selected_freeform_edge.is_some()),
            target_edge_count: usize::from(st.selected_target_edge.is_some()),
            continuity: st.continuity,
            tangent_scale: st.tangent_scale,
            requested_tolerance_mm: st.requested_tolerance_mm,
            achieved_tolerance_mm: st.achieved_tolerance_mm(),
            target_chain: st.target_chain,
            flipped: st.flipped,
            preview_active: st.preview_active(),
            commit_error: st.commit_error.clone(),
        })
    }

    pub(super) fn freeform_match_edge_command(
        &mut self,
        action: GuiFreeformMatchEdgeAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformMatchEdgeAction::Open => Ok(false),
            GuiFreeformMatchEdgeAction::Begin => {
                if self.create_features.freeform.active_form.is_none() {
                    return Ok(false);
                }
                self.create_features.freeform.match_edge.clear_draft();
                self.create_features.freeform.match_edge.active = true;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::SetPickTarget(target) => {
                self.create_features.freeform.match_edge.pick_target = target;
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::SetContinuity(continuity) => {
                self.create_features.freeform.match_edge.continuity = continuity;
                self.create_features.freeform.match_edge.commit_error = None;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::SetTangentScale(scale) => {
                if scale.is_finite() && scale > 0.0 {
                    self.create_features.freeform.match_edge.tangent_scale = scale;
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::SetRequestedTolerance(tol) => {
                if tol.is_finite() && tol > 0.0 {
                    self.create_features
                        .freeform
                        .match_edge
                        .requested_tolerance_mm = tol;
                }
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::SetTargetChain(enabled) => {
                self.create_features.freeform.match_edge.target_chain = enabled;
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::ToggleFlip => {
                let st = &mut self.create_features.freeform.match_edge;
                if st.selected_freeform_edge.is_some() && st.selected_target_edge.is_some() {
                    st.flipped = !st.flipped;
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::ClearEdges => {
                let st = &mut self.create_features.freeform.match_edge;
                st.selected_freeform_edge = None;
                st.pick_target = GuiFreeformMatchEdgePickTarget::FreeformEdge;
                st.commit_error = None;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::ClearTarget => {
                let st = &mut self.create_features.freeform.match_edge;
                st.selected_target_edge = None;
                st.pick_target = GuiFreeformMatchEdgePickTarget::TargetEdge;
                st.commit_error = None;
                self.refresh_active_freeform_overlay()?;
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::Commit => self.commit_freeform_match_edge(),
            GuiFreeformMatchEdgeAction::DismissFailure => {
                self.create_features.freeform.match_edge.commit_error = None;
                Ok(true)
            }
            GuiFreeformMatchEdgeAction::Cancel => {
                let was_active = self.create_features.freeform.match_edge.active;
                self.create_features.freeform.match_edge.clear_draft();
                if was_active {
                    self.refresh_active_freeform_overlay()?;
                }
                Ok(was_active)
            }
        }
    }

    fn commit_freeform_match_edge(&mut self) -> Result<bool, String> {
        let st = &mut self.create_features.freeform.match_edge;
        let Some((_, _, is_open_boundary)) = st.selected_freeform_edge else {
            return Ok(false);
        };
        if st.selected_target_edge.is_none() {
            return Ok(false);
        }
        if st.continuity == GuiFreeformMatchEdgeContinuity::Position && !is_open_boundary {
            st.commit_error = Some("Match failed".to_owned());
            return Ok(true);
        }
        st.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    pub(in crate::owner) fn pick_freeform_match_edge_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.match_edge.active {
            return Ok(None);
        }
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        match self.create_features.freeform.match_edge.pick_target {
            GuiFreeformMatchEdgePickTarget::FreeformEdge => {
                let (edges, quads_by_prim) =
                    self.active_freeform_edges_and_quads(document, form_id)?;
                let Some(picked_id) = pick_nearest_edge(line, &edges, EDGE_PICK_TOLERANCE_CM)
                else {
                    return Ok(Some(false));
                };
                let Some(seg) = edges.iter().find(|e| e.id == picked_id) else {
                    return Ok(Some(false));
                };
                let incident_quads = quads_by_prim.get(&picked_id.0).map_or(0usize, |quads| {
                    quads
                        .iter()
                        .filter(|q| {
                            (0..4).any(|k| {
                                let (u, v) = (q[k], q[(k + 1) % 4]);
                                (u.min(v), u.max(v)) == (picked_id.1, picked_id.2)
                            })
                        })
                        .count()
                });
                let is_open_boundary = incident_quads <= 1;
                let st = &mut self.create_features.freeform.match_edge;
                st.selected_freeform_edge = Some((picked_id, [seg.a, seg.b], is_open_boundary));
                st.commit_error = None;
                if st.selected_target_edge.is_none() {
                    st.pick_target = GuiFreeformMatchEdgePickTarget::TargetEdge;
                }
                self.refresh_active_freeform_overlay()?;
                Ok(Some(true))
            }
            GuiFreeformMatchEdgePickTarget::TargetEdge => {
                let Some(target) =
                    self.pick_model_target_edge(document, form_id, line, depth_window)?
                else {
                    return Ok(Some(false));
                };
                let st = &mut self.create_features.freeform.match_edge;
                st.selected_target_edge = Some(target);
                st.commit_error = None;
                self.refresh_active_freeform_overlay()?;
                Ok(Some(true))
            }
        }
    }

    fn pick_model_target_edge(
        &self,
        document: u64,
        exclude_form: FeatureId,
        line: [[f64; 3]; 2],
        depth_window: Option<f64>,
    ) -> Result<Option<SelectedTargetEdge>, String> {
        let tolerance = depth_window
            .unwrap_or(0.5)
            .max(TARGET_EDGE_PICK_TOLERANCE_CM);
        let workspace = self.files.workspace();
        let session = workspace
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let guid = workspace
            .identity(document)
            .map_err(|cause| cause.to_string())?
            .internal_name;
        let current = self.part_scenes.current(session)?;
        let mut best: Option<(f64, f64, FeatureId, Vec<u8>)> = None;
        for (feature, body) in current.ordered_body_outputs() {
            if feature == exclude_form {
                continue;
            }
            for hit in body.edge_hits_on_ray(session.history(), guid, line, tolerance)? {
                if hit.distance <= tolerance {
                    let better = best.as_ref().is_none_or(|(bd, br, _, _)| {
                        hit.distance < *bd - 1e-6
                            || ((hit.distance - *bd).abs() <= 1e-6 && hit.reach < *br)
                    });
                    if better {
                        best = Some((hit.distance, hit.reach, feature, hit.key));
                    }
                }
            }
        }
        let Some((_, _, feature, key)) = best else {
            return Ok(None);
        };
        let segments = self
            .part_scenes
            .edge_outline(session, guid, feature, &key)?;
        if segments.is_empty() {
            return Ok(None);
        }
        Ok(Some(SelectedTargetEdge { segments }))
    }

    pub(super) fn has_freeform_match_edge_overlay(&self) -> bool {
        let st = &self.create_features.freeform.match_edge;
        st.active && (st.selected_freeform_edge.is_some() || st.selected_target_edge.is_some())
    }

    pub(super) fn append_freeform_match_edge_overlay(&self, out: &mut Vec<ViewportTriangle>) {
        if !self.has_freeform_match_edge_overlay() {
            return;
        }
        let st = &self.create_features.freeform.match_edge;
        let src = st.selected_freeform_edge.map(|(_, seg, _)| seg);
        let empty = Vec::new();
        let target_segs = st
            .selected_target_edge
            .as_ref()
            .map_or(empty.as_slice(), |t| t.segments.as_slice());
        push_match_edge_preview_triangles(
            out,
            src,
            target_segs,
            st.continuity,
            st.tangent_scale,
            st.flipped,
        );
    }
}
