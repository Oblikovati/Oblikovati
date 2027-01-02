// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate topology-aware extended Work Plane features during ordered Part replay (#3918).

use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_lineage::BodyLineageIndex,
    body_resolution::{resolve_body_face, resolve_body_frame_origin},
};
use crate::kernel::{
    EvaluationFailure, NamedSolid, PartKernelEvaluator,
    body_queries::attached_place::{AttachedPlace, place_on_edge, place_on_face},
    prism::named::work_point_queries::{
        MeetingCurve, MeetingSurface, curve_meetings, edges_centroid, face_centroid,
        surface_normal_line,
    },
};
use crate::{
    document_sketch::SketchFrameTopologyOrigin,
    feature::{
        FeatureId,
        ucs::UcsDefinition,
        work_axis::{WorkAxisConstruction, WorkAxisLine},
        work_geometry::{WorkGeometryError, WorkGeometryEvaluation},
        work_plane::{
            WorkPlaneEdgeReference, WorkPlaneExtendedDefinition, WorkPlaneExtendedResolver,
            WorkPlaneFaceReference, WorkPlaneReference, WorkPlaneReferenceExt, WorkPlaneResolver,
            WorkPlaneSurfaceReference, WorkPlaneTopologyRef,
        },
        work_point::{CentroidSource, PointAttachment, WorkPointDefinition},
    },
    history::DocumentSnapshot,
    sketch::SketchPlane,
};
use martensite_tkbrep::topods::Shape;
use std::collections::BTreeMap;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_work_plane_extended(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        id: FeatureId,
        definition: &WorkPlaneExtendedDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let feature = require_work_plane_feature(snapshot, id)?;
        let checked = feature.validate_plane_metadata();
        checked.map_err(|cause| PartFeatureFailure::Metadata(Box::new(cause)))?;
        let resolver = self.work_geometry_resolver(snapshot, backend);
        let plane = feature.grounded_or(|| definition.evaluate(&snapshot.parameters, &resolver));
        let plane = plane.map_err(|cause| PartFeatureFailure::Datum(Box::new(cause)))?;
        self.datums
            .insert_evaluated_plane(id, feature, plane)
            .map_err(|cause| PartFeatureFailure::Datum(Box::new(cause)))
    }

    pub(super) fn evaluate_work_axis(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        id: FeatureId,
        definition: &WorkAxisConstruction,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let resolver = self.work_geometry_resolver(snapshot, backend);
        let axis = definition.evaluate(&snapshot.parameters, &resolver);
        let axis = axis.map_err(|cause| PartFeatureFailure::Datum(Box::new(cause)))?;
        self.datums.insert_evaluated_axis(id, axis);
        Ok(())
    }

    pub(super) fn evaluate_work_point(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        id: FeatureId,
        definition: &WorkPointDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let failed = |cause| PartFeatureFailure::Datum(Box::new(cause));
        let resolver = self.work_geometry_resolver(snapshot, backend);
        if let Some(attachment) = definition.attachment() {
            let place = resolver.attached_place(attachment).map_err(failed)?;
            self.datums.insert_attached_point(id, place);
            return Ok(());
        }
        let point = definition.evaluate(&snapshot.parameters, &resolver);
        self.datums
            .insert_evaluated_point(id, point.map_err(failed)?);
        Ok(())
    }

    pub(super) fn evaluate_ucs(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        id: FeatureId,
        definition: &UcsDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let frame = definition.evaluate(&self.work_geometry_resolver(snapshot, backend));
        let frame = frame.map_err(|cause| PartFeatureFailure::Datum(Box::new(cause)))?;
        self.datums.insert_evaluated_ucs(id, frame);
        Ok(())
    }

    fn work_geometry_resolver<'a>(
        &'a self,
        snapshot: &'a DocumentSnapshot,
        backend: &'a PartKernelEvaluator<'a>,
    ) -> PartWorkPlaneResolver<'a> {
        PartWorkPlaneResolver {
            snapshot,
            datums: &self.datums,
            bodies: &self.bodies,
            lineage: &self.body_lineage,
            backend,
        }
    }
}

