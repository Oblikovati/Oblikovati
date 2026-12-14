// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for canonical F12 deformation (`deform`) deserializing
//! `oblikovati_api::wire::featureargs::Deform` (#4259, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingDeformKind, SurfacingOperation},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            eval_scalar_expr, eval_scalar_expr_or, finalize_with_refs, parse_vec3_slice,
            resolve_canonical_surface, single_body_refs,
        },
    },
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
};
use oblikovati_api::wire::featureargs::{Deform, KIND_DEFORM};
use oblikovati_foundation::DomainError;
use serde_json::Value;

struct DeformParams {
    deform_kind: SurfacingDeformKind,
    magnitude: f64,
    axis: u8,
    axis_origin: Option<[f64; 3]>,
    range_min: f64,
    range_max: f64,
    lattice_counts: Option<[usize; 3]>,
}

/// Parse `features.add` for canonical `deform` using `featureargs::Deform`.
pub(crate) fn wire_add_deform(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Deform = serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_DEFORM, e))?;
    let params = parse_and_validate_deform(doc, &args)?;
    let base = resolve_canonical_surface(
        doc,
        eval,
        args.target_feature_id,
        "",
        &args.target_body_key,
        KIND_DEFORM,
    )?;
    let op = build_deform_op(params, base.patch);
    finalize_with_refs(doc, KIND_DEFORM, None, op, single_body_refs(base.geom_ref))
}

fn build_deform_op(
    params: DeformParams,
    base_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> SurfacingOperation {
    SurfacingOperation::DeformSurface {
        kind: params.deform_kind,
        base_surface,
        magnitude: params.magnitude,
        axis: params.axis,
        axis_origin: params.axis_origin,
        range_min: params.range_min,
        range_max: params.range_max,
        lattice_counts: params.lattice_counts,
    }
}

fn parse_and_validate_deform(
    doc: &PartDocument,
    args: &Deform,
) -> Result<DeformParams, DomainError> {
    let (axis, ray_origin) = parse_axis_spec(args.axis.as_deref())?;
    let explicit_origin = parse_vec3_slice(args.axis_origin.as_deref(), "deform.axisOrigin")?;
    let params = DeformParams {
        deform_kind: parse_deform_mode(&args.mode)?,
        magnitude: eval_scalar_expr(doc, &args.magnitude, "deform.magnitude")?,
        axis,
        axis_origin: explicit_origin.or(ray_origin),
        range_min: eval_scalar_expr_or(doc, &args.range_min, 0.0, "deform.rangeMin")?,
        range_max: eval_scalar_expr_or(doc, &args.range_max, 1.0, "deform.rangeMax")?,
        lattice_counts: parse_lattice_counts(args.lattice_counts)?,
    };
    validate_deform_params(&params)?;
    Ok(params)
}

fn parse_deform_mode(raw: &str) -> Result<SurfacingDeformKind, DomainError> {
    match raw.trim() {
        "" | "bend" => Ok(SurfacingDeformKind::Bend),
        "lattice" | "ffd" => Ok(SurfacingDeformKind::LatticeFfd),
        "twist" => Ok(SurfacingDeformKind::Twist),
        "taper" => Ok(SurfacingDeformKind::Taper),
        "stretch" => Ok(SurfacingDeformKind::Stretch),
        other => Err(wire_err(
            "deform.mode",
            format!("lattice|bend|twist|taper|stretch, got {other:?}"),
        )),
    }
}

fn parse_axis_spec(axis: Option<&[f64]>) -> Result<(u8, Option<[f64; 3]>), DomainError> {
    let Some(vec) = axis.filter(|v| !v.is_empty()) else {
        return Ok((0, None));
    };
    let (origin, dir) = extract_ray_parts(vec)?;
    let norm = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !norm.is_finite() || norm <= DIRECTION_TOL {
        return Err(wire_err(
            "deform.axis",
            format!("non-zero axis vector, got {vec:?}"),
        ));
    }
    let unit = [
        dir[0].abs() / norm,
        dir[1].abs() / norm,
        dir[2].abs() / norm,
    ];
    Ok((classify_principal_axis(unit, vec)?, origin))
}

fn extract_ray_parts(vec: &[f64]) -> Result<(Option<[f64; 3]>, [f64; 3]), DomainError> {
    if vec.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            "deform.axis",
            format!("finite axis vector, got {vec:?}"),
        ));
    }
    match *vec {
        [dx, dy, dz] => Ok((None, [dx, dy, dz])),
        [ox, oy, oz, dx, dy, dz] => Ok((Some([ox, oy, oz]), [dx, dy, dz])),
        _ => Err(wire_err(
            "deform.axis",
            format!("3D direction or 6D ray, got len {}", vec.len()),
        )),
    }
}

fn classify_principal_axis(unit: [f64; 3], raw: &[f64]) -> Result<u8, DomainError> {
    let tol = GEOMETRIC_COINCIDENCE_TOL;
    if unit[1] <= tol && unit[2] <= tol {
        return Ok(0);
    }
    if unit[0] <= tol && unit[2] <= tol {
        return Ok(1);
    }
    if unit[0] <= tol && unit[1] <= tol {
        return Ok(2);
    }
    Err(wire_err(
        "deform.axis",
        format!("principal axis vector [1,0,0], [0,1,0], or [0,0,1], got {raw:?}"),
    ))
}

fn parse_lattice_counts(counts: [i64; 3]) -> Result<Option<[usize; 3]>, DomainError> {
    if counts == [0, 0, 0] {
        return Ok(None);
    }
    let mut out = [0usize; 3];
    for (slot, val) in out.iter_mut().zip(counts) {
        *slot = usize::try_from(val).map_err(|_| {
            wire_err(
                "deform.latticeCounts",
                format!("counts in 2..=8, got {counts:?}"),
            )
        })?;
    }
    Ok(Some(out))
}

fn validate_deform_params(params: &DeformParams) -> Result<(), DomainError> {
    validate_deform_magnitude(params.deform_kind, params.magnitude)?;
    validate_deform_range(params.range_min, params.range_max)?;
    validate_lattice_counts(params.lattice_counts)
}

fn validate_deform_magnitude(kind: SurfacingDeformKind, magnitude: f64) -> Result<(), DomainError> {
    if !magnitude.is_finite() {
        return Err(wire_err("deform.magnitude", "finite number"));
    }
    if matches!(kind, SurfacingDeformKind::Stretch) && magnitude <= 0.0 {
        return Err(wire_err(
            "deform.magnitude",
            format!("positive stretch scale, got {magnitude}"),
        ));
    }
    Ok(())
}

fn validate_deform_range(range_min: f64, range_max: f64) -> Result<(), DomainError> {
    let valid = range_min.is_finite()
        && range_max.is_finite()
        && (0.0..=1.0).contains(&range_min)
        && (0.0..=1.0).contains(&range_max)
        && range_min < range_max;
    if !valid {
        return Err(wire_err(
            "deform.range",
            format!("0.0 <= rangeMin < rangeMax <= 1.0, got [{range_min}, {range_max}]"),
        ));
    }
    Ok(())
}

fn validate_lattice_counts(counts: Option<[usize; 3]>) -> Result<(), DomainError> {
    let Some([u, v, w]) = counts else {
        return Ok(());
    };
    if !(2..=8).contains(&u) || !(2..=8).contains(&v) || !(2..=8).contains(&w) {
        return Err(wire_err(
            "deform.latticeCounts",
            format!("counts in 2..=8, got [{u}, {v}, {w}]"),
        ));
    }
    Ok(())
}
