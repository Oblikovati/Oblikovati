// SPDX-License-Identifier: GPL-2.0-only
//! Surface and directional end-condition bound resolution for SketchPrism extrusions (#4224, #4228).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_resolution::resolve_body_face_slot};
use crate::{
    feature::{
        fillet::reference_identity,
        sketch_prism::{
            ExtrudeEndCondition, SketchPrismDefinition, SketchPrismDirection, SketchPrismExtent,
            SurfaceExtrudeBound, SurfaceExtrudeBounds,
        },
        work_geometry::DatumLength,
        work_plane::{WorkPlaneFaceReference, WorkPlaneReference, WorkPlaneResolver},
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type EvalFail = PartFeatureFailure<EvaluationFailure>;
type SurfaceBound<'a> = SurfaceExtrudeBound<'a, NamedSolid>;
type SurfaceBounds<'a> = SurfaceExtrudeBounds<'a, NamedSolid>;
type DirConds<'a> = (&'a ExtrudeEndCondition, Option<&'a ExtrudeEndCondition>);

#[derive(Clone, Copy)]
struct EndBoundFrame {
    origin: [f64; 3],
    normal: [f64; 3],
    sign: f64,
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn try_resolve_surface_bounds<'a>(
        &'a self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        def: &'a SketchPrismDefinition,
        target: Option<&'a NamedSolid>,
    ) -> Result<Option<SurfaceBounds<'a>>, EvalFail> {
        if let Some(SketchPrismExtent::Directional { first, second }) = def.extent() {
            return self
                .resolve_directional_bounds(
                    snapshot,
                    backend,
                    def,
                    target,
                    (first, second.as_ref()),
                )
                .map(Some);
        }
        self.resolve_legacy_surface_bounds(snapshot, backend, def)
    }

    fn resolve_legacy_surface_bounds<'a>(
        &'a self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        def: &'a SketchPrismDefinition,
    ) -> Result<Option<SurfaceBounds<'a>>, EvalFail> {
        let Some((from_ref, to_ref)) = legacy_face_extent_refs(def.extent()) else {
            return Ok(None);
        };
        let from = self.resolve_opt_plane_bound(backend, from_ref)?;
        let to = self.resolve_opt_plane_bound(backend, to_ref)?;
        let ok = bounds_are_valid_for_sketch(snapshot, &self.datums, def.sketch(), (&from, &to));
        let direction = def.direction();
        Ok(ok.then_some(SurfaceExtrudeBounds {
            from,
            to,
            direction,
            directional: false,
        }))
    }

    fn resolve_opt_plane_bound<'a>(
        &'a self,
        backend: &PartKernelEvaluator<'_>,
        r: Option<&'a WorkPlaneReference>,
    ) -> Result<Option<SurfaceBound<'a>>, EvalFail> {
        r.map(|r| self.resolve_work_plane_bound(backend, r))
            .transpose()
    }

    fn resolve_directional_bounds<'a>(
        &'a self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        def: &'a SketchPrismDefinition,
        target: Option<&'a NamedSolid>,
        (first, second): DirConds<'a>,
    ) -> Result<SurfaceBounds<'a>, EvalFail> {
        let (f1, f2) = directional_frames(snapshot, &self.datums, def)?;
        let to = self.resolve_end_bound(snapshot, backend, first, f1, target)?;
        let from = second
            .map(|c| self.resolve_end_bound(snapshot, backend, c, f2, target))
            .transpose()?;
        Ok(SurfaceExtrudeBounds {
            from,
            to: Some(to),
            direction: def.direction(),
            directional: true,
        })
    }

    fn resolve_end_bound<'a>(
        &'a self,
        snap: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        cond: &'a ExtrudeEndCondition,
        frame: EndBoundFrame,
        target_body: Option<&'a NamedSolid>,
    ) -> Result<SurfaceBound<'a>, EvalFail> {
        use ExtrudeEndCondition as C;
        match cond {
            C::Blind { distance } => resolve_blind_bound(snap, *distance, frame),
            C::ThroughAll | C::UpToNext | C::UpToBody { .. } => {
                self.resolve_body_end_bound(backend, cond, target_body)
            }
            C::UpToVertex { point } => Ok(SurfaceExtrudeBound::Plane(*point, frame.normal)),
            C::UpToSurface { .. } | C::OffsetFromSurface { .. } => {
                self.resolve_surface_end_bound(snap, backend, cond, frame)
            }
        }
    }

    fn resolve_surface_end_bound<'a>(
        &'a self,
        snap: &DocumentSnapshot,
        b: &PartKernelEvaluator<'_>,
        cond: &'a ExtrudeEndCondition,
        frame: EndBoundFrame,
    ) -> Result<SurfaceBound<'a>, EvalFail> {
        use ExtrudeEndCondition as C;
        match cond {
            C::UpToSurface { target } => self.resolve_work_plane_bound(b, target),
            C::OffsetFromSurface {
                target,
                offset,
                reverse_offset: rev,
            } => self.resolve_offset_surface_bound(snap, b, target, (*offset, *rev), frame),
            _ => unreachable!("non-surface end condition"),
        }
    }

    fn resolve_body_end_bound<'a>(
        &'a self,
        backend: &PartKernelEvaluator<'_>,
        cond: &'a ExtrudeEndCondition,
        target: Option<&'a NamedSolid>,
    ) -> Result<SurfaceBound<'a>, EvalFail> {
        match cond {
            ExtrudeEndCondition::ThroughAll => self
                .require_extrude_target_body(target, "through-all")
                .map(SurfaceExtrudeBound::ThroughAll),
            ExtrudeEndCondition::UpToNext => self
                .require_extrude_target_body(target, "up-to-next")
                .map(SurfaceExtrudeBound::UpToNext),
            ExtrudeEndCondition::UpToBody { body_key } => {
                self.resolve_up_to_body_bound(backend, body_key.as_deref(), target)
            }
            _ => unreachable!("handled by resolve_end_bound"),
        }
    }

    fn resolve_offset_surface_bound<'a>(
        &'a self,
        snapshot: &DocumentSnapshot,
        backend: &PartKernelEvaluator<'_>,
        target: &'a WorkPlaneReference,
        (offset, rev): (DatumLength, bool),
        frame: EndBoundFrame,
    ) -> Result<SurfaceBound<'a>, EvalFail> {
        let d = offset.resolve(&snapshot.parameters).map_err(body_ref_str)?;
        let delta = if rev { frame.sign * d } else { -frame.sign * d };
        let tr = [
            frame.normal[0] * delta,
            frame.normal[1] * delta,
            frame.normal[2] * delta,
        ];
        let base = self.resolve_work_plane_bound(backend, target)?;
        Ok(offset_surface_bound(base, tr, d, rev))
    }

    fn resolve_up_to_body_bound<'a>(
        &'a self,
        backend: &PartKernelEvaluator<'_>,
        body_key: Option<&[u8]>,
        target_body: Option<&'a NamedSolid>,
    ) -> Result<SurfaceBound<'a>, EvalFail> {
        let body = match body_key {
            Some(key) => {
                let (_, source) = reference_identity(key, 4, "extrude up-to-body target")
                    .map_err(PartFeatureFailure::BodyReference)?;
                let slot = self.resolve_slot(backend, source, key)?;
                self.require_body(slot, "up-to-body slot")?
            }
            None => self.require_extrude_target_body(target_body, "up-to-body")?,
        };
        Ok(SurfaceExtrudeBound::UpToBody(body))
    }

    fn require_extrude_target_body<'a>(
        &'a self,
        target_body: Option<&'a NamedSolid>,
        label: &str,
    ) -> Result<&'a NamedSolid, EvalFail> {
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
        backend: &PartKernelEvaluator<'_>,
        reference: &'a WorkPlaneReference,
    ) -> Result<SurfaceBound<'a>, EvalFail> {
        match reference {
            WorkPlaneReference::Face(f) | WorkPlaneReference::GoPrismFace(f) => {
                self.resolve_face_bound(backend, f)
            }
            WorkPlaneReference::Origin(o) => {
                Ok(plane_bound(crate::sketch::SketchPlane::from_origin(*o)))
            }
            WorkPlaneReference::Feature(id) => self
                .datums
                .plane(*id)
                .map(plane_bound)
                .map_err(body_ref_str),
        }
    }

    fn resolve_face_bound<'a>(
        &'a self,
        backend: &PartKernelEvaluator<'_>,
        face: &'a WorkPlaneFaceReference,
    ) -> Result<SurfaceBound<'a>, EvalFail> {
        let slot = resolve_body_face_slot(&self.bodies, &self.body_lineage, backend, face)
            .map_err(PartFeatureFailure::BodyReference)?;
        let body = self.require_body(slot, "surface extent body slot")?;
        Ok(SurfaceExtrudeBound::Face(body, face.key()))
    }
}

