// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F06 surface trimming, untrimming, and extending (#4253).

use crate::{
    document::PartDocument,
    feature::{
        non_parametric_base::BrepBodyModel,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::wire_helpers::wire_err,
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        symmetry::SurfaceBoundaryEdge,
        trim_extend::{ExtendMode, TrimKeepRegion},
    },
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

fn default_extend_edge() -> SurfaceBoundaryEdge {
    SurfaceBoundaryEdge::UMax
}

fn default_extend_mode() -> ExtendMode {
    ExtendMode::Linear
}

/// Parse `features.add` for F06 surfacing trim/untrim/extend kinds (`trimSurface`, `untrimSurface`, `extendSurface`).
pub(crate) fn wire_add_surfacing_trim(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op) = match kind {
        "trimSurface" => parse_trim_surface(p)?,
        "untrimSurface" => parse_untrim_surface(p)?,
        "extendSurface" => parse_extend_surface(p)?,
        other => {
            return Err(wire_err(
                "surfacing trim kind",
                format!("trimSurface|untrimSurface|extendSurface, got {other:?}"),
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

fn parse_trim_surface(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: TrimSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("trimSurface", e))?;
    Ok((
        args.name,
        SurfacingOperation::TrimSurface {
            base_surface: args.base_surface,
            base_body: None,
            tool: args.tool,
            keep: args.keep,
        },
    ))
}

fn parse_untrim_surface(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: UntrimSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("untrimSurface", e))?;
    Ok((
        args.name,
        SurfacingOperation::UntrimSurface {
            body: Box::new(args.body),
            face_index: args.face_index,
        },
    ))
}

fn parse_extend_surface(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: ExtendSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("extendSurface", e))?;
    if args.distance.is_none() && args.percent.is_none() {
        return Err(wire_err(
            "extendSurface",
            "positive distance or percent value",
        ));
    }
    if let Some(d) = args.distance
        && (!d.is_finite() || d <= 0.0)
    {
        return Err(wire_err("extendSurface.distance", "positive finite length"));
    }
    Ok((
        args.name,
        SurfacingOperation::ExtendSurface {
            base_surface: args.base_surface,
            edge: args.edge,
            distance: args.distance,
            percent: args.percent,
            mode: args.mode,
            merge: args.merge,
        },
    ))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TrimSurfaceWireArgs {
    #[serde(default)]
    name: Option<String>,
    base_surface: NurbsSurfacePatch,
    tool: SurfaceTrimTool,
    keep: TrimKeepRegion,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UntrimSurfaceWireArgs {
    #[serde(default)]
    name: Option<String>,
    body: BrepBodyModel,
    #[serde(default)]
    face_index: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ExtendSurfaceWireArgs {
    #[serde(default)]
    name: Option<String>,
    base_surface: NurbsSurfacePatch,
    #[serde(default = "default_extend_edge")]
    edge: SurfaceBoundaryEdge,
    #[serde(default)]
    distance: Option<f64>,
    #[serde(default)]
    percent: Option<f64>,
    #[serde(default = "default_extend_mode")]
    mode: ExtendMode,
    #[serde(default)]
    merge: bool,
}
