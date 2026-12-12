// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F12 FFD lattice deformation and global space deformers
//! (`bend`, `twist`, `taper`, `stretch`) (#4259, #4261).
//! Target bodies resolve via canonical `(FeatureId, ReferenceKey)` selectors, record `reads()`,
//! and supersede the consumed target body in place.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingDeformKind, SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            collect_refs, finalize_with_refs, opt_name, parse_scalar_number, resolve_surface_field,
        },
    },
};
use oblikovati_api::wire::featureargs::KIND_DEFORM;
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
/// `bendDeform`, `twistDeform`, `taperDeform`, `stretchDeform`).
pub(crate) fn wire_add_surfacing_deform(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let params = parse_and_validate_deform(doc, kind, p)?;
    let base = resolve_surface_field(
        doc,
        eval,
        p,
        &["baseRef", "targetRef", "baseSurface"],
        "targetFeatureId",
        &["targetBodyKey", "targetFaceKey", "referenceKey", "bodyKey"],
        kind,
    )?;
    let op = SurfacingOperation::DeformSurface {
        kind: params.deform_kind,
        base_surface: base.patch,
        magnitude: params.magnitude,
        axis: params.axis,
        range_min: params.range_min,
        range_max: params.range_max,
        lattice_counts: params.lattice_counts,
    };
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([base.geom_ref]),
        ..Default::default()
    };
    finalize_with_refs(doc, kind, opt_name(p), op, refs)
}

fn parse_and_validate_deform(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<DeformParams, DomainError> {
    let mode = p
        .get("mode")
        .or_else(|| p.get("operation"))
        .and_then(Value::as_str);
    let deform_kind = resolve_deform_kind(kind, mode)?;
    let magnitude = parse_magnitude(doc, p, kind)?;
    let axis = parse_axis(p, kind)?;
    let range_min = parse_scalar_number(doc, p, "rangeMin", 0.0, &format!("{kind}.rangeMin"))?;
    let range_max = parse_scalar_number(doc, p, "rangeMax", 1.0, &format!("{kind}.rangeMax"))?;
    let lattice_counts = parse_lattice_counts(p, kind)?;
    let params = DeformParams {
        deform_kind,
        magnitude,
        axis,
        range_min,
        range_max,
        lattice_counts,
    };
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
            "deformSurface mode",
            format!("latticeFfd|bend|twist|taper|stretch, got {other:?}"),
        )),
    }
}

fn parse_magnitude(doc: &PartDocument, p: &Value, kind: &str) -> Result<f64, DomainError> {
    let label = format!("{kind}.magnitude");
    if p.get("magnitude").filter(|v| !v.is_null()).is_none() {
        return Err(wire_err(label, "finite number or expression"));
    }
    parse_scalar_number(doc, p, "magnitude", 0.0, &label)
}

fn parse_axis(p: &Value, kind: &str) -> Result<u8, DomainError> {
    let Some(val) = p.get("axis").filter(|v| !v.is_null()) else {
        return Ok(0);
    };
    let Some(idx) = val.as_u64() else {
        return Err(wire_err(format!("{kind}.axis"), "0 (X), 1 (Y), or 2 (Z)"));
    };
    u8::try_from(idx)
        .map_err(|_| wire_err(format!("{kind}.axis"), format!("0, 1, or 2, got {idx}")))
}

fn parse_lattice_counts(p: &Value, kind: &str) -> Result<Option<[usize; 3]>, DomainError> {
    let Some(val) = p.get("latticeCounts").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let counts: [usize; 3] = serde_json::from_value(val.clone())
        .map_err(|e| wire_err(format!("{kind}.latticeCounts"), e))?;
    Ok(Some(counts))
}

fn validate_deform_params(kind: &str, params: &DeformParams) -> Result<(), DomainError> {
    validate_deform_magnitude(kind, params.deform_kind, params.magnitude)?;
    if params.axis > 2 {
        return Err(wire_err(
            format!("{kind}.axis"),
            format!("0 (X), 1 (Y), or 2 (Z), got {}", params.axis),
        ));
    }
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
