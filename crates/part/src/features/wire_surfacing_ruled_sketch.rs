// SPDX-License-Identifier: GPL-2.0-only
//! A ruled surface from the curves of a sketch (#4251, #4308).
use super::wire_surfacing_ruled::{RuledSpec, Ruling};
use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfacingInputRefs, SurfacingOperation, join_profile, sketch2d_curves,
        },
    },
    features::{
        feature_args::refuse_unused,
        wire_helpers::{dto::resolve_open_or_closed_profile, wire_err},
        wire_surfacing_refs::{
            ResolvedCurveInput, collect_refs, finalize_with_refs, resolve_sketch_curve_input,
        },
    },
    sketch::SketchPlane,
    surfacing::NurbsCurve3D,
    tolerances::DIRECTION_TOL,
    vec3,
};
use oblikovati_api::wire::featureargs::{KIND_RULED_SURFACE, RuledSurface, SurfacingEntityRef};
use oblikovati_foundation::DomainError;
use serde_json::Value;

const LABEL: &str = "ruledSurface.sketchIndex";

pub(super) fn ruled_from_sketch(
    doc: &PartDocument,
    (raw, args): (&Value, &RuledSurface),
    spec: &RuledSpec,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    refuse_unused(
        "ruledSurface of a sketch",
        &[("draftAngle", spec.draft_deg != 0.0)],
    )?;
    let (sketch, curves) = selected_curves(doc, raw, args)?;
    let lines: Vec<NurbsCurve3D> = curves.iter().map(|f| f.curve.clone()).collect();
    let profile = join_profile(&lines).map_err(|c| wire_err(KIND_RULED_SURFACE, c))?;
    let op = ruled_rail_op(profile, ruling_direction(doc, sketch, spec.ruling)?, spec)?;
    let refs = SurfacingInputRefs {
        sketch_curve_refs: collect_refs(curves.into_iter().map(|f| f.geom_ref)),
        ..Default::default()
    };
    finalize_with_refs(doc, KIND_RULED_SURFACE, op, refs)
}

fn ruled_rail_op(
    profile: NurbsCurve3D,
    direction: [f64; 3],
    spec: &RuledSpec,
) -> Result<SurfacingOperation, DomainError> {
    let rail = ruled_linear_rail(profile.control_points[0], direction, spec)?;
    Ok(SurfacingOperation::Rail {
        profile,
        more_profiles: Vec::new(),
        rail_1: rail,
        rail_2: None,
        crown: 0.0,
        continuity: None,
        parallel: true,
        shape: Default::default(),
    })
}

fn ruled_linear_rail(
    start: [f64; 3],
    direction: [f64; 3],
    spec: &RuledSpec,
) -> Result<NurbsCurve3D, DomainError> {
    let dist = if spec.flip {
        -spec.distance
    } else {
        spec.distance
    };
    let end = vec3::add(start, vec3::scale(direction, dist));
    NurbsCurve3D::from_cvs(1, vec![start, end], None).map_err(|c| wire_err(KIND_RULED_SURFACE, c))
}

/// The sketch, and the curve that `curve` selects or all curves of the profile.
fn selected_curves(
    doc: &PartDocument,
    raw: &Value,
    args: &RuledSurface,
) -> Result<(i64, Vec<ResolvedCurveInput>), DomainError> {
    let Some(curve) = raw.get("curve").filter(|curve| !curve.is_null()) else {
        return Ok((args.sketch_index, profile_curves(doc, args)?));
    };
    let label = format!("ruledSurface.curve {curve}");
    let curve: SurfacingEntityRef =
        serde_json::from_value(curve.clone()).map_err(|cause| wire_err(&label, cause))?;
    let sketch = curve.sketch_index.as_deref().copied();
    let sketch = sketch.ok_or_else(|| wire_err(&label, "a sketchIndex"))?;
    let found = resolve_sketch_curve_input(doc, sketch, curve.entity_id, &label)?;
    Ok((sketch, vec![found]))
}

fn profile_curves(
    doc: &PartDocument,
    args: &RuledSurface,
) -> Result<Vec<ResolvedCurveInput>, DomainError> {
    let subject = format!("ruledSurface.profileIndex {}", args.profile_index);
    let num = usize::try_from(args.profile_index).map_err(|_| wire_err(&subject, "0 or more"))?;
    let Ok(sketch) = doc.sketches().at_wire_index(args.sketch_index) else {
        return Ok(vec![resolve_sketch_curve_input(
            doc,
            args.sketch_index,
            num as u64,
            LABEL,
        )?]);
    };
    resolve_sketch_profile_curves(doc, sketch, args.sketch_index, num, &subject)
}

fn resolve_sketch_profile_curves(
    doc: &PartDocument,
    sketch: &oblikovati_sketch::PlacedSketch,
    sketch_index: i64,
    num: usize,
    subject: &str,
) -> Result<Vec<ResolvedCurveInput>, DomainError> {
    let profile = resolve_open_or_closed_profile(doc, sketch.id(), num, None, true)?;
    if !profile.holes.is_empty() {
        return Err(wire_err(subject, "a profile without holes"));
    }
    let all =
        sketch2d_curves(sketch.geometry(), SketchPlane::xy()).map_err(|c| wire_err(LABEL, c))?;
    profile
        .outer
        .iter()
        .map(|w| resolve_profile_member(doc, sketch_index, &all, w.curve, subject))
        .collect()
}

fn resolve_profile_member(
    doc: &PartDocument,
    sketch_index: i64,
    all: &[(crate::sketch::SketchEntityId, NurbsCurve3D)],
    curve: crate::sketch::SketchEntityId,
    subject: &str,
) -> Result<ResolvedCurveInput, DomainError> {
    let idx = all
        .iter()
        .position(|(entity, _)| *entity == curve)
        .ok_or_else(|| wire_err(subject, "lines, splines, arcs, or circles"))?;
    resolve_sketch_curve_input(doc, sketch_index, idx as u64, LABEL)
}

fn ruling_direction(
    doc: &PartDocument,
    sketch: i64,
    ruling: Ruling,
) -> Result<[f64; 3], DomainError> {
    let dir = match ruling {
        Ruling::Normal => return sketch_normal(doc, sketch),
        Ruling::Tangent => {
            return Err(wire_err(
                "ruledSurface.type \"tangent\"",
                "an edge; a sketch has no face",
            ));
        }
        Ruling::Along(dir) => dir,
    };
    let label = format!("ruledSurface.direction {dir:?}");
    vec3::normalize(dir, DIRECTION_TOL).ok_or_else(|| wire_err(label, "a direction with a length"))
}

fn sketch_normal(doc: &PartDocument, sketch: i64) -> Result<[f64; 3], DomainError> {
    let sketch = doc.sketches().at_wire_index(sketch);
    let sketch =
        sketch.map_err(|_| wire_err("ruledSurface.direction", "a value for a 3D sketch"))?;
    let snapshot = doc.to_eval_snapshot();
    let datums = snapshot
        .work_geometry
        .evaluate_work_geometry(&snapshot.parameters)
        .ok();
    let datums = datums.as_ref().map(|datums| datums as _);
    let plane = sketch
        .plane(datums)
        .map_err(|cause| wire_err(LABEL, cause))?;
    Ok(plane.normal())
}
