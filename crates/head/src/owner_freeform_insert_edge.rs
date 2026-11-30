// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, edge picking, green loop preview, and committed grid lines for Freeform Insert Edge (#3918).
#[path = "owner_freeform_insert_edge_mesh.rs"]
mod geometry;

use super::mesh::{SUBDIVISION_LINE_COLOR, build_box_control_cage, local_to_world};
use crate::owner::*;
use geometry::{
    EdgeSegment, INSERT_EDGE_PREVIEW_COLOR, InsertedEdgeLoop, build_insert_edge_triangles,
    closest_edge_to_ray, compute_inserted_edge_loop, extract_cage_edges,
};
use oblikovati_gui::{
    GuiFreeformInsertEdgeAction, GuiFreeformInsertEdgePick, GuiFreeformInsertEdgePreview,
    GuiFreeformInsertEdgePreviewState, GuiFreeformInsertEdgeRequest,
};
use oblikovati_model::feature::{
    FeatureId, freeform::FreeformPrimitive, part::PartFeatureDefinition,
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};
use std::collections::BTreeMap;

type FreeformBoxCage = (
    Vec<[f64; 3]>,
    Vec<[usize; 4]>,
    oblikovati_model::sketch::SketchPlane,
    [f64; 2],
);

pub(in crate::owner) struct FreeformInsertEdgePreview {
    pub(super) request: GuiFreeformInsertEdgeRequest,
    result: Result<InsertedEdgeLoop, String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformInsertEdgeOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformInsertEdgePick>,
    pub(in crate::owner) preview: Option<FreeformInsertEdgePreview>,
    pub(in crate::owner) inserted_loops: BTreeMap<(u64, FeatureId), Vec<Vec<EdgeSegment>>>,
}

impl FreeformInsertEdgeOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.preview = None;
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
    pub(in crate::owner) fn gui_freeform_insert_edge_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformInsertEdgePreviewState> {
        let preview = self.create_features.freeform.insert_edge.preview.as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformInsertEdgePreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok((segments, centroid_cm)) => GuiFreeformInsertEdgePreview::Ready {
                        segment_count: segments.len(),
                        centroid_cm: *centroid_cm,
                    },
                    Err(cause) => GuiFreeformInsertEdgePreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_insert_edge_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformInsertEdgePick> {
        self.create_features
            .freeform
            .insert_edge
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(super) fn active_form_inserted_edge_triangles(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Vec<ViewportTriangle> {
        let Some(loops) = self
            .create_features
            .freeform
            .insert_edge
            .inserted_loops
            .get(&(document, form_id))
        else {
            return Vec::new();
        };
        let mut tris = Vec::new();
        for segments in loops {
            tris.extend(build_insert_edge_triangles(
                segments,
                0.032,
                SUBDIVISION_LINE_COLOR,
            ));
        }
        tris
    }

    pub(super) fn freeform_insert_edge_command(
        &mut self,
        action: GuiFreeformInsertEdgeAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformInsertEdgeAction::Open => {
                let state = &mut self.create_features.freeform.insert_edge;
                state.active = true;
                state.preview = None;
                Ok(false)
            }
            GuiFreeformInsertEdgeAction::Preview(request) => {
                self.preview_freeform_insert_edge(&request)
            }
            GuiFreeformInsertEdgeAction::Commit(request) => {
                self.commit_freeform_insert_edge(&request)
            }
            GuiFreeformInsertEdgeAction::Clear => {
                self.create_features.freeform.insert_edge.clear_draft();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_insert_edge_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.insert_edge.active {
            return Ok(None);
        }
        let Some((verts, quads, plane, center_cm)) = self.active_freeform_box_cage(document)?
        else {
            return Ok(Some(false));
        };
        let edges = extract_cage_edges(&verts, &quads, |p| local_to_world(&plane, center_cm, p));
        let Some(edge) = closest_edge_to_ray(&edges, line) else {
            return Ok(Some(false));
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let state = &mut self.create_features.freeform.insert_edge;
        state.pick_seq += 1;
        state.pick = Some(GuiFreeformInsertEdgePick {
            document,
            generation,
            sequence: state.pick_seq,
            edge,
        });
        Ok(Some(true))
    }

    fn preview_freeform_insert_edge(
        &mut self,
        request: &GuiFreeformInsertEdgeRequest,
    ) -> Result<bool, String> {
        let result = self.compute_request_loop(request);
        match &result {
            Ok((segments, _)) => {
                let mut triangles = self.active_form_overlay_triangles(request.document)?;
                triangles.extend(build_insert_edge_triangles(
                    segments,
                    0.042,
                    INSERT_EDGE_PREVIEW_COLOR,
                ));
                let scene = ViewportScene {
                    background: self.part_background(),
                    triangles,
                };
                let kind = super::super::owner_extrusion_preview::PreviewKind::Additive;
                self.extrusion_preview = Some((request.document, request.generation, scene, kind));
                self.part_scenes.invalidate_presentation();
            }
            Err(_) => {
                self.refresh_active_freeform_overlay()?;
            }
        }
        self.create_features.freeform.insert_edge.preview = Some(FreeformInsertEdgePreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_insert_edge(
        &mut self,
        request: &GuiFreeformInsertEdgeRequest,
    ) -> Result<bool, String> {
        let Some(form_id) = self.active_freeform_for(request.document) else {
            return Err("freeform insert edge: no active form".into());
        };
        let (segments, _) = self.compute_request_loop(request)?;
        let state = &mut self.create_features.freeform.insert_edge;
        state
            .inserted_loops
            .entry((request.document, form_id))
            .or_default()
            .push(segments);
        state.clear_draft();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    fn compute_request_loop(
        &self,
        request: &GuiFreeformInsertEdgeRequest,
    ) -> Result<InsertedEdgeLoop, String> {
        let Some((verts, quads, plane, center_cm)) =
            self.active_freeform_box_cage(request.document)?
        else {
            return Err("no active freeform cage available for Insert Edge".into());
        };
        compute_inserted_edge_loop(
            &verts,
            &quads,
            |p| local_to_world(&plane, center_cm, p),
            request.edge.edge_index,
            request.location,
            request.side,
            request.mode,
        )
    }

    fn active_freeform_box_cage(&self, document: u64) -> Result<Option<FreeformBoxCage>, String> {
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(None);
        };
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let Ok(feature) = session.snapshot().work_geometry.get(form_id) else {
            return Ok(None);
        };
        let PartFeatureDefinition::Freeform(def) = feature.definition() else {
            return Ok(None);
        };
        for primitive in def.primitives() {
            if let FreeformPrimitive::Box(spec) = primitive {
                let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                let (verts, quads) = build_box_control_cage(spec);
                return Ok(Some((verts, quads, plane, spec.center_cm)));
            }
        }
        Ok(None)
    }
}
