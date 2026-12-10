// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F05 Class-A fillets, freeform blends, and automotive flanges (#4252).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::wire_helpers::wire_err,
    surfacing::{
        ContinuityOrder,
        fillets_blends::{
            FilletTrimType, FlangeDirection, FlangeSpec, FreeformBlendSpec, SurfaceEdgeSide,
            SurfaceFilletMode, SurfaceFilletSpec,
        },
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

/// Parse `features.add` for F05 Class-A fillet/blend/flange kinds (`surfaceFillet`, `freeformBlend`, `flange`).
pub(crate) fn wire_add_surfacing_fillet(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op) = match kind {
        "surfaceFillet" => parse_surface_fillet(p)?,
        "freeformBlend" => parse_freeform_blend(p)?,
        "flange" => parse_flange(p)?,
        other => {
            return Err(wire_err(
                "surfacing fillet kind",
                format!("surfaceFillet|freeformBlend|flange, got {other:?}"),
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

fn parse_surface_fillet(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: SurfaceFilletWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("surfaceFillet", e))?;
    let spec = match args.spec {
        Some(spec) => spec,
        None => {
            let surface_a = args
                .surface_a
                .ok_or_else(|| wire_err("surfaceFillet", "spec or surfaceA/surfaceB"))?;
            let surface_b = args
                .surface_b
                .ok_or_else(|| wire_err("surfaceFillet", "surfaceB"))?;
            let radius = args.radius.unwrap_or(1.0);
            if !radius.is_finite() || radius <= 0.0 {
                return Err(wire_err("surfaceFillet.radius", "positive finite radius"));
            }
            SurfaceFilletSpec {
                surface_a,
                surface_b,
                mode: args.mode.unwrap_or(SurfaceFilletMode::Circular),
                radius,
                radius_law: None,
                form_factor: args.form_factor.unwrap_or(1.0),
                continuity: args.continuity.unwrap_or(ContinuityOrder::G1Tangent),
                trim_type: args.trim_type.unwrap_or_default(),
                flip_normal_a: args.flip_normal_a.unwrap_or(false),
                flip_normal_b: args.flip_normal_b.unwrap_or(false),
                u_samples: args.u_samples.unwrap_or(9),
            }
        }
    };
    Ok((
        args.name,
        SurfacingOperation::SurfaceFillet {
            spec: Box::new(spec),
        },
    ))
}

fn parse_freeform_blend(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: FreeformBlendWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("freeformBlend", e))?;
    let spec = match args.spec {
        Some(spec) => spec,
        None => {
            let surface_a = args
                .surface_a
                .ok_or_else(|| wire_err("freeformBlend", "spec or surfaceA/surfaceB"))?;
            let surface_b = args
                .surface_b
                .ok_or_else(|| wire_err("freeformBlend", "surfaceB"))?;
            let default_cont = args.continuity.unwrap_or(ContinuityOrder::G2Curvature);
            FreeformBlendSpec {
                surface_a,
                edge_a: args.edge_a.unwrap_or(SurfaceEdgeSide::UMax),
                surface_b,
                edge_b: args.edge_b.unwrap_or(SurfaceEdgeSide::UMin),
                continuity_a: args.continuity_a.unwrap_or(default_cont),
                continuity_b: args.continuity_b.unwrap_or(default_cont),
                scale_a: args.scale_a.unwrap_or(1.0),
                scale_b: args.scale_b.unwrap_or(1.0),
                crown: args.crown.unwrap_or(0.0),
                flip_edge_b: args.flip_edge_b.unwrap_or(false),
            }
        }
    };
    Ok((
        args.name,
        SurfacingOperation::FreeformBlend {
            spec: Box::new(spec),
        },
    ))
}

fn parse_flange(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: FlangeWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("flange", e))?;
    let spec = match args.spec {
        Some(spec) => spec,
        None => {
            let base_surface = args
                .base_surface
                .ok_or_else(|| wire_err("flange", "spec or baseSurface"))?;
            let direction = args
                .direction
                .or_else(|| args.pull_direction.map(FlangeDirection::PullDirection))
                .unwrap_or(FlangeDirection::SurfaceNormal);
            FlangeSpec {
                base_surface,
                edge: args.edge.unwrap_or(SurfaceEdgeSide::UMax),
                direction,
                draft_angle_deg: args.draft_angle_deg.or(args.angle_deg).unwrap_or(0.0),
                length: args.length.or(args.height).unwrap_or(1.0),
                crown: args.crown.unwrap_or(0.0),
                flip: args.flip.unwrap_or(false),
            }
        }
    };
    Ok((
        args.name,
        SurfacingOperation::Flange {
            spec: Box::new(spec),
        },
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceFilletWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    spec: Option<SurfaceFilletSpec>,
    #[serde(default)]
    surface_a: Option<NurbsSurfacePatch>,
    #[serde(default)]
    surface_b: Option<NurbsSurfacePatch>,
    #[serde(default)]
    mode: Option<SurfaceFilletMode>,
    #[serde(default)]
    radius: Option<f64>,
    #[serde(default)]
    form_factor: Option<f64>,
    #[serde(default)]
    continuity: Option<ContinuityOrder>,
    #[serde(default)]
    trim_type: Option<FilletTrimType>,
    #[serde(default)]
    flip_normal_a: Option<bool>,
    #[serde(default)]
    flip_normal_b: Option<bool>,
    #[serde(default)]
    u_samples: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FreeformBlendWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    spec: Option<FreeformBlendSpec>,
    #[serde(default)]
    surface_a: Option<NurbsSurfacePatch>,
    #[serde(default)]
    surface_b: Option<NurbsSurfacePatch>,
    #[serde(default)]
    edge_a: Option<SurfaceEdgeSide>,
    #[serde(default)]
    edge_b: Option<SurfaceEdgeSide>,
    #[serde(default)]
    continuity: Option<ContinuityOrder>,
    #[serde(default)]
    continuity_a: Option<ContinuityOrder>,
    #[serde(default)]
    continuity_b: Option<ContinuityOrder>,
    #[serde(default)]
    scale_a: Option<f64>,
    #[serde(default)]
    scale_b: Option<f64>,
    #[serde(default)]
    crown: Option<f64>,
    #[serde(default)]
    flip_edge_b: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FlangeWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    spec: Option<FlangeSpec>,
    #[serde(default)]
    base_surface: Option<NurbsSurfacePatch>,
    #[serde(default)]
    edge: Option<SurfaceEdgeSide>,
    #[serde(default)]
    direction: Option<FlangeDirection>,
    #[serde(default)]
    pull_direction: Option<[f64; 3]>,
    #[serde(default)]
    draft_angle_deg: Option<f64>,
    #[serde(default)]
    angle_deg: Option<f64>,
    #[serde(default)]
    length: Option<f64>,
    #[serde(default)]
    height: Option<f64>,
    #[serde(default)]
    crown: Option<f64>,
    #[serde(default)]
    flip: Option<bool>,
}
