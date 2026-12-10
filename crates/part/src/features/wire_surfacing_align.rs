// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F07 surface continuity alignment, rebuild, fairing, and 3D curve editing (#4254).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::wire_helpers::wire_err,
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        align_rebuild::{AlignSurfaceOptions, fair_curve_with_tangent_lock, rebuild_curve},
        curve_tools::{planarize_curve, reverse_curve},
        primary_surfaces::NurbsSurfacePatch,
        symmetry::SurfaceBoundaryEdge,
    },
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

fn default_smoothing_factor() -> f64 {
    0.5
}

fn default_fair_iterations() -> usize {
    10
}

fn default_true() -> bool {
    true
}

fn default_edge_influence() -> f64 {
    1.0
}

/// Parse `features.add` for F07 continuity align, rebuild, fairing, and curve-edit kinds.
pub(crate) fn wire_add_surfacing_align(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op) = match kind {
        "alignSurface" => parse_align_surface(p)?,
        "rebuildSurface" => parse_rebuild_surface(p)?,
        "fairSurface" => parse_fair_surface(p)?,
        "reverseCurve" => parse_reverse_curve(p)?,
        "rebuildCurve" => parse_rebuild_curve(p)?,
        "fairCurve" => parse_fair_curve(p)?,
        "planarizeCurve" => parse_planarize_curve(p)?,
        other => {
            return Err(wire_err(
                "surfacing align/rebuild kind",
                format!(
                    "alignSurface|rebuildSurface|fairSurface|reverseCurve|rebuildCurve|fairCurve|planarizeCurve, got {other:?}"
                ),
            ));
        }
    };
    let prefix = op.default_feature_prefix();
    let def = SurfacingFeatureDefinition::new(op).map_err(|e| wire_err(kind, e))?;
    let name = requested
        .filter(|n| !n.trim().is_empty())
        .unwrap_or_else(|| format!("{prefix}{}", doc.features().features().len() + 1));
    Ok((name, PartFeatureDefinition::Surfacing(Box::new(def))))
}

fn parse_align_surface(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: AlignSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("alignSurface", e))?;
    Ok((
        args.name,
        SurfacingOperation::AlignSurface {
            master_surface: args.master_surface,
            master_edge: args.master_edge,
            slave_surface: args.slave_surface,
            slave_edge: args.slave_edge,
            continuity: args.continuity,
            gap: args.gap,
            options: args.options,
        },
    ))
}

fn parse_rebuild_surface(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: RebuildSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("rebuildSurface", e))?;
    if args.u_spans == 0 || args.v_spans == 0 {
        return Err(wire_err(
            "rebuildSurface.spans",
            "uSpans >= 1 and vSpans >= 1",
        ));
    }
    Ok((
        args.name,
        SurfacingOperation::RebuildSurface {
            base_surface: args.base_surface,
            u_degree: args.u_degree,
            v_degree: args.v_degree,
            u_spans: args.u_spans,
            v_spans: args.v_spans,
            non_rational: args.non_rational,
            max_deviation: args.max_deviation,
        },
    ))
}

fn parse_fair_surface(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: FairSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("fairSurface", e))?;
    if !args.smoothing_factor.is_finite()
        || args.smoothing_factor <= 0.0
        || args.smoothing_factor > 1.0
    {
        return Err(wire_err(
            "fairSurface.smoothingFactor",
            "finite value in (0.0, 1.0]",
        ));
    }
    Ok((
        args.name,
        SurfacingOperation::FairSurface {
            base_surface: args.base_surface,
            smoothing_factor: args.smoothing_factor,
            iterations: args.iterations,
            lock_boundary: args.lock_boundary,
            smooth_u: args.smooth_u,
            smooth_v: args.smooth_v,
            edge_influence: args.edge_influence,
        },
    ))
}

fn parse_reverse_curve(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: ReverseCurveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("reverseCurve", e))?;
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::ReverseCurve,
            curve: reverse_curve(&args.curve),
        },
    ))
}

fn parse_rebuild_curve(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: RebuildCurveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("rebuildCurve", e))?;
    let rebuilt = rebuild_curve(&args.curve, args.degree, args.spans)
        .map_err(|e| wire_err("rebuildCurve", e))?;
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::RebuildCurve,
            curve: rebuilt.curve,
        },
    ))
}

fn parse_fair_curve(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: FairCurveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("fairCurve", e))?;
    let faired = fair_curve_with_tangent_lock(
        &args.curve,
        args.smoothing_factor,
        args.iterations,
        args.lock_end_tangents,
    )
    .map_err(|e| wire_err("fairCurve", e))?;
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::FairCurve,
            curve: faired,
        },
    ))
}

fn parse_planarize_curve(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: PlanarizeCurveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("planarizeCurve", e))?;
    let flat = planarize_curve(&args.curve, args.plane_origin, args.plane_normal)
        .map_err(|e| wire_err("planarizeCurve", e))?;
    Ok((
        args.name,
        SurfacingOperation::Curve3D {
            kind: SurfacingCurveKind::PlanarizeCurve,
            curve: flat,
        },
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AlignSurfaceWireArgs {
    #[serde(default)]
    name: Option<String>,
    master_surface: NurbsSurfacePatch,
    master_edge: SurfaceBoundaryEdge,
    slave_surface: NurbsSurfacePatch,
    slave_edge: SurfaceBoundaryEdge,
    continuity: ContinuityOrder,
    #[serde(default)]
    gap: Option<f64>,
    #[serde(default)]
    options: Option<AlignSurfaceOptions>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RebuildSurfaceWireArgs {
    #[serde(default)]
    name: Option<String>,
    base_surface: NurbsSurfacePatch,
    u_degree: usize,
    v_degree: usize,
    u_spans: usize,
    v_spans: usize,
    #[serde(default)]
    non_rational: bool,
    #[serde(default)]
    max_deviation: Option<f64>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FairSurfaceWireArgs {
    #[serde(default)]
    name: Option<String>,
    base_surface: NurbsSurfacePatch,
    #[serde(default = "default_smoothing_factor")]
    smoothing_factor: f64,
    #[serde(default = "default_fair_iterations")]
    iterations: usize,
    #[serde(default = "default_true")]
    lock_boundary: bool,
    #[serde(default = "default_true")]
    smooth_u: bool,
    #[serde(default = "default_true")]
    smooth_v: bool,
    #[serde(default = "default_edge_influence")]
    edge_influence: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ReverseCurveWireArgs {
    #[serde(default)]
    name: Option<String>,
    curve: NurbsCurve3D,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RebuildCurveWireArgs {
    #[serde(default)]
    name: Option<String>,
    curve: NurbsCurve3D,
    degree: usize,
    spans: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FairCurveWireArgs {
    #[serde(default)]
    name: Option<String>,
    curve: NurbsCurve3D,
    #[serde(default = "default_smoothing_factor")]
    smoothing_factor: f64,
    #[serde(default = "default_fair_iterations")]
    iterations: usize,
    #[serde(default)]
    lock_end_tangents: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlanarizeCurveWireArgs {
    #[serde(default)]
    name: Option<String>,
    curve: NurbsCurve3D,
    #[serde(default)]
    plane_origin: Option<[f64; 3]>,
    #[serde(default)]
    plane_normal: Option<[f64; 3]>,
}
