// SPDX-License-Identifier: GPL-2.0-only
use super::{
    PartFeatureEvaluation, PartFeatureFailure,
    body_resolution::{resolve_body_face, resolve_body_face_slot, resolve_body_slot},
};
use crate::{
    feature::{
        FeatureId,
        fillet::reference_identity,
        sketch_prism::{
            ExtrudeEndCondition, SketchPrismDefinition, SketchPrismDirection, SketchPrismExtent,
            SketchPrismTarget, SurfaceExtrudeBound, SurfaceExtrudeBounds,
        },
        work_geometry::DatumFaceResolver,
        work_plane::{WorkPlaneFaceReference, WorkPlaneReference, WorkPlaneResolver},
    },
    history::DocumentSnapshot,
};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn try_resolve_surface_bounds<'a>(
        &'a self,
        snapshot: &DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &'a SketchPrismDefinition,
        target_body: Option<&'a crate::kernel::NamedSolid>,
    ) -> Result<
        Option<SurfaceExtrudeBounds<'a, crate::kernel::NamedSolid>>,
        PartFeatureFailure<crate::kernel::EvaluationFailure>,
    > {
        if let Some(SketchPrismExtent::Directional { first, second }) = definition.extent() {
            return self
                .resolve_directional_surface_bounds(
                    snapshot,
                    backend,
                    definition,
                    target_body,
                    first,
                    second.as_ref(),
                )
                .map(Some);
        }
        let (from_ref, to_ref) = match definition.extent() {
            Some(SketchPrismExtent::ToFace { to }) => (None, Some(to)),
            Some(SketchPrismExtent::FromTo { from, to }) => (Some(from), Some(to)),
            _ => return Ok(None),
        };
        let has_face = matches!(
            from_ref,
            Some(WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_))
        ) || matches!(
            to_ref,
            Some(WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_))
        );
        if !has_face || (from_ref.is_some() && from_ref == to_ref) {
            return Ok(None);
        }
        let sketch_normal = snapshot
            .require_converged_sketch_with_datums(definition.sketch(), &self.datums)
            .ok()
            .map(|sk| sk.plane.normal());
        let from = from_ref
            .map(|r| self.resolve_work_plane_bound(backend, r))
            .transpose()?;
        let to = to_ref
            .map(|r| self.resolve_work_plane_bound(backend, r))
            .transpose()?;
        if let Some(sn) = sketch_normal {
            for bound in [&from, &to].into_iter().flatten() {
                if let SurfaceExtrudeBound::Plane(_, pn) = bound {
                    let dot = (sn[0] * pn[0] + sn[1] * pn[1] + sn[2] * pn[2]).abs();
                    if dot < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
                        return Ok(None);
                    }
                }
            }
        }
        Ok(Some(SurfaceExtrudeBounds {
            from,
            to,
            direction: definition.direction(),
            directional: false,
        }))
    }

    fn resolve_directional_surface_bounds<'a>(
        &'a self,
        snapshot: &DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        definition: &'a SketchPrismDefinition,
        target_body: Option<&'a crate::kernel::NamedSolid>,
        first: &'a ExtrudeEndCondition,
        second: Option<&'a ExtrudeEndCondition>,
    ) -> Result<
        SurfaceExtrudeBounds<'a, crate::kernel::NamedSolid>,
        PartFeatureFailure<crate::kernel::EvaluationFailure>,
    > {
        let sketch = snapshot
            .require_converged_sketch_with_datums(definition.sketch(), &self.datums)
            .map_err(|cause| {
                PartFeatureFailure::BodyReference(format!("directional extrude sketch: {cause}"))
            })?;
        let origin = sketch.plane.recipe().origin;
        let normal = sketch.plane.normal();
        let sign1 = if definition.direction() == SketchPrismDirection::Negative {
            -1.0
        } else {
            1.0
        };
        let to = self.resolve_end_condition_bound(
            snapshot,
            backend,
            first,
            origin,
            normal,
            sign1,
            target_body,
        )?;
        let from = second
            .map(|cond| {
                self.resolve_end_condition_bound(
                    snapshot,
                    backend,
                    cond,
                    origin,
                    normal,
                    -sign1,
                    target_body,
                )
            })
            .transpose()?;
        Ok(SurfaceExtrudeBounds {
            from,
            to: Some(to),
            direction: definition.direction(),
            directional: true,
        })
    }

    #[allow(clippy::too_many_arguments)]
    fn resolve_end_condition_bound<'a>(
        &'a self,
        snapshot: &DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        condition: &'a ExtrudeEndCondition,
        origin: [f64; 3],
        normal: [f64; 3],
        sign: f64,
        target_body: Option<&'a crate::kernel::NamedSolid>,
    ) -> Result<
        SurfaceExtrudeBound<'a, crate::kernel::NamedSolid>,
        PartFeatureFailure<crate::kernel::EvaluationFailure>,
    > {
        match condition {
            ExtrudeEndCondition::Blind { distance } => {
                let d = distance
                    .resolve(&snapshot.parameters)
                    .map_err(|cause| PartFeatureFailure::BodyReference(cause.to_string()))?;
                let shifted = std::array::from_fn(|i| origin[i] + sign * d * normal[i]);
                Ok(SurfaceExtrudeBound::Plane(shifted, normal))
            }
            ExtrudeEndCondition::ThroughAll => {
                let body = self.require_extrude_target_body(target_body, "through-all")?;
                Ok(SurfaceExtrudeBound::ThroughAll(body))
            }
            ExtrudeEndCondition::UpToNext => {
                let body = self.require_extrude_target_body(target_body, "up-to-next")?;
                Ok(SurfaceExtrudeBound::UpToNext(body))
            }
            ExtrudeEndCondition::UpToVertex { point } => {
                Ok(SurfaceExtrudeBound::Plane(*point, normal))
            }
            ExtrudeEndCondition::UpToSurface { target } => {
                self.resolve_work_plane_bound(backend, target)
            }
            ExtrudeEndCondition::OffsetFromSurface {
                target,
                offset,
                reverse_offset,
            } => {
                let d = offset
                    .resolve(&snapshot.parameters)
                    .map_err(|cause| PartFeatureFailure::BodyReference(cause.to_string()))?;
                let delta = if *reverse_offset { sign * d } else { -sign * d };
                let translation = [normal[0] * delta, normal[1] * delta, normal[2] * delta];
                match self.resolve_work_plane_bound(backend, target)? {
                    SurfaceExtrudeBound::Face(body, key) => Ok(SurfaceExtrudeBound::OffsetFace {
                        body,
                        key,
                        translation,
                        offset: d,
                        reverse_offset: *reverse_offset,
                    }),
                    SurfaceExtrudeBound::Plane(p_origin, p_normal) => {
                        let shifted = std::array::from_fn(|i| p_origin[i] + translation[i]);
                        Ok(SurfaceExtrudeBound::Plane(shifted, p_normal))
                    }
                    other => Ok(other),
                }
            }
            ExtrudeEndCondition::UpToBody { body_key } => {
                let body = match body_key {
                    Some(key) => {
                        let (_, source) = reference_identity(key, 4, "extrude up-to-body target")
                            .map_err(PartFeatureFailure::BodyReference)?;
                        let slot = resolve_body_slot(
                            &self.bodies,
                            &self.body_lineage,
                            backend,
                            source,
                            key,
                        )
                        .map_err(PartFeatureFailure::BodyReference)?;
                        self.bodies.get(&slot).ok_or_else(|| {
                            PartFeatureFailure::BodyReference(format!(
                                "up-to-body slot {slot:?}: expected an active body"
                            ))
                        })?
                    }
                    None => self.require_extrude_target_body(target_body, "up-to-body")?,
                };
                Ok(SurfaceExtrudeBound::UpToBody(body))
            }
        }
    }

    fn require_extrude_target_body<'a>(
        &'a self,
        target_body: Option<&'a crate::kernel::NamedSolid>,
        label: &str,
    ) -> Result<&'a crate::kernel::NamedSolid, PartFeatureFailure<crate::kernel::EvaluationFailure>>
    {
        if let Some(body) = target_body {
            return Ok(body);
        }
        if self.bodies.len() == 1
            && let Some(body) = self.bodies.values().next()
        {
            return Ok(body);
        }
        Err(PartFeatureFailure::BodyReference(format!(
            "extrude {label}: expected an active target body"
        )))
    }

    fn resolve_work_plane_bound<'a>(
        &'a self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        reference: &'a WorkPlaneReference,
    ) -> Result<
        SurfaceExtrudeBound<'a, crate::kernel::NamedSolid>,
        PartFeatureFailure<crate::kernel::EvaluationFailure>,
    > {
        match reference {
            WorkPlaneReference::Face(face) | WorkPlaneReference::GoPrismFace(face) => {
                let slot = resolve_body_face_slot(&self.bodies, &self.body_lineage, backend, face)
                    .map_err(PartFeatureFailure::BodyReference)?;
                let body = self.bodies.get(&slot).ok_or_else(|| {
                    PartFeatureFailure::BodyReference(format!(
                        "surface extent body slot {slot:?}: expected an active body"
                    ))
                })?;
                Ok(SurfaceExtrudeBound::Face(body, face.key()))
            }
            WorkPlaneReference::Origin(origin) => {
                let frame = crate::sketch::SketchPlane::from_origin(*origin);
                Ok(SurfaceExtrudeBound::Plane(
                    frame.recipe().origin,
                    frame.normal(),
                ))
            }
            WorkPlaneReference::Feature(plane_id) => {
                let frame = self
                    .datums
                    .plane(*plane_id)
                    .map_err(|cause| PartFeatureFailure::BodyReference(cause.to_string()))?;
                Ok(SurfaceExtrudeBound::Plane(
                    frame.recipe().origin,
                    frame.normal(),
                ))
            }
        }
    }

    pub(super) fn replace_with_prism(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        target: &SketchPrismTarget,
        definition: &SketchPrismDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot = resolve_body_slot(
            &self.bodies,
            &self.body_lineage,
            backend,
            target.source(),
            target.key(),
        )
        .map_err(PartFeatureFailure::BodyReference)?;
        let body = &self.bodies[&slot];
        let resolver = DatumFaceResolver {
            datums: &self.datums,
            resolve_face: &|reference: &WorkPlaneFaceReference| {
                resolve_body_face(&self.bodies, &self.body_lineage, backend, reference)
            },
        };
        let result = match definition.resolve_with_datums(
            snapshot,
            &self.datums,
            &resolver,
            |plane, direction| backend.prism_through_all_span(body, plane, direction),
        ) {
            Ok(input) => {
                backend.evaluate_prism_boolean(feature, body, input, target.operation())?
            }
            Err(planar_err) => {
                if let Some(bounds) =
                    self.try_resolve_surface_bounds(snapshot, backend, definition, Some(body))?
                {
                    let input = definition
                        .resolve_for_surface_extent(snapshot, &self.datums)
                        .map_err(PartFeatureFailure::Inputs)?;
                    backend.evaluate_prism_to_surface(
                        feature,
                        Some((body, target.operation())),
                        input,
                        bounds,
                    )?
                } else {
                    return Err(PartFeatureFailure::Inputs(planar_err));
                }
            }
        };
        self.accept_body_replacements(backend, feature, slot, target.key(), result)
    }

    pub(super) fn accept_body_replacement(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        slot: super::body_lineage::BodySlot,
        key: &[u8],
        result: crate::kernel::NamedSolid,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        backend
            .verify_body_reference(&result, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.commit_replaced_body(slot, feature, result)
    }

    pub(super) fn apply_multi_boolean_replacement(
        &mut self,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        source: FeatureId,
        key: &[u8],
        evaluate: impl FnOnce(
            &mut crate::kernel::PartKernelEvaluator<'_>,
            &crate::kernel::NamedSolid,
        ) -> Result<
            Vec<crate::kernel::NamedSolid>,
            PartFeatureFailure<crate::kernel::EvaluationFailure>,
        >,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot = resolve_body_slot(&self.bodies, &self.body_lineage, backend, source, key)
            .map_err(PartFeatureFailure::BodyReference)?;
        let results = evaluate(backend, &self.bodies[&slot])?;
        self.accept_body_replacements(backend, feature, slot, key, results)
    }

    pub(super) fn accept_body_replacements(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        slot: super::body_lineage::BodySlot,
        key: &[u8],
        mut results: Vec<crate::kernel::NamedSolid>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        if results.is_empty() {
            return Err(PartFeatureFailure::BodyReference(format!(
                "body replacement {feature:?}: expected at least one output solid"
            )));
        }
        if results.len() == 1 {
            return self.accept_body_replacement(backend, feature, slot, key, results.remove(0));
        }
        self.commit_split_replaced_body(slot, feature, results)
    }

    fn commit_split_replaced_body(
        &mut self,
        slot: super::body_lineage::BodySlot,
        feature: FeatureId,
        results: Vec<crate::kernel::NamedSolid>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slots: Vec<super::body_lineage::BodySlot> = (0..results.len())
            .map(|index| {
                let output = u32::try_from(index).map_err(|_| {
                    PartFeatureFailure::BodyReference(format!(
                        "split output index {index}: expected u32 slot index"
                    ))
                })?;
                Ok(super::body_lineage::BodySlot { feature, output })
            })
            .collect::<Result<_, _>>()?;
        let slot_set = slots.iter().copied().collect();
        self.body_lineage
            .replace_with_outputs(slot, feature, slot_set)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&slot);
        self.bodies.extend(slots.into_iter().zip(results));
        Ok(())
    }
}