struct PartWorkPlaneResolver<'a> {
    snapshot: &'a DocumentSnapshot,
    datums: &'a WorkGeometryEvaluation,
    bodies: &'a BTreeMap<super::body_lineage::BodySlot, NamedSolid>,
    lineage: &'a BodyLineageIndex,
    backend: &'a PartKernelEvaluator<'a>,
}

impl PartWorkPlaneResolver<'_> {
    /// Name the feature that does not give the geometry now. The bytes of the key tell the user
    /// nothing (#4432).
    fn lost_source(
        &self,
        source: FeatureId,
        key: &[u8],
        cause: &impl std::fmt::Display,
    ) -> WorkGeometryError {
        let feature = self.snapshot.work_geometry.get(source).ok();
        let name = feature.map_or("a deleted feature", |feature| feature.name());
        let why = match self.lineage.candidates(source).next() {
            None => "the feature is suppressed or has no body".to_owned(),
            Some(_) => {
                let bytes = format!("reference {key:?}, ");
                cause.to_string().replacen(&bytes, "", 1)
            }
        };
        WorkGeometryError::BodyReference(format!(
            "expected a face, an edge, or a vertex of {name}: {why}"
        ))
    }
}

impl PartWorkPlaneResolver<'_> {
    fn edge_shape(&self, edge: &WorkPlaneTopologyRef) -> Result<Shape, WorkGeometryError> {
        resolve_body_entity(self, edge.source(), edge.key(), |body| {
            self.backend.edge_shape(body, edge.key())
        })
    }

    fn face_shape(&self, face: &WorkPlaneFaceReference) -> Result<Shape, WorkGeometryError> {
        resolve_body_entity(self, face.source(), face.key(), |body| {
            self.backend.face_shape(body, face.key())
        })
    }
}

impl WorkPlaneResolver for PartWorkPlaneResolver<'_> {
    fn axis(&self, feature: FeatureId) -> Result<WorkAxisLine, WorkGeometryError> {
        self.datums.axis(feature)
    }
    fn plane(&self, feature: FeatureId) -> Result<SketchPlane, WorkGeometryError> {
        WorkPlaneResolver::plane(self.datums, feature)
    }
    fn face(&self, reference: &WorkPlaneFaceReference) -> Result<SketchPlane, WorkGeometryError> {
        let plane = resolve_body_face(self.bodies, self.lineage, self.backend, reference);
        plane.map_err(|cause| self.lost_source(reference.source(), reference.key(), &cause))
    }
    fn point(&self, feature: FeatureId) -> Result<[f64; 3], WorkGeometryError> {
        self.datums.point(feature)
    }
    fn ucs(
        &self,
        feature: FeatureId,
    ) -> Result<crate::feature::ucs::ResolvedUcs, WorkGeometryError> {
        self.datums.ucs(feature)
    }
    fn topology_origin(
        &self,
        reference: &SketchFrameTopologyOrigin,
    ) -> Result<[f64; 3], WorkGeometryError> {
        let place = resolve_body_frame_origin(self.bodies, self.lineage, self.backend, reference);
        place.map_err(|cause| self.lost_source(reference.source(), reference.key(), &cause))
    }
}

