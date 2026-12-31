// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for canonical F05 Class-A surface fillets (`surfaceFillet`) deserializing
//! `oblikovati_api::wire::featureargs::SurfaceFillet` (#4252, #4261).

mod shape;
mod sizes;

pub(super) use self::sizes::parse_curvature_side;
use self::{
    shape::{parse_crown, parse_spans},
    sizes::{parse_fillet_sizes, parse_form_factor},
};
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
            ResolvedSurfaceInput, collect_refs, finalize_with_refs, is_empty_ref,
            parse_continuity_str, resolve_surface_input,
        },
    },
    surfacing::{
        ContinuityOrder,
        fillets_blends::{
            FilletCurvatureSide, FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec,
        },
        primary_surfaces::NurbsSurfacePatch,
    },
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
    let spec = build_fillet_spec(doc, &args, [a.patch, b.patch])?;
    let refs = SurfacingInputRefs {
        body_refs: collect_refs([a.geom_ref, b.geom_ref]),
        ..Default::default()
    };
    let op = SurfacingOperation::SurfaceFillet {
        spec: Box::new(spec),
    };
    finalize_with_refs(doc, KIND_SURFACE_FILLET, op, refs)
}

pub(super) fn resolve_set_surface(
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

fn build_fillet_spec(
    doc: &PartDocument,
    args: &SurfaceFillet,
    surfaces: [NurbsSurfacePatch; 2],
) -> Result<SurfaceFilletSpec, DomainError> {
    let mode = parse_section_mode(&args.section_mode)?;
    let continuity = parse_continuity_str(&args.continuity, "surfaceFillet.continuity")?;
    Ok(SurfaceFilletSpec {
        curvature_side: curvature_side(args, mode, continuity)?,
        crown: parse_crown(doc, args, mode)?,
        spans: parse_spans(args)?,
        form_factor: parse_form_factor(doc, args)?,
        continuity,
        trim_type: parse_trim_type((KIND_SURFACE_FILLET, &args.trim_type))?,
        flip_normal_a: args.flip_normal_a,
        flip_normal_b: args.flip_normal_b,
        mode,
        ..parse_fillet_sizes(doc, args, mode)?.fillet_between(surfaces)
    })
}

fn curvature_side(
    args: &SurfaceFillet,
    mode: SurfaceFilletMode,
    continuity: ContinuityOrder,
) -> Result<FilletCurvatureSide, DomainError> {
    let given = (KIND_SURFACE_FILLET, args.curvature_side.as_str());
    parse_curvature_side(given, has_curvature(mode, continuity))
}

fn has_curvature(mode: SurfaceFilletMode, continuity: ContinuityOrder) -> bool {
    let orders = [
        ContinuityOrder::G2Curvature,
        ContinuityOrder::G3CurvatureRate,
    ];
    let modes = [
        SurfaceFilletMode::G2Curvature,
        SurfaceFilletMode::G3Curvature,
    ];
    modes.contains(&mode) || (mode != SurfaceFilletMode::G0Chamfer && orders.contains(&continuity))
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

pub(super) fn parse_trim_type((kind, raw): (&str, &str)) -> Result<FilletTrimType, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "off" | "none" => Ok(FilletTrimType::None),
        "auto" | "automatic" => Ok(FilletTrimType::Automatic),
        "curvesonsurface" | "manual" => Ok(FilletTrimType::Manual),
        other => Err(wire_err(
            format!("{kind}.trimType"),
            format!("auto|curvesOnSurface|off, got {other:?}"),
        )),
    }
}
