// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F12 FFD lattice deformation and global space deformers
//! (`bend`, `twist`, `taper`, `stretch`) deserializing canonical
//! `oblikovati_api::wire::featureargs::Deform` (#4259, #4261).
//! Target bodies resolve via canonical `(FeatureId, ReferenceKey)` selectors, record `reads()`,
//! and supersede the consumed target body in place.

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
            eval_scalar_expr, eval_scalar_expr_or, finalize_with_refs, opt_name,
            resolve_canonical_target_surface, single_body_refs,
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
    range_min: f64,
    range_max: f64,
    lattice_counts: Option<[usize; 3]>,
}

/// Parse `features.add` for F12 deform surfacing kinds (`deform`, `deformSurface`, `latticeFfd`,
/// `bendDeform`, `twistDeform`, `taperDeform`, `stretchDeform`) using canonical `featureargs::Deform`.
pub(crate) fn wire_add_surfacing_deform(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Deform = serde_json::from_value(p.clone()).map_err(|e| wire_err(kind, e))?;
    let params = parse_and_validate_deform(doc, kind, p, &args)?;
    let base = resolve_canonical_target_surface(
        doc,
        eval,
        p,
        args.target_feature_id,
        "",
        &args.target_body_key,
        kind,
    )?;
    let op = build_deform_op(params, base.patch);
    finalize_with_refs(doc, kind, opt_name(p), op, single_body_refs(base.geom_ref))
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
        range_min: params.range_min,
        range_max: params.range_max,
        lattice_counts: params.lattice_counts,
    }
}

fn parse_and_validate_deform(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
    args: &Deform,
) -> Result<DeformParams, DomainError> {
    let mode = (!args.mode.trim().is_empty()).then_some(args.mode.as_str());
    let params = DeformParams {
        deform_kind: resolve_deform_kind(kind, mode)?,
        magnitude: eval_scalar_expr(doc, &args.magnitude, &format!("{kind}.magnitude"))?,
        axis: parse_axis_vec(args.axis.as_deref(), kind)?,
        range_min: eval_scalar_expr_or(doc, &args.range_min, 0.0, &format!("{kind}.rangeMin"))?,
        range_max: eval_scalar_expr_or(doc, &args.range_max, 1.0, &format!("{kind}.rangeMax"))?,
        lattice_counts: parse_lattice_counts(p, args.lattice_counts, kind)?,
    };
    validate_axis_origin(args.axis_origin.as_deref(), kind)?;
    validate_deform_params(kind, &params)?;
    Ok(params)
}

fn resolve_deform_kind(kind: &str, mode: Option<&str>) -> Result<SurfacingDeformKind, DomainError> {
    let raw = match kind {
        "deformSurface" | KIND_DEFORM => mode.map(str::trim).unwrap_or("bend"),
        other => other,
    };
    match raw {
        "latticeFfd" | "lattice" | "ffd" => Ok(SurfacingDeformKind::LatticeFfd),
        "bendDeform" | "bend" => Ok(SurfacingDeformKind::Bend),
        "twistDeform" | "twist" => Ok(SurfacingDeformKind::Twist),
        "taperDeform" | "taper" => Ok(SurfacingDeformKind::Taper),
        "stretchDeform" | "stretch" => Ok(SurfacingDeformKind::Stretch),
        other => Err(wire_err(
            "deform mode",
            format!("lattice|bend|twist|taper|stretch, got {other:?}"),
        )),
    }
}

/// Map canonical `Deform.axis` (`[dx, dy, dz]` or `[ox, oy, oz, dx, dy, dz]`) to principal axis index.
fn parse_axis_vec(axis: Option<&[f64]>, kind: &str) -> Result<u8, DomainError> {
    let Some(vec) = axis.filter(|v| !v.is_empty()) else {
        return Ok(0);
    };
    let dir = extract_direction_vector(vec, kind)?;
    let norm = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if !norm.is_finite() || norm <= DIRECTION_TOL {
        return Err(wire_err(
            format!("{kind}.axis"),
            format!("non-zero principal axis vector, got {vec:?}"),
        ));
    }
    classify_principal_axis(
        [
            dir[0].abs() / norm,
            dir[1].abs() / norm,
            dir[2].abs() / norm,
        ],
        vec,
        kind,
    )
}