impl WorkPlaneExtendedResolver for PartWorkPlaneResolver<'_> {
    fn topology_vertex(
        &self,
        reference: &WorkPlaneTopologyRef,
    ) -> Result<[f64; 3], WorkGeometryError> {
        resolve_body_entity(self, reference.source(), reference.key(), |body| {
            self.backend.resolve_topology_point(body, reference.key())
        })
    }

    fn topology_edge(
        &self,
        reference: &WorkPlaneTopologyRef,
    ) -> Result<WorkAxisLine, WorkGeometryError> {
        resolve_body_entity(self, reference.source(), reference.key(), |body| {
            self.backend.resolve_straight_edge(body, reference.key())
        })
    }

    fn edge_axis(&self, edge: &WorkPlaneTopologyRef) -> Result<WorkAxisLine, WorkGeometryError> {
        resolve_body_entity(self, edge.source(), edge.key(), |body| {
            self.backend.resolve_edge_axis(body, edge.key())
        })
    }

    fn edge_midpoint(&self, edge: &WorkPlaneTopologyRef) -> Result<[f64; 3], WorkGeometryError> {
        resolve_body_entity(self, edge.source(), edge.key(), |body| {
            self.backend.resolve_edge_midpoint(body, edge.key())
        })
    }

    fn face_center(
        &self,
        surface: &WorkPlaneSurfaceReference,
    ) -> Result<[f64; 3], WorkGeometryError> {
        resolve_body_entity(self, surface.face.source(), surface.face.key(), |body| {
            self.backend.resolve_face_center(body, surface.face.key())
        })
    }

    fn centroid(&self, source: &CentroidSource) -> Result<[f64; 3], WorkGeometryError> {
        let center = match source {
            CentroidSource::Edges(edges) => {
                let edges = edges.iter().map(|edge| self.edge_shape(edge));
                edges_centroid(&edges.collect::<Result<Vec<_>, _>>()?)
            }
            CentroidSource::Face(surface) => face_centroid(&self.face_shape(&surface.face)?),
        };
        center.map_err(WorkGeometryError::BodyReference)
    }

    fn attached_place(
        &self,
        attachment: &PointAttachment,
    ) -> Result<AttachedPlace, WorkGeometryError> {
        let place = match attachment {
            PointAttachment::Edge { edge, param } => place_on_edge(&self.edge_shape(edge)?, *param),
            PointAttachment::SketchCurve { curve, param } => curve
                .edge(&self.snapshot.sketches, self.datums)
                .and_then(|edge| place_on_edge(&edge, *param)),
            PointAttachment::Surface { surface, uv } => {
                place_on_face(&self.face_shape(&surface.face)?, *uv)
            }
        };
        place.map_err(WorkGeometryError::BodyReference)
    }

    fn curve_meetings(
        &self,
        curve: &WorkPlaneEdgeReference,
        entity: &WorkPlaneReference,
    ) -> Result<Vec<[f64; 3]>, WorkGeometryError> {
        let curve = match curve {
            WorkPlaneEdgeReference::TopologyEdge(edge) => {
                MeetingCurve::Edge(self.edge_shape(edge)?)
            }
            line => MeetingCurve::Line(line.resolve(self)?),
        };
        let surface = match entity {
            WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
                MeetingSurface::Face(self.face_shape(face)?)
            }
            plane => MeetingSurface::Plane(plane.clone().frame(self)?),
        };
        curve_meetings(curve, &surface).map_err(WorkGeometryError::BodyReference)
    }

    fn surface_normal_line(
        &self,
        surface: &WorkPlaneSurfaceReference,
        point: [f64; 3],
    ) -> Result<WorkAxisLine, WorkGeometryError> {
        let face = self.face_shape(&surface.face)?;
        surface_normal_line(&face, point).map_err(WorkGeometryError::BodyReference)
    }

    fn revolved_face_axis(
        &self,
        surface: &WorkPlaneSurfaceReference,
    ) -> Result<WorkAxisLine, WorkGeometryError> {
        resolve_body_entity(self, surface.face.source(), surface.face.key(), |body| {
            self.backend
                .resolve_revolved_face_axis(body, surface.face.key())
        })
    }

    fn torus_midplane(
        &self,
        surface: &WorkPlaneSurfaceReference,
    ) -> Result<SketchPlane, WorkGeometryError> {
        resolve_body_entity(self, surface.face.source(), surface.face.key(), |body| {
            self.backend
                .resolve_torus_midplane(body, surface.face.key())
        })
    }

    fn tangent_through_edge(
        &self,
        surface: &WorkPlaneSurfaceReference,
        line: WorkAxisLine,
    ) -> Result<SketchPlane, WorkGeometryError> {
        resolve_body_entity(self, surface.face.source(), surface.face.key(), |body| {
            self.backend
                .resolve_tangent_plane_through_line(body, surface.face.key(), line)
        })
    }

    fn tangent_through_point(
        &self,
        surface: &WorkPlaneSurfaceReference,
        point: [f64; 3],
    ) -> Result<SketchPlane, WorkGeometryError> {
        resolve_body_entity(self, surface.face.source(), surface.face.key(), |body| {
            self.backend
                .resolve_tangent_plane_through_point(body, surface.face.key(), point)
        })
    }

    fn tangent_parallel_to_plane(
        &self,
        surface: &WorkPlaneSurfaceReference,
        plane: SketchPlane,
    ) -> Result<SketchPlane, WorkGeometryError> {
        resolve_body_entity(self, surface.face.source(), surface.face.key(), |body| {
            self.backend
                .resolve_tangent_plane_parallel(body, surface.face.key(), plane)
        })
    }

    fn edge_normal_plane(
        &self,
        edge: &WorkPlaneTopologyRef,
        point: [f64; 3],
    ) -> Result<SketchPlane, WorkGeometryError> {
        resolve_body_entity(self, edge.source(), edge.key(), |body| {
            self.backend
                .resolve_edge_normal_plane(body, edge.key(), point)
        })
    }

    fn spatial_curve_normal_plane(
        &self,
        sketch: crate::document_sketch::DocumentSketchId,
        curve: crate::sketch::SketchEntityId,
        at_end: bool,
    ) -> Result<SketchPlane, WorkGeometryError> {
        let (origin, normal) =
            resolve_spatial_helix_endpoint(self.snapshot, sketch, curve, at_end)?;
        SketchPlane::from_origin_normal(
            origin,
            normal,
            crate::sketch::SketchPlaneOptions::default(),
        )
        .map_err(WorkGeometryError::Frame)
    }
}

