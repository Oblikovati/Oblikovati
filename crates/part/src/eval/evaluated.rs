// SPDX-License-Identifier: GPL-2.0-only
//! Public evaluation result facade (`EvaluatedPart`) exposing real ADR-0021 lineage,
//! analytic B-Rep picking, tessellation, HLR projection, and mass properties without leaking
//! `martensite-*` handles.

use crate::{
    document::PartDocument,
    feature::{
        FeatureHealthRecord, FeatureId,
        part::{PartFeatureEvaluation, PartFeatureFailure},
        simplify::SimplifyEnvelopeType,
        ucs::ResolvedUcs,
        work_axis::WorkAxisLine,
        work_plane::WorkPlaneResolver,
    },
    kernel::{
        AnalyticBodyProperties, EvaluationFailure, NamedEdgeHit, NamedFaceMesh, NamedSolid,
        PrismMeshOptions, body_queries::hex_key,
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

/// The edges, the volume, and the lines of an envelope; see [`EvaluatedPart::envelope_of`].
type EnvelopeFacts = ([f64; 3], f64, Vec<[[f64; 3]; 2]>);

/// Complete evaluated Part snapshot backed by the real Martensite `PartFeatureEvaluation`.
#[derive(Clone)]
pub struct EvaluatedPart {
    generation: u64,
    document: DocumentGuid,
    _scope_owner: Arc<AtomicU64>,
    scope: EvaluationScope,
    evaluation: PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    stats: EvaluationStats,
    pub(super) names: super::health_text::FeatureNames,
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
            names: Default::default(),
        }
    }

    pub(super) fn with_stats(&self, stats: EvaluationStats) -> Self {
        let mut copy = self.clone();
        copy.stats = stats;
        copy
    }

    pub(super) fn with_evaluation(
        &self,
        evaluation: PartFeatureEvaluation<NamedSolid, EvaluationFailure>,
    ) -> Self {
        let mut copy = self.clone();
        copy.evaluation = evaluation;
        copy
    }

    /// Return the monotonic evaluation generation counter.
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Return the summary evaluation statistics for this evaluated part.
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

    /// Read the evaluated orthonormal frame for a `Ucs` feature.
    ///
    /// # Example
    /// ```no_run
    /// fn frame(ev: &oblikovati_part::EvaluatedPart, id: oblikovati_foundation::DatumFeatureId) { let _ = ev.datum_ucs(id); }
    /// ```
    pub fn datum_ucs(&self, feature: FeatureId) -> Result<ResolvedUcs, DomainError> {
        self.evaluation
            .datum_evaluation()
            .ucs(feature)
            .map_err(|e| eval_err("ucs", e))
    }

    /// Resolve the real ADR-0021 body `ReferenceKey` for `feature`.
    pub fn body_reference_key(&self, feature: FeatureId) -> Result<Vec<u8>, DomainError> {
        let body = self.require_body(feature)?;
        body.body_reference_key(&self.scope, self.document)
            .map(<[u8]>::to_vec)
            .map_err(|e| eval_err("body_reference_key", e))
    }

    /// The keys of all bodies, in the order of [`Self::live_body_slots`]. One feature can make more
    /// than one body, and [`Self::body_reference_key`] gives only its first (#4377).
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Bracket");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(evaluated.live_body_keys().unwrap().is_empty());
    /// ```
    pub fn live_body_keys(&self) -> Result<Vec<Vec<u8>>, DomainError> {
        let bodies = self.evaluation.ordered_bodies();
        let keys = bodies.map(|body| {
            let key = body.body_reference_key(&self.scope, self.document);
            key.map(<[u8]>::to_vec)
        });
        keys.collect::<Result<_, _>>()
            .map_err(|cause| eval_err("body_reference_key", cause))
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

    /// Extract exact analytic surface geometry and trim loops for one face of body `index`, a solid
    /// or a surface, in the order of `body.list`.
    ///
    /// # Example
    /// ```ignore
    /// let face = evaluated.solid_face_geometry(0, &face_key, false)?;
    /// ```
    pub fn solid_face_geometry(
        &self,
        index: usize,
        face_key: &str,
        as_nurbs: bool,
    ) -> Result<oblikovati_api::wire::BodyFaceGeometryResult, DomainError> {
        let body = self.ordered_body(index)?;
        let raw = body
            .body_face_geometry(&self.scope, self.document, face_key, as_nurbs)
            .map_err(|e| eval_err("body_face_geometry", e))?;
        Ok(super::face_wire::to_wire_face_geometry(&raw))
    }

    fn ordered_body(&self, index: usize) -> Result<&NamedSolid, DomainError> {
        let mut bodies = self.evaluation.ordered_bodies();
        bodies.nth(index).ok_or_else(|| {
            eval_err(
                format!("body index {index}"),
                format!("0 <= index < {}", self.body_count()),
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

    /// The live bodies that `part` does not hide.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.shown_body_slots(&part).is_empty());
    /// ```
    pub fn shown_body_slots(&self, part: &PartDocument) -> Vec<(FeatureId, u32)> {
        let bodies = self.evaluation.ordered_body_slots();
        let shown = bodies.filter(|(_, body)| self.is_shown(part, body));
        shown.map(|(slot, _)| slot).collect()
    }

    pub(super) fn is_shown(&self, part: &PartDocument, body: &NamedSolid) -> bool {
        let key = body.body_reference_key(&self.scope, self.document);
        // A body without a key cannot be hidden, because the list of hidden bodies holds keys.
        key.map_or(true, |key| part.body_shown_in_active_view(&hex_key(key)))
    }

    /// Tessellate one body of [`Self::live_body_slots`] into uniquely named face meshes. A feature
    /// that splits a body has more than one slot.
    pub fn tessellate_body(
        &self,
        slot: (FeatureId, u32),
        options: PrismMeshOptions,
    ) -> Result<Vec<NamedFaceMesh>, DomainError> {
        let body = self.body_at(slot)?;
        body.named_face_meshes(&self.scope, self.document, options)
            .map_err(|e| eval_err("tessellate_body", e))
    }

    pub(super) fn body_at(
        &self,
        (feature, slot): (FeatureId, u32),
    ) -> Result<&NamedSolid, DomainError> {
        let mut bodies = self.evaluation.ordered_body_slots();
        let body = bodies.find_map(|(at, body)| (at == (feature, slot)).then_some(body));
        match (body, slot) {
            (Some(body), _) => Ok(body),
            (None, 0) => self.require_body(feature),
            _ => {
                let subject = format!("body {feature:?} slot {slot}");
                Err(eval_err(subject, "a live body slot"))
            }
        }
    }

    /// Compute the exact 3D bounding-box center across all live evaluated bodies.
    pub fn bounds_center(&self) -> Result<[f64; 3], DomainError> {
        let shapes = self
            .evaluation
            .ordered_bodies()
            .map(|b| b.native_shape(&self.scope, self.document))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| eval_err("bounds_center", e))?;
        crate::kernel::prism::named::bounds::shapes_bounds_center(&shapes)
            .map_err(|e| eval_err("bounds_center", e))
    }

    /// Compute exact 3D bounding-box center across all transformed part instances via `BRepBndLib`.
    pub fn transformed_bounds_center(
        instances: &[(&Self, [f64; 16])],
    ) -> Result<[f64; 3], DomainError> {
        let shapes = collect_transformed_shapes(instances)?;
        let refs: Vec<_> = shapes.iter().collect();
        crate::kernel::prism::named::bounds::shapes_bounds_center(&refs)
            .map_err(|e| eval_err("transformed_bounds_center", e))
    }

    /// The envelope of Simplify around the placed parts, in centimeters: its edges (of a cylinder,
    /// two times the diameter, and the height), its volume, and the lines that show it (#4433).
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::EvaluatedPart;
    /// assert!(EvaluatedPart::envelope_of(&[], "orthogonalBox").is_err());
    /// ```
    pub fn envelope_of(
        instances: &[(&Self, [f64; 16])],
        shape: &str,
    ) -> Result<EnvelopeFacts, DomainError> {
        let kind = SimplifyEnvelopeType::from_word(shape);
        let kind = kind.map_err(|cause| eval_err("envelope", cause))?;
        let shapes = collect_transformed_shapes(instances)?;
        let refs: Vec<_> = shapes.iter().collect();
        let around = crate::kernel::envelope::envelope_box(&refs, kind);
        let around = around.map_err(|cause| eval_err("envelope", cause))?;
        Ok((
            around.extents(kind),
            around.volume(kind),
            around.outline(kind),
        ))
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

pub(super) fn collect_transformed_shapes(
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

pub(super) fn eval_err(subject: impl Into<String>, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: detail.to_string(),
    }
}