fn extract_direction_vector(vec: &[f64], kind: &str) -> Result<[f64; 3], DomainError> {
    if vec.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            format!("{kind}.axis"),
            format!("finite axis vector, got {vec:?}"),
        ));
    }
    match vec {
        &[dx, dy, dz] | &[_, _, _, dx, dy, dz] => Ok([dx, dy, dz]),
        _ => Err(wire_err(
            format!("{kind}.axis"),
            format!(
                "3D direction [dx, dy, dz] or 6D ray [ox, oy, oz, dx, dy, dz], got len {}",
                vec.len()
            ),
        )),
    }
}

fn classify_principal_axis(unit: [f64; 3], raw: &[f64], kind: &str) -> Result<u8, DomainError> {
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
        format!("{kind}.axis"),
        format!("principal axis vector [1,0,0], [0,1,0], or [0,0,1], got {raw:?}"),
    ))
}

fn validate_axis_origin(origin: Option<&[f64]>, kind: &str) -> Result<(), DomainError> {
    let Some(orig) = origin.filter(|v| !v.is_empty()) else {
        return Ok(());
    };
    if orig.len() != 3 || orig.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            format!("{kind}.axisOrigin"),
            format!("finite 3D origin [x, y, z], got {orig:?}"),
        ));
    }
    Ok(())
}

fn parse_lattice_counts(
    p: &Value,
    counts: [i64; 3],
    kind: &str,
) -> Result<Option<[usize; 3]>, DomainError> {
    if p.get("latticeCounts").filter(|v| !v.is_null()).is_none() {
        return Ok(None);
    }
    let to_usize = |v: i64| {
        usize::try_from(v).map_err(|_| {
            wire_err(
                format!("{kind}.latticeCounts"),
                format!("counts in 2..=8, got {counts:?}"),
            )
        })
    };
    Ok(Some([
        to_usize(counts[0])?,
        to_usize(counts[1])?,
        to_usize(counts[2])?,
    ]))
}

fn validate_deform_params(kind: &str, params: &DeformParams) -> Result<(), DomainError> {
    validate_deform_magnitude(kind, params.deform_kind, params.magnitude)?;
    validate_deform_range(kind, params.range_min, params.range_max)?;
    validate_lattice_counts(kind, params.lattice_counts)
}

fn validate_deform_magnitude(
    kind: &str,
    deform_kind: SurfacingDeformKind,
    magnitude: f64,
) -> Result<(), DomainError> {
    if !magnitude.is_finite() {
        return Err(wire_err(format!("{kind}.magnitude"), "finite number"));
    }
    if matches!(deform_kind, SurfacingDeformKind::Stretch) && magnitude <= 0.0 {
        return Err(wire_err(
            format!("{kind}.magnitude"),
            format!("positive stretch scale, got {magnitude}"),
        ));
    }
    Ok(())
}

fn validate_deform_range(kind: &str, range_min: f64, range_max: f64) -> Result<(), DomainError> {
    let valid = range_min.is_finite()
        && range_max.is_finite()
        && (0.0..=1.0).contains(&range_min)
        && (0.0..=1.0).contains(&range_max)
        && range_min < range_max;
    if !valid {
        return Err(wire_err(
            format!("{kind}.range"),
            format!("0.0 <= rangeMin < rangeMax <= 1.0, got [{range_min}, {range_max}]"),
        ));
    }
    Ok(())
}

fn validate_lattice_counts(kind: &str, counts: Option<[usize; 3]>) -> Result<(), DomainError> {
    let Some([u, v, w]) = counts else {
        return Ok(());
    };
    if !(2..=8).contains(&u) || !(2..=8).contains(&v) || !(2..=8).contains(&w) {
        return Err(wire_err(
            format!("{kind}.latticeCounts"),
            format!("counts in 2..=8, got [{u}, {v}, {w}]"),
        ));
    }
    Ok(())
}
