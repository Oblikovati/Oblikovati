// SPDX-License-Identifier: GPL-2.0-only
//! DesktopOwner state, picking, preview, and in-session persistence for Freeform Add Distance (#3918).
#[path = "owner_freeform_add_distance_mesh.rs"]
mod geometry;

use super::mesh::{build_box_control_cage, local_to_world};
use crate::owner::*;
use geometry::{
    build_distance_annotation_triangles, closest_point_to_ray, compute_distance_annotation,
};
use oblikovati_gui::{
    GuiFreeformAddDistanceAction, GuiFreeformAddDistancePick, GuiFreeformAddDistancePickTarget,
    GuiFreeformAddDistancePreview, GuiFreeformAddDistancePreviewState,
    GuiFreeformAddDistanceRequest, GuiFreeformDistanceAnnotation, GuiFreeformEntityFilter,
    GuiOriginPlaneKind,
};
use oblikovati_model::feature::{
    FeatureId,
    freeform::FreeformPrimitive,
    part::PartFeatureDefinition,
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};
use oblikovati_viewport::{ViewportScene, ViewportTriangle};
use std::collections::BTreeMap;

pub(in crate::owner) struct FreeformAddDistancePreview {
    pub(super) request: GuiFreeformAddDistanceRequest,
    result: Result<GuiFreeformDistanceAnnotation, String>,
}

#[derive(Default)]
pub(in crate::owner) struct FreeformAddDistanceOwnerState {
    pub(in crate::owner) active: bool,
    pub(in crate::owner) pick_target: GuiFreeformAddDistancePickTarget,
    pub(in crate::owner) filter: GuiFreeformEntityFilter,
    pub(in crate::owner) picked_entity: Option<([f64; 3], String)>,
    pub(in crate::owner) picked_plane: Option<(WorkPlaneReference, String)>,
    pub(in crate::owner) pick_seq: u64,
    pub(in crate::owner) pick: Option<GuiFreeformAddDistancePick>,
    pub(in crate::owner) preview: Option<FreeformAddDistancePreview>,
    pub(in crate::owner) annotations:
        BTreeMap<(u64, FeatureId), Vec<GuiFreeformDistanceAnnotation>>,
}

impl FreeformAddDistanceOwnerState {
    pub(super) fn clear_draft(&mut self) {
        self.active = false;
        self.pick_target = GuiFreeformAddDistancePickTarget::Entity;
        self.picked_entity = None;
        self.picked_plane = None;
        self.preview = None;
    }