fn body_ref_str(cause: impl std::fmt::Display) -> EvalFail {
    PartFeatureFailure::BodyReference(cause.to_string())
}

fn plane_bound<'a>(frame: crate::sketch::SketchPlane) -> SurfaceBound<'a> {
    SurfaceExtrudeBound::Plane(frame.recipe().origin, frame.normal())
}

fn directional_frames(
    snapshot: &DocumentSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    def: &SketchPrismDefinition,
) -> Result<(EndBoundFrame, EndBoundFrame), EvalFail> {
    let sketch = snapshot
        .require_converged_sketch_with_datums(def.sketch(), datums)
        .map_err(directional_sketch_err)?;
    let sign = direction_sign(def.direction());
    let origin = sketch.plane.recipe().origin;
    let normal = sketch.plane.normal();
    let f1 = EndBoundFrame {
        origin,
        normal,
        sign,
    };
    Ok((f1, EndBoundFrame { sign: -sign, ..f1 }))
}

fn directional_sketch_err(cause: impl std::fmt::Display) -> EvalFail {
    PartFeatureFailure::BodyReference(format!("directional extrude sketch: {cause}"))
}

fn direction_sign(dir: SketchPrismDirection) -> f64 {
    if dir == SketchPrismDirection::Negative {
        -1.0
    } else {
        1.0
    }
}

