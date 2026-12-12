// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F05 Class-A fillets, freeform blends, and automotive flanges (#4252, #4261).
//! All surface inputs resolve via canonical `(FeatureId, ReferenceKey)` selectors and record `reads()`.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingInputRefs, SurfacingOperation},
    },
    features::{
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            ResolvedSurfaceInput, collect_refs, finalize_with_refs, opt_bool, opt_f64, opt_name,
            opt_serde, opt_usize, opt_vec3, parse_scalar_length, parse_scalar_number,
            resolve_surface_field, resolve_surface_value,
        },
    },
    surfacing::{
        ContinuityOrder,
        fillets_blends::{
            FlangeDirection, FlangeSpec, FreeformBlendSpec, SurfaceEdgeSide, SurfaceFilletMode,
            SurfaceFilletSpec,
        },
    },
};
use oblikovati_api::wire::featureargs::KIND_SURFACE_FILLET;
use oblikovati_foundation::DomainError;
use serde_json::Value;

type ParsedSurfacing = (Option<String>, SurfacingOperation, SurfacingInputRefs);

/// Parse `features.add` for F05 Class-A fillet/blend/flange kinds (`surfaceFillet`, `freeformBlend`, `flange`).
pub(crate) fn wire_add_surfacing_fillet(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op, refs) = match kind {
        KIND_SURFACE_FILLET => parse_surface_fillet(doc, eval, p)?,
        "freeformBlend" => parse_freeform_blend(doc, eval, p)?,
        "flange" => parse_flange(doc, eval, p)?,
        other => {
            return Err(wire_err(
                "surfacing fillet kind",
                format!("surfaceFillet|freeformBlend|flange, got {other:?}"),
            ));
        }
    };
    finalize_with_refs(doc, kind, requested, op, refs)
}

fn parse_surface_fillet(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    if let Some(spec) = opt_serde::<SurfaceFilletSpec>(p, "spec") {
        let op = SurfacingOperation::SurfaceFillet {
            spec: Box::new(spec),
        };
        return Ok((opt_name(p), op, SurfacingInputRefs::default()));
    }
    let (a, b) = resolve_surface_pair(doc, eval, p, KIND_SURFACE_FILLET)?;
    let spec = build_fillet_spec(doc, p, a.patch, b.patch)?;
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    Ok((
        opt_name(p),
        SurfacingOperation::SurfaceFillet {
            spec: Box::new(spec),
        },
        refs,
    ))
}

fn build_fillet_spec(
    doc: &PartDocument,
    p: &Value,
    surface_a: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    surface_b: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> Result<SurfaceFilletSpec, DomainError> {
    let radius = parse_scalar_length(doc, p, "radius", 1.0)?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(wire_err("surfaceFillet.radius", "positive finite radius"));
    }
    Ok(SurfaceFilletSpec {
        surface_a,
        surface_b,
        mode: opt_serde(p, "mode")
            .or_else(|| opt_serde(p, "sectionMode"))
            .unwrap_or(SurfaceFilletMode::Circular),
        radius,
        radius_law: None,
        form_factor: parse_scalar_number(doc, p, "formFactor", 1.0, "formFactor")?,
        continuity: opt_serde(p, "continuity").unwrap_or(ContinuityOrder::G1Tangent),
        trim_type: opt_serde(p, "trimType").unwrap_or_default(),
        flip_normal_a: opt_bool(p, "flipNormalA").unwrap_or(false),
        flip_normal_b: opt_bool(p, "flipNormalB").unwrap_or(false),
        u_samples: opt_usize(p, "uSamples").unwrap_or(9),
    })
}

fn parse_freeform_blend(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    if let Some(spec) = opt_serde::<FreeformBlendSpec>(p, "spec") {
        let op = SurfacingOperation::FreeformBlend {
            spec: Box::new(spec),
        };
        return Ok((opt_name(p), op, SurfacingInputRefs::default()));
    }
    let (a, b) = resolve_surface_pair(doc, eval, p, "freeformBlend")?;
    let spec = build_freeform_blend_spec(p, a.patch, b.patch);
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    Ok((
        opt_name(p),
        SurfacingOperation::FreeformBlend {
            spec: Box::new(spec),
        },
        refs,
    ))
}