    fn reset_after_commit(&mut self) {
        self.pick_target = GuiFreeformAddDistancePickTarget::Entity;
        self.picked_entity = None;
        self.picked_plane = None;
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
    pub(in crate::owner) fn gui_freeform_add_distance_preview(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformAddDistancePreviewState> {
        let preview = self
            .create_features
            .freeform
            .add_distance
            .preview
            .as_ref()?;
        (preview.request.document == document && preview.request.generation == generation).then(
            || GuiFreeformAddDistancePreviewState {
                request: preview.request.clone(),
                result: match &preview.result {
                    Ok(ann) => GuiFreeformAddDistancePreview::Ready {
                        distance_cm: ann.distance_cm,
                    },
                    Err(cause) => GuiFreeformAddDistancePreview::Failed(cause.clone()),
                },
            },
        )
    }

    pub(in crate::owner) fn gui_freeform_add_distance_pick(
        &self,
        document: u64,
        generation: u64,
    ) -> Option<GuiFreeformAddDistancePick> {
        self.create_features
            .freeform
            .add_distance
            .pick
            .as_ref()
            .filter(|pick| pick.document == document && pick.generation == generation)
            .cloned()
    }

    pub(in crate::owner) fn gui_freeform_distance_annotations(
        &self,
        document: u64,
    ) -> Vec<GuiFreeformDistanceAnnotation> {
        let Some(form_id) = self.active_freeform_for(document) else {
            return Vec::new();
        };
        self.create_features
            .freeform
            .add_distance
            .annotations
            .get(&(document, form_id))
            .cloned()
            .unwrap_or_default()
    }

    pub(super) fn active_form_distance_annotation_triangles(
        &self,
        document: u64,
        form_id: FeatureId,
    ) -> Vec<ViewportTriangle> {
        let Some(list) = self
            .create_features
            .freeform
            .add_distance
            .annotations
            .get(&(document, form_id))
        else {
            return Vec::new();
        };
        let mut tris = Vec::with_capacity(list.len() * 16);
        for ann in list {
            tris.extend(build_distance_annotation_triangles(
                ann.point_world_cm,
                ann.plane_point_world_cm,
            ));
        }
        tris
    }

    pub(super) fn freeform_add_distance_command(
        &mut self,
        action: GuiFreeformAddDistanceAction,
    ) -> Result<bool, String> {
        match action {
            GuiFreeformAddDistanceAction::Open => {
                let state = &mut self.create_features.freeform.add_distance;
                state.active = true;
                state.pick_target = GuiFreeformAddDistancePickTarget::Entity;
                state.filter = GuiFreeformEntityFilter::All;
                state.picked_entity = None;
                state.picked_plane = None;
                state.preview = None;
                Ok(false)
            }
            GuiFreeformAddDistanceAction::SetPickTarget(target) => {
                self.create_features.freeform.add_distance.pick_target = target;
                Ok(false)
            }
            GuiFreeformAddDistanceAction::SetFilter(filter) => {
                self.create_features.freeform.add_distance.filter = filter;
                Ok(false)
            }
            GuiFreeformAddDistanceAction::PickOriginPlane(kind) => {
                self.pick_freeform_add_distance_origin_plane(kind)
            }
            GuiFreeformAddDistanceAction::Preview(request) => {
                self.preview_freeform_add_distance(&request)
            }
            GuiFreeformAddDistanceAction::Commit(request) => {
                self.commit_freeform_add_distance(&request)
            }
            GuiFreeformAddDistanceAction::Clear => {
                self.create_features.freeform.add_distance.clear_draft();
                self.refresh_active_freeform_overlay()?;
                Ok(false)
            }
        }
    }

    pub(in crate::owner) fn pick_freeform_add_distance_geometry(
        &mut self,
        document: u64,
        line: [[f64; 3]; 2],
    ) -> Result<Option<bool>, String> {
        if !self.create_features.freeform.add_distance.active {
            return Ok(None);
        }
        if self.create_features.freeform.add_distance.pick_target
            != GuiFreeformAddDistancePickTarget::Entity
        {
            return Ok(Some(false));
        }
        let candidates = self.active_freeform_candidate_points(document)?;
        let Some(point_cm) = closest_point_to_ray(&candidates, line) else {
            return Ok(Some(false));
        };
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let label = match self.create_features.freeform.add_distance.filter {
            GuiFreeformEntityFilter::All | GuiFreeformEntityFilter::Point => "Point".to_string(),
            other => other.label().to_string(),
        };
        let state = &mut self.create_features.freeform.add_distance;
        state.picked_entity = Some((point_cm, label.clone()));
        state.pick_seq += 1;
        state.pick = Some(GuiFreeformAddDistancePick {
            document,
            generation,
            sequence: state.pick_seq,
            entity: Some((point_cm, label)),
            plane: None,
        });
        Ok(Some(true))
    }

    fn pick_freeform_add_distance_origin_plane(
        &mut self,
        kind: GuiOriginPlaneKind,
    ) -> Result<bool, String> {
        if !self.create_features.freeform.add_distance.active {
            return Ok(false);
        }
        let document = self.active_document_id()?;
        let generation = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?
            .generation();
        let origin = match kind {
            GuiOriginPlaneKind::Xy => WorkPlaneOrigin::XY,
            GuiOriginPlaneKind::Xz => WorkPlaneOrigin::XZ,
            GuiOriginPlaneKind::Yz => WorkPlaneOrigin::YZ,
        };
        let plane_ref = WorkPlaneReference::Origin(origin);
        let label = kind.label().to_string();
        let state = &mut self.create_features.freeform.add_distance;
        state.picked_plane = Some((plane_ref.clone(), label.clone()));
        state.pick_seq += 1;
        state.pick = Some(GuiFreeformAddDistancePick {
            document,
            generation,
            sequence: state.pick_seq,
            entity: None,
            plane: Some((plane_ref, label)),
        });
        Ok(true)
    }

    fn preview_freeform_add_distance(
        &mut self,
        request: &GuiFreeformAddDistanceRequest,
    ) -> Result<bool, String> {
        let plane = self.resolve_freeform_plane_ref(request.document, &request.plane)?;
        let result = compute_distance_annotation(
            request.entity_point_cm,
            &plane,
            &request.entity_label,
            &request.plane_label,
        );
        match &result {
            Ok(ann) => {
                let mut triangles = self.active_form_overlay_triangles(request.document)?;
                triangles.extend(build_distance_annotation_triangles(
                    ann.point_world_cm,
                    ann.plane_point_world_cm,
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
        self.create_features.freeform.add_distance.preview = Some(FreeformAddDistancePreview {
            request: request.clone(),
            result,
        });
        Ok(false)
    }

    fn commit_freeform_add_distance(
        &mut self,
        request: &GuiFreeformAddDistanceRequest,
    ) -> Result<bool, String> {
        let Some(form_id) = self.active_freeform_for(request.document) else {
            return Err("freeform add distance: no active form".into());
        };
        let plane = self.resolve_freeform_plane_ref(request.document, &request.plane)?;
        let ann = compute_distance_annotation(
            request.entity_point_cm,
            &plane,
            &request.entity_label,
            &request.plane_label,
        )?;
        let state = &mut self.create_features.freeform.add_distance;
        state
            .annotations
            .entry((request.document, form_id))
            .or_default()
            .push(ann);
        state.reset_after_commit();
        self.refresh_active_freeform_overlay()?;
        Ok(true)
    }

    fn active_freeform_candidate_points(&self, document: u64) -> Result<Vec<[f64; 3]>, String> {
        let Some(form_id) = self.active_freeform_for(document) else {
            return Ok(Vec::new());
        };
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
        let mut points = Vec::new();
        for primitive in def.primitives() {
            match primitive {
                FreeformPrimitive::Box(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    let (verts, _) = build_box_control_cage(spec);
                    for v in verts {
                        points.push(local_to_world(&plane, spec.center_cm, v));
                    }
                }
                FreeformPrimitive::Plane(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    let hx = spec.length_cm * 0.5;
                    let hy = spec.width_cm * 0.5;
                    for (x, y) in [(-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy), (0.0, 0.0)] {
                        points.push(local_to_world(&plane, spec.center_cm, [x, y, 0.0]));
                    }
                }
                FreeformPrimitive::Sphere(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    let r = spec.radius_cm;
                    for p in [[r, 0.0, 0.0], [-r, 0.0, 0.0], [0.0, r, 0.0], [0.0, 0.0, r]] {
                        points.push(local_to_world(&plane, spec.center_cm, p));
                    }
                }
                FreeformPrimitive::Cylinder(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    let r = spec.radius_cm;
                    for p in [[r, 0.0, spec.height_cm], [-r, 0.0, spec.height_cm]] {
                        points.push(local_to_world(&plane, spec.center_cm, p));
                    }
                }
                FreeformPrimitive::Torus(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    let r = spec.radius_cm;
                    for p in [[r, 0.0, 0.0], [-r, 0.0, 0.0], [0.0, r, 0.0]] {
                        points.push(local_to_world(&plane, spec.center_cm, p));
                    }
                }
                FreeformPrimitive::Quadball(spec) => {
                    let plane = self.resolve_freeform_plane_ref(document, &spec.plane)?;
                    let r = spec.radius_cm;
                    for p in [[r, 0.0, 0.0], [-r, 0.0, 0.0], [0.0, r, 0.0], [0.0, 0.0, r]] {
                        points.push(local_to_world(&plane, spec.center_cm, p));
                    }
                }
            }
        }
        Ok(points)
    }
}