fn offset_surface_bound<'a>(
    base: SurfaceBound<'a>,
    translation: [f64; 3],
    offset: f64,
    reverse_offset: bool,
) -> SurfaceBound<'a> {
    match base {
        SurfaceExtrudeBound::Face(body, key) => SurfaceExtrudeBound::OffsetFace {
            body,
            key,
            translation,
            offset,
            reverse_offset,
        },
        SurfaceExtrudeBound::Plane(o, n) => {
            SurfaceExtrudeBound::Plane(std::array::from_fn(|i| o[i] + translation[i]), n)
        }
        other => other,
    }
}

fn resolve_blind_bound<'a>(
    snapshot: &DocumentSnapshot,
    distance: DatumLength,
    frame: EndBoundFrame,
) -> Result<SurfaceBound<'a>, EvalFail> {
    let d = distance
        .resolve(&snapshot.parameters)
        .map_err(|c| PartFeatureFailure::BodyReference(c.to_string()))?;
    let shifted = std::array::from_fn(|i| frame.origin[i] + frame.sign * d * frame.normal[i]);
    Ok(SurfaceExtrudeBound::Plane(shifted, frame.normal))
}

fn legacy_face_extent_refs(
    extent: Option<&SketchPrismExtent>,
) -> Option<(Option<&WorkPlaneReference>, Option<&WorkPlaneReference>)> {
    let (from_ref, to_ref) = match extent {
        Some(SketchPrismExtent::ToFace { to }) => (None, Some(to)),
        Some(SketchPrismExtent::FromTo { from, to }) => (Some(from), Some(to)),
        _ => return None,
    };
    let is_face = |r: Option<&WorkPlaneReference>| {
        matches!(
            r,
            Some(WorkPlaneReference::Face(_) | WorkPlaneReference::GoPrismFace(_))
        )
    };
    if !(is_face(from_ref) || is_face(to_ref)) || (from_ref.is_some() && from_ref == to_ref) {
        return None;
    }
    Some((from_ref, to_ref))
}

fn bounds_are_valid_for_sketch(
    snapshot: &DocumentSnapshot,
    datums: &crate::feature::work_geometry::WorkGeometryEvaluation,
    sketch_id: crate::document_sketch::DocumentSketchId,
    (from, to): (&Option<SurfaceBound<'_>>, &Option<SurfaceBound<'_>>),
) -> bool {
    let Ok(sk) = snapshot.require_converged_sketch_with_datums(sketch_id, datums) else {
        return true;
    };
    let sn = sk.plane.normal();
    [from, to].into_iter().flatten().all(|bound| match bound {
        SurfaceExtrudeBound::Plane(_, pn) => {
            (sn[0] * pn[0] + sn[1] * pn[1] + sn[2] * pn[2]).abs()
                >= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
        }
        _ => true,
    })
}
