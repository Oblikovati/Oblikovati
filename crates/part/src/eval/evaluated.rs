// SPDX-License-Identifier: GPL-2.0-only
//! Public evaluation result facade (`EvaluatedPart`) exposing real ADR-0021 lineage,
//! analytic B-Rep picking, tessellation, HLR projection, and mass properties without leaking
//! `martensite-*` handles.

use crate::{
    feature::{
        FeatureEvaluationStatus, FeatureHealthRecord, FeatureId,
        part::{PartFeatureEvaluation, PartFeatureFailure},
        work_axis::WorkAxisLine,
        work_plane::WorkPlaneResolver,
    },
    kernel::{
        AnalyticBodyProperties, DrawingProjection, DrawingProjectionFrame, EvaluationFailure,
        NamedEdgeHit, NamedFaceMesh, NamedSolid, PrismMeshOptions, drawing_projection_solids,
    },
};
use oblikovati_foundation::{DocumentGuid, DomainError, EvaluationScope};
use oblikovati_sketch::SketchPlane;
use std::sync::{Arc, atomic::AtomicU64};

/// Evaluation statistics proving prefix reuse and zero duplicate replays.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct EvaluationStats {
    pub evaluated_features: usize,
    pub reused_prefix_features: usize,
    pub cache_hit: bool,
    pub total_service_evaluations: u64,
}

/// Read-only body summary exposed to Assembly consumers without leaking Martensite handles.
#[derive(Clone, Debug, PartialEq)]
pub struct AssemblyBodySummary {
    pub feature_id: FeatureId,
    pub output_slot: u32,
    pub body_key: Vec<u8>,
    pub properties: AnalyticBodyProperties,
}

/// Result of an analytic B-Rep ray-face pick against evaluated Part bodies.
#[derive(Clone, Debug, PartialEq)]
pub struct PickedFace {
    pub feature_id: FeatureId,
    pub output_slot: u32,
    pub face_key: Vec<u8>,
    pub depth: f64,
}

/// Complete evaluated Part snapshot backed by the real Martensite `PartFeatureEvaluation`.
#[derive(Clone)]
pub struct EvaluatedPart {
    generation: u64,
    document: DocumentGuid,
    _scope_owner: Arc<AtomicU64>,
    scope: EvaluationScope,
    evaluation: PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    stats: EvaluationStats,
}

impl EvaluatedPart {
    pub(super) fn new(
        generation: u64,
        document: DocumentGuid,
        scope_owner: Arc<AtomicU64>,
        scope: EvaluationScope,
        evaluation: PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
        stats: EvaluationStats,
    ) -> Self {
        Self {
            generation,
            document,
            _scope_owner: scope_owner,
            scope,
            evaluation,
            stats,
        }
    }

    pub(super) fn with_stats(&self, stats: EvaluationStats) -> Self {
        let mut copy = self.clone();
        copy.stats = stats;
        copy
    }

    pub const fn generation(&self) -> u64 {
        self.generation
    }

    pub const fn stats(&self) -> EvaluationStats {
        self.stats
    }