fn require_work_plane_feature(
    snapshot: &DocumentSnapshot,
    id: FeatureId,
) -> Result<
    &crate::feature::AuthoredFeature<super::PartFeatureDefinition>,
    PartFeatureFailure<EvaluationFailure>,
> {
    snapshot.work_geometry.get(id).map_err(|_| {
        PartFeatureFailure::Datum(Box::new(WorkGeometryError::Unavailable {
            feature: id,
            expected: "work plane",
        }))
    })
}

fn resolve_spatial_helix_endpoint(
    snapshot: &DocumentSnapshot,
    sketch: crate::document_sketch::DocumentSketchId,
    curve: crate::sketch::SketchEntityId,
    at_end: bool,
) -> Result<([f64; 3], [f64; 3]), WorkGeometryError> {
    let err = |msg| WorkGeometryError::Frame(crate::sketch::SketchError::Definition(msg));
    let spatial = snapshot.sketches.spatial(sketch).ok_or_else(|| {
        err(format!(
            "spatial sketch {sketch:?}: expected an existing 3D sketch"
        ))
    })?;
    let helix = spatial.helix(curve).ok_or_else(|| {
        err(format!(
            "spatial sketch {sketch:?} curve {curve:?}: expected an existing helical curve"
        ))
    })?;
    helix.endpoint(at_end).map_err(err)
}

fn resolve_body_entity<T>(
    resolver: &PartWorkPlaneResolver<'_>,
    source: FeatureId,
    key: &[u8],
    query: impl Fn(&NamedSolid) -> Result<T, String>,
) -> Result<T, WorkGeometryError> {
    super::body_resolution::resolve_named_entity(
        resolver.bodies,
        resolver.lineage,
        source,
        key,
        query,
    )
    .map_err(|cause| resolver.lost_source(source, key, &cause))
}