fn build_freeform_blend_spec(
    p: &Value,
    surface_a: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    surface_b: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> FreeformBlendSpec {
    let default_cont = opt_serde(p, "continuity").unwrap_or(ContinuityOrder::G2Curvature);
    FreeformBlendSpec {
        surface_a,
        edge_a: opt_serde(p, "edgeA").unwrap_or(SurfaceEdgeSide::UMax),
        surface_b,
        edge_b: opt_serde(p, "edgeB").unwrap_or(SurfaceEdgeSide::UMin),
        continuity_a: opt_serde(p, "continuityA").unwrap_or(default_cont),
        continuity_b: opt_serde(p, "continuityB").unwrap_or(default_cont),
        scale_a: opt_f64(p, "scaleA").unwrap_or(1.0),
        scale_b: opt_f64(p, "scaleB").unwrap_or(1.0),
        crown: opt_f64(p, "crown").unwrap_or(0.0),
        flip_edge_b: opt_bool(p, "flipEdgeB").unwrap_or(false),
    }
}

fn parse_flange(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<ParsedSurfacing, DomainError> {
    if let Some(spec) = opt_serde::<FlangeSpec>(p, "spec") {
        return Ok((
            opt_name(p),
            SurfacingOperation::Flange {
                spec: Box::new(spec),
            },
            SurfacingInputRefs::default(),
        ));
    }
    let base = resolve_surface_field(
        doc,
        eval,
        p,
        &["baseRef", "targetRef", "baseSurface"],
        "targetFeatureId",
        &["targetFaceKey", "targetBodyKey", "referenceKey", "bodyKey"],
        "flange.baseSurface",
    )?;
    let spec = build_flange_spec(p, base.patch);
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([base.geom_ref]),
        ..Default::default()
    };
    Ok((
        opt_name(p),
        SurfacingOperation::Flange {
            spec: Box::new(spec),
        },
        refs,
    ))
}

fn build_flange_spec(
    p: &Value,
    base_surface: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> FlangeSpec {
    let direction = opt_serde(p, "direction")
        .or_else(|| opt_vec3(p, "pullDirection").map(FlangeDirection::PullDirection))
        .unwrap_or(FlangeDirection::SurfaceNormal);
    FlangeSpec {
        base_surface,
        edge: opt_serde(p, "edge").unwrap_or(SurfaceEdgeSide::UMax),
        direction,
        draft_angle_deg: opt_f64(p, "draftAngleDeg")
            .or_else(|| opt_f64(p, "angleDeg"))
            .unwrap_or(0.0),
        length: opt_f64(p, "length")
            .or_else(|| opt_f64(p, "height"))
            .unwrap_or(1.0),
        crown: opt_f64(p, "crown").unwrap_or(0.0),
        flip: opt_bool(p, "flip").unwrap_or(false),
    }
}

fn resolve_surface_pair(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
    label: &str,
) -> Result<(ResolvedSurfaceInput, ResolvedSurfaceInput), DomainError> {
    let val_a = first_set_or_obj_value(p, "setA", &["surfaceARef", "surfaceA"], label)?;
    let val_b = first_set_or_obj_value(p, "setB", &["surfaceBRef", "surfaceB"], label)?;
    let a = resolve_surface_value(doc, eval, val_a, &format!("{label}.surfaceA"))?;
    let b = resolve_surface_value(doc, eval, val_b, &format!("{label}.surfaceB"))?;
    Ok((a, b))
}

fn first_set_or_obj_value<'a>(
    p: &'a Value,
    set_key: &str,
    obj_keys: &[&str],
    label: &str,
) -> Result<&'a Value, DomainError> {
    if let Some(arr) = p.get(set_key).and_then(Value::as_array) {
        return arr.first().ok_or_else(|| {
            wire_err(
                format!("{label}.{set_key}"),
                "non-empty SurfacingEntityRef array",
            )
        });
    }
    for &k in obj_keys {
        if let Some(v) = p.get(k).filter(|v| !v.is_null()) {
            return Ok(v);
        }
    }
    Err(wire_err(label, format!("{set_key} or {}", obj_keys[0])))
}