    pub(crate) fn evaluation(&self) -> &PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
        &self.evaluation
    }

    pub(crate) fn scope(&self) -> &EvaluationScope {
        &self.scope
    }

    pub(crate) fn document_guid(&self) -> DocumentGuid {
        self.document
    }

    /// Inspect ordered feature health records including quarantined failures.
    pub fn health(&self) -> &[FeatureHealthRecord<PartFeatureFailure<EvaluationFailure>>] {
        self.evaluation.health()
    }

    /// Count all live evaluated bodies across all active features and multi-body output slots.
    pub fn body_count(&self) -> usize {
        self.evaluation.ordered_bodies().count()
    }

    /// List all live `(FeatureId, output_slot)` body keys in Part replay order.
    pub fn live_body_slots(&self) -> Vec<(FeatureId, u32)> {
        self.evaluation
            .ordered_body_slots()
            .map(|(slot, _)| slot)
            .collect()
    }

    /// Read the evaluated datum `SketchPlane` for a `WorkPlane` feature.
    pub fn datum_plane(&self, feature: FeatureId) -> Result<SketchPlane, DomainError> {
        self.evaluation
            .datum_evaluation()
            .plane(feature)
            .map_err(|e| eval_err("work_plane", e))
    }

    /// Read the evaluated datum `WorkAxisLine` for a `WorkAxis` feature.
    ///
    /// # Example
    /// ```no_run
    /// fn axis(ev: &oblikovati_part::EvaluatedPart, id: oblikovati_foundation::DatumFeatureId) { let _ = ev.datum_axis(id); }
    /// ```
    pub fn datum_axis(&self, feature: FeatureId) -> Result<WorkAxisLine, DomainError> {
        self.evaluation
            .datum_evaluation()
            .axis(feature)
            .map_err(|e| eval_err("work_axis", e))
    }

    /// Read the evaluated 3D coordinates for a `WorkPoint` feature.
    ///
    /// # Example
    /// ```no_run
    /// fn pt(ev: &oblikovati_part::EvaluatedPart, id: oblikovati_foundation::DatumFeatureId) { let _ = ev.datum_point(id); }
    /// ```
    pub fn datum_point(&self, feature: FeatureId) -> Result<[f64; 3], DomainError> {
        self.evaluation
            .datum_evaluation()
            .point(feature)
            .map_err(|e| eval_err("work_point", e))
    }

    /// Format the live evaluation health string for `feature` (empty when healthy or suppressed).
    pub(crate) fn feature_health_summary(&self, feature: FeatureId) -> String {
        let Some(rec) = self.health().iter().find(|r| r.feature == feature) else {
            return String::new();
        };
        match &rec.status {
            FeatureEvaluationStatus::Healthy | FeatureEvaluationStatus::Suppressed => String::new(),
            FeatureEvaluationStatus::Failed(err) => format!("{err:?}"),
            FeatureEvaluationStatus::ConditionFailed(err) => err.to_string(),
            FeatureEvaluationStatus::Blocked { drivers } => format!("blocked by {drivers:?}"),
        }
    }

    /// Resolve the real ADR-0021 body `ReferenceKey` for `feature`.
    pub fn body_reference_key(&self, feature: FeatureId) -> Result<Vec<u8>, DomainError> {
        let body = self.require_body(feature)?;
        body.body_reference_key(&self.scope, self.document)
            .map(<[u8]>::to_vec)
            .map_err(|e| eval_err("body_reference_key", e))
    }

    /// Enumerate all real ADR-0021 face `ReferenceKey`s on `feature`'s current body.
    pub fn face_reference_keys(&self, feature: FeatureId) -> Result<Vec<Vec<u8>>, DomainError> {
        let body = self.require_body(feature)?;
        body.face_reference_keys(&self.scope, self.document)
            .map_err(|e| eval_err("face_reference_keys", e))
    }

    /// Enumerate all real ADR-0021 edge and vertex `ReferenceKey`s on `feature`'s body.
    pub fn subentity_reference_keys(
        &self,
        feature: FeatureId,
    ) -> Result<Vec<Vec<u8>>, DomainError> {
        let body = self.require_body(feature)?;
        body.subentity_reference_keys(&self.scope, self.document)
            .map_err(|e| eval_err("subentity_reference_keys", e))
    }

    /// Compute real OCCT analytic physical properties (volume, area, centroid, inertia).
    pub fn physical_properties(
        &self,
        feature: FeatureId,
    ) -> Result<AnalyticBodyProperties, DomainError> {
        let body = self.require_body(feature)?;
        let key = body
            .body_reference_key(&self.scope, self.document)
            .map_err(|e| eval_err("body_reference_key", e))?;
        body.physical_properties(&self.scope, self.document, key)
            .map_err(|e| eval_err("physical_properties", e))
    }

    /// Count evaluated solid bodies (excluding surface bodies).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert_eq!(evaluated.solid_body_count(), 0);
    /// ```
    pub fn solid_body_count(&self) -> usize {
        self.evaluation
            .ordered_bodies()
            .filter(|body| !body.is_surface())
            .count()
    }

    /// Compose every solid body (excluding surface bodies) into one unit-density system:
    /// summed volume and area, volume-weighted centroid, and parallel-axis inertia about the
    /// combined centroid. Returns `None` when the part has no solid body.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(evaluated.combined_solid_properties().unwrap().is_none());
    /// ```
    pub fn combined_solid_properties(&self) -> Result<Option<AnalyticBodyProperties>, DomainError> {
        let solids = self
            .evaluation
            .ordered_bodies()
            .filter(|body| !body.is_surface());
        crate::kernel::named_solid_part_properties(&self.scope, self.document, solids)
            .map_err(|e| eval_err("combined_solid_properties", e))
    }

    /// Compute real OCCT analytic physical properties for solid body `index` (excluding surface bodies).
    pub fn solid_body_properties(
        &self,
        index: usize,
    ) -> Result<AnalyticBodyProperties, DomainError> {
        let body = self.solid_body_at(index)?;
        let key = body
            .body_reference_key(&self.scope, self.document)
            .map_err(|e| eval_err("body_reference_key", e))?;
        body.physical_properties(&self.scope, self.document, key)
            .map_err(|e| eval_err("physical_properties", e))
    }

    /// Extract exact analytic surface geometry and trim loops for one face of solid body `index`.
    pub fn solid_face_geometry(
        &self,
        index: usize,
        face_key: &str,
        as_nurbs: bool,
    ) -> Result<oblikovati_api::wire::BodyFaceGeometryResult, DomainError> {
        let body = self.solid_body_at(index)?;
        let raw = body
            .body_face_geometry(&self.scope, self.document, face_key, as_nurbs)
            .map_err(|e| eval_err("body_face_geometry", e))?;
        Ok(super::face_wire::to_wire_face_geometry(&raw))
    }

    fn solid_body_at(&self, index: usize) -> Result<&NamedSolid, DomainError> {
        let solids: Vec<_> = self
            .evaluation
            .ordered_bodies()
            .filter(|body| !body.is_surface())
            .collect();
        solids.get(index).copied().ok_or_else(|| {
            eval_err(
                format!("body index {index}"),
                format!("0 <= index < {}", solids.len()),
            )
        })
    }

    /// Compute real OCCT analytic volumes for every live body (including multi-body outputs).
    pub fn all_body_volumes(&self) -> Result<Vec<(FeatureId, u32, f64)>, DomainError> {
        self.evaluation
            .ordered_body_slots()
            .map(|((feature_id, slot), body)| {
                let vol = body
                    .volume(&self.scope, self.document)
                    .map_err(|e| eval_err("body_volume", e))?;
                Ok((feature_id, slot, vol))
            })
            .collect()
    }

    /// Analytic B-Rep ray-face picking across all live bodies; returns `None` in empty space.
    pub fn pick_face(
        &self,
        origin: [f64; 3],
        direction: [f64; 3],
    ) -> Result<Option<PickedFace>, DomainError> {
        let mut best: Option<PickedFace> = None;
        for (slot, body) in self.evaluation.ordered_body_slots() {
            if let Some(hit) = self.pick_body_face(slot, body, [origin, direction])?
                && best.as_ref().is_none_or(|b| hit.depth < b.depth)
            {
                best = Some(hit);
            }
        }
        Ok(best)
    }

    fn pick_body_face(
        &self,
        (feature_id, output_slot): (FeatureId, u32),
        body: &NamedSolid,
        ray: [[f64; 3]; 2],
    ) -> Result<Option<PickedFace>, DomainError> {
        let hit = body
            .face_key_on_line(&self.scope, self.document, ray)
            .map_err(|e| eval_err("pick_face", e))?;
        Ok(hit.map(|(face_key, depth)| PickedFace {
            feature_id,
            output_slot,
            face_key,
            depth,
        }))
    }

    /// Analytic B-Rep ray-edge picking across all live bodies; returns `None` in empty space.
    pub fn pick_edge(
        &self,
        origin: [f64; 3],
        direction: [f64; 3],
        tolerance: f64,
    ) -> Result<Option<NamedEdgeHit>, DomainError> {
        let mut best: Option<NamedEdgeHit> = None;
        for (_, body) in self.evaluation.ordered_body_slots() {
            let hits = body
                .edge_hits_on_ray(&self.scope, self.document, [origin, direction], tolerance)
                .map_err(|e| eval_err("pick_edge", e))?;
            if let Some(hit) = hits.into_iter().next()
                && best.as_ref().is_none_or(|b| hit.distance < b.distance)
            {
                best = Some(hit);
            }
        }
        Ok(best)
    }

    /// Tessellate `feature`'s current body into uniquely named face meshes for Viewport.
    pub fn tessellate_body(
        &self,
        feature: FeatureId,
        options: PrismMeshOptions,
    ) -> Result<Vec<NamedFaceMesh>, DomainError> {
        let body = self.require_body(feature)?;
        body.named_face_meshes(&self.scope, self.document, options)
            .map_err(|e| eval_err("tessellate_body", e))
    }

    /// Project all live bodies via OCCT HLR into 2D visible/hidden curves for Drawing.
    pub fn project_hlr(
        &self,
        frame: DrawingProjectionFrame,
    ) -> Result<DrawingProjection, DomainError> {
        let bodies: Vec<&NamedSolid> = self.evaluation.ordered_bodies().collect();
        drawing_projection_solids(&self.scope, self.document, &bodies, frame)
            .map_err(|e| eval_err("project_hlr", e))
    }

    /// Compute the exact 3D bounding-box center across all live evaluated bodies.
    pub fn bounds_center(&self) -> Result<[f64; 3], DomainError> {
        let shapes = self
            .evaluation
            .ordered_bodies()
            .map(|b| b.native_shape(&self.scope, self.document))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| eval_err("bounds_center", e))?;
        crate::kernel::prism::named::base_view::body_bounds_center(&shapes)
            .map_err(|e| eval_err("bounds_center", e))
    }

    /// Project all live bodies via OCCT HLR and sample exact visible/hidden 2D polylines in model units.
    pub fn sample_hlr_polylines(
        &self,
        frame: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<[Vec<Vec<[f64; 2]>>; 2], DomainError> {
        let proj = self.project_hlr(frame)?;
        let vis = self.sample_curve_list(&proj.visible, deflection)?;
        let hid = self.sample_curve_list(&proj.hidden, deflection)?;
        Ok([vis, hid])
    }

    /// Compute exact 3D bounding-box center across all transformed part instances via `BRepBndLib`.
    pub fn transformed_bounds_center(
        instances: &[(&Self, [f64; 16])],
    ) -> Result<[f64; 3], DomainError> {
        let shapes = collect_transformed_shapes(instances)?;
        let refs: Vec<_> = shapes.iter().collect();
        crate::kernel::prism::named::base_view::body_bounds_center(&refs)
            .map_err(|e| eval_err("transformed_bounds_center", e))
    }

    /// Project all transformed part instances through one shared OCCT HLR engine with occlusion.
    pub fn sample_transformed_hlr_polylines(
        instances: &[(&Self, [f64; 16])],
        frame: DrawingProjectionFrame,
        deflection: f64,
    ) -> Result<[Vec<Vec<[f64; 2]>>; 2], DomainError> {
        let shapes = collect_transformed_shapes(instances)?;
        crate::kernel::prism::named::assembly_projection::sample_hlr_shapes(
            &shapes, frame, deflection,
        )
        .map_err(|e| eval_err("sample_transformed_hlr", e))
    }

    fn sample_curve_list(
        &self,
        curves: &[crate::kernel::DrawingProjectedCurve],
        deflection: f64,
    ) -> Result<Vec<Vec<[f64; 2]>>, DomainError> {
        curves
            .iter()
            .map(|c| {
                c.display_parameters(&self.scope, self.document, deflection)?
                    .into_iter()
                    .map(|t| c.point_at(&self.scope, self.document, t))
                    .collect()
            })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| eval_err("sample_hlr", e))
    }

    /// Produce read-only analytic body summaries for Assembly consumers.
    pub fn assembly_body_summaries(&self) -> Result<Vec<AssemblyBodySummary>, DomainError> {
        self.evaluation
            .ordered_body_slots()
            .map(|((feature_id, output_slot), body)| {
                let key = body
                    .body_reference_key(&self.scope, self.document)
                    .map_err(|e| eval_err("body_reference_key", e))?
                    .to_vec();
                let properties = body
                    .physical_properties(&self.scope, self.document, &key)
                    .map_err(|e| eval_err("physical_properties", e))?;
                Ok(AssemblyBodySummary {
                    feature_id,
                    output_slot,
                    body_key: key,
                    properties,
                })
            })
            .collect()
    }

    fn require_body(&self, feature: FeatureId) -> Result<&NamedSolid, DomainError> {
        self.evaluation
            .body(feature)
            .or_else(|| self.evaluation.body_from_source(feature).ok())
            .ok_or_else(|| eval_err(format!("body {feature:?}"), "an active evaluated body"))
    }
}

fn collect_transformed_shapes(
    instances: &[(&EvaluatedPart, [f64; 16])],
) -> Result<Vec<martensite_tkbrep::topods::Shape>, DomainError> {
    let mut shapes = Vec::new();
    for (part, world_transform) in instances {
        for body in part.evaluation.ordered_bodies() {
            let native = body
                .native_shape(&part.scope, part.document)
                .map_err(|e| eval_err("native_shape", e))?;
            let moved = crate::kernel::prism::named::assembly_projection::transform_shape_mat4(
                native,
                world_transform,
            )
            .map_err(|e| eval_err("transform_shape", e))?;
            shapes.push(moved);
        }
    }
    Ok(shapes)
}

fn eval_err(subject: impl Into<String>, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: detail.to_string(),
    }
}
