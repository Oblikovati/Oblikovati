// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for canonical F05 Class-A surface fillets (`surfaceFillet`) deserializing
//! `oblikovati_api::wire::featureargs::SurfaceFillet` (#4252, #4261).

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
            ResolvedSurfaceInput, collect_refs, eval_length_expr, eval_scalar_expr_or,
            finalize_with_refs, is_empty_ref, parse_continuity_str, resolve_surface_input,
        },
    },
    surfacing::fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec},
};
use oblikovati_api::wire::featureargs::{KIND_SURFACE_FILLET, SurfaceFillet, SurfacingEntityRef};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for canonical `surfaceFillet` using `featureargs::SurfaceFillet`.
pub(crate) fn wire_add_surface_fillet(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: SurfaceFillet =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_SURFACE_FILLET, e))?;
    let a = resolve_set_surface(doc, eval, args.set_a.as_deref(), "surfaceFillet.setA")?;
    let b = resolve_set_surface(doc, eval, args.set_b.as_deref(), "surfaceFillet.setB")?;
    let spec = build_fillet_spec(doc, &args, a.patch, b.patch)?;
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    let op = SurfacingOperation::SurfaceFillet {
        spec: Box::new(spec),
    };
    finalize_with_refs(doc, KIND_SURFACE_FILLET, op, refs)
}

fn resolve_set_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    set: Option<&[SurfacingEntityRef]>,
    label: &str,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let first = set
        .and_then(<[SurfacingEntityRef]>::first)
        .filter(|r| !is_empty_ref(r))
        .ok_or_else(|| wire_err(label, "non-empty SurfacingEntityRef array"))?;
    resolve_surface_input(doc, eval, first, label)
}

type FilletParams = (
    SurfaceFilletMode,
    f64,
    f64,
    crate::surfacing::ContinuityOrder,
    FilletTrimType,
);

fn parse_fillet_params(
    doc: &PartDocument,
    args: &SurfaceFillet,
) -> Result<FilletParams, DomainError> {
    let mode = parse_section_mode(&args.section_mode)?;
    let radius = parse_fillet_radius(doc, args, mode)?;
    let form = eval_scalar_expr_or(doc, &args.form_factor, 1.0, "surfaceFillet.formFactor")?;
    let continuity = parse_continuity_str(&args.continuity, "surfaceFillet.continuity")?;
    let trim = parse_trim_type(&args.trim_type)?;
    Ok((mode, radius, form, continuity, trim))
}

fn build_fillet_spec(
    doc: &PartDocument,
    args: &SurfaceFillet,
    surface_a: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    surface_b: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
) -> Result<SurfaceFilletSpec, DomainError> {
    let params = parse_fillet_params(doc, args)?;
    Ok(assemble_fillet_spec(args, surface_a, surface_b, params))
}

fn assemble_fillet_spec(
    args: &SurfaceFillet,
    surface_a: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    surface_b: crate::surfacing::primary_surfaces::NurbsSurfacePatch,
    (mode, radius, form_factor, continuity, trim_type): FilletParams,
) -> SurfaceFilletSpec {
    SurfaceFilletSpec {
        surface_a,
        surface_b,
        mode,
        radius,
        radius_law: None,
        form_factor,
        continuity,
        trim_type,
        flip_normal_a: args.flip_normal_a,
        flip_normal_b: args.flip_normal_b,
        u_samples: 9,
    }
}

fn parse_fillet_radius(
    doc: &PartDocument,
    args: &SurfaceFillet,
    mode: SurfaceFilletMode,
) -> Result<f64, DomainError> {
    let raw = if matches!(mode, SurfaceFilletMode::Chordal) && !args.chordal_width.trim().is_empty()
    {
        args.chordal_width.as_str()
    } else {
        args.radius.as_str()
    };
    let radius = eval_length_expr(doc, raw, "surfaceFillet.radius")?;
    if !radius.is_finite() || radius <= 0.0 {
        return Err(wire_err(
            "surfaceFillet.radius",
            format!("positive finite radius, got {radius}"),
        ));
    }
    Ok(radius)
}

fn parse_section_mode(raw: &str) -> Result<SurfaceFilletMode, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "circular" => Ok(SurfaceFilletMode::Circular),
        "chordal" => Ok(SurfaceFilletMode::Chordal),
        "g2curvature" | "g2" => Ok(SurfaceFilletMode::G2Curvature),
        "g3" | "g3curvature" => Ok(SurfaceFilletMode::G3Curvature),
        "g1" | "g1tangent" => Ok(SurfaceFilletMode::G1Tangent),
        "g0" | "g0chamfer" | "chamfer" => Ok(SurfaceFilletMode::G0Chamfer),
        other => Err(wire_err(
            "surfaceFillet.sectionMode",
            format!("circular|chordal|g2Curvature|g3, got {other:?}"),
        )),
    }
}

fn parse_trim_type(raw: &str) -> Result<FilletTrimType, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "off" | "none" => Ok(FilletTrimType::None),
        "auto" | "automatic" => Ok(FilletTrimType::Automatic),
        "curvesonsurface" | "manual" => Ok(FilletTrimType::Manual),
        other => Err(wire_err(
            "surfaceFillet.trimType",
            format!("auto|curvesOnSurface|off, got {other:?}"),
        )),
    }
}
