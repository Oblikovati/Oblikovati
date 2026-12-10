// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F04 primary surface generation: rail, square, surfaceRevolve,
//! all 6 surface primitives, setPlanar, and surfaceOffset (#4251).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    features::wire_helpers::wire_err,
    surfacing::{ContinuityOrder, NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

fn default_planarity_tol() -> f64 {
    1e-4
}

/// Parse `features.add` for F04 primary surfacing kinds (`rail`, `square`, `surfaceRevolve`,
/// `surfacePrimitive`, `setPlanar`, `surfaceOffset`).
pub(crate) fn wire_add_surfacing_primary(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let (requested, op) = match kind {
        "rail" => parse_rail(p)?,
        "square" => parse_square(p)?,
        "surfaceRevolve" => parse_revolve(p)?,
        "surfacePrimitive" => parse_primitive(p)?,
        "setPlanar" => parse_set_planar(p)?,
        "surfaceOffset" => parse_surface_offset(p)?,
        other => {
            return Err(wire_err(
                "primary surfacing kind",
                format!(
                    "rail|square|surfaceRevolve|surfacePrimitive|setPlanar|surfaceOffset, got {other:?}"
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

fn parse_rail(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: RailWireArgs = serde_json::from_value(p.clone()).map_err(|e| wire_err("rail", e))?;
    Ok((
        args.name,
        SurfacingOperation::Rail {
            profile: args.profile,
            rail_1: args.rail_1,
            rail_2: args.rail_2,
            crown: args.crown,
            continuity: args.continuity,
            parallel: args.parallel,
        },
    ))
}

fn parse_square(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: SquareWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("square", e))?;
    Ok((
        args.name,
        SurfacingOperation::Square {
            c0: args.c0,
            c1: args.c1,
            d0: args.d0,
            d1: args.d1,
            crown: args.crown,
            boundary_continuity: args.boundary_continuity,
        },
    ))
}

fn parse_revolve(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: SurfaceRevolveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("surfaceRevolve", e))?;
    Ok((
        args.name,
        SurfacingOperation::Revolve {
            profile: args.profile,
            axis_origin: args.axis_origin,
            axis_dir: args.axis_dir,
            angle_rad: args.angle_rad,
        },
    ))
}

fn parse_primitive(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: PrimitiveWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("surfacePrimitive", e))?;
    let shape = args
        .primitive
        .as_deref()
        .or(args.shape.as_deref())
        .unwrap_or("plane")
        .trim()
        .to_ascii_lowercase();
    let op = match shape.as_str() {
        "" | "plane" => SurfacingOperation::PrimitivePlane {
            origin: args.origin.or(args.center).unwrap_or([0.0; 3]),
            u_axis: args.u_axis.unwrap_or([1.0, 0.0, 0.0]),
            v_axis: args.v_axis.unwrap_or([0.0, 1.0, 0.0]),
            width: args.width.unwrap_or(10.0),
            height: args.height.or(args.depth).unwrap_or(10.0),
            degree: args.degree,
            spans: args.spans,
        },
        "cylinder" => SurfacingOperation::PrimitiveCylinder {
            origin: args.origin.or(args.center).unwrap_or([0.0; 3]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            radius: args.radius.unwrap_or(5.0),
            height: args.height.unwrap_or(10.0),
            degree: args.degree,
            spans: args.spans,
            sweep: args.sweep,
            caps: args.caps.map(|c| c.into_count(2)),
        },
        "sphere" => SurfacingOperation::PrimitiveSphere {
            center: args.center.or(args.origin).unwrap_or([0.0; 3]),
            radius: args.radius.unwrap_or(5.0),
            degree: args.degree,
            spans: args.spans,
            sweep: args.sweep,
        },
        "cone" => SurfacingOperation::PrimitiveCone {
            origin: args.origin.or(args.center).unwrap_or([0.0; 3]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            bottom_radius: args.bottom_radius.or(args.radius).unwrap_or(5.0),
            top_radius: args.top_radius.unwrap_or(1.0),
            height: args.height.unwrap_or(10.0),
            degree: args.degree,
            spans: args.spans,
            sweep: args.sweep,
            caps: args.caps.map(|c| c.into_count(1)),
        },
        "torus" => SurfacingOperation::PrimitiveTorus {
            center: args.center.or(args.origin).unwrap_or([0.0; 3]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            major_radius: args.major_radius.unwrap_or(6.0),
            minor_radius: args.minor_radius.unwrap_or(2.0),
            degree: args.degree,
            spans: args.spans,
            sweep: args.sweep,
        },
        "cube" | "box" => SurfacingOperation::PrimitiveCube {
            origin: args.origin.or(args.center).unwrap_or([0.0; 3]),
            size_x: args.size_x.or(args.width).unwrap_or(10.0),
            size_y: args.size_y.or(args.depth).unwrap_or(10.0),
            size_z: args.size_z.or(args.height).unwrap_or(10.0),
            degree: args.degree,
            spans: args.spans,
        },
        other => {
            return Err(wire_err(
                "surfacePrimitive",
                format!("plane|cylinder|sphere|cone|torus|cube, got {other:?}"),
            ));
        }
    };
    Ok((args.name, op))
}

fn parse_set_planar(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: SetPlanarWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("setPlanar", e))?;
    Ok((
        args.name,
        SurfacingOperation::SetPlanar {
            boundary: args.boundary,
            planarity_tol: args.planarity_tol,
        },
    ))
}

fn parse_surface_offset(p: &Value) -> Result<(Option<String>, SurfacingOperation), DomainError> {
    let args: SurfaceOffsetWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err("surfaceOffset", e))?;
    Ok((
        args.name,
        SurfacingOperation::SurfaceOffset {
            base_surface: args.base_surface,
            distance: args.distance,
        },
    ))
}

#[derive(Clone, Copy, Deserialize)]
#[serde(untagged)]
enum WireCaps {
    Bool(bool),
    Count(u8),
}

impl WireCaps {
    fn into_count(self, default_for_true: u8) -> u8 {
        match self {
            Self::Bool(true) => default_for_true,
            Self::Bool(false) => 0,
            Self::Count(n) => n,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RailWireArgs {
    #[serde(default)]
    name: Option<String>,
    profile: NurbsCurve3D,
    rail_1: NurbsCurve3D,
    #[serde(default)]
    rail_2: Option<NurbsCurve3D>,
    #[serde(default)]
    crown: f64,
    #[serde(default)]
    continuity: Option<ContinuityOrder>,
    #[serde(default)]
    parallel: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SquareWireArgs {
    #[serde(default)]
    name: Option<String>,
    c0: NurbsCurve3D,
    c1: NurbsCurve3D,
    d0: NurbsCurve3D,
    d1: NurbsCurve3D,
    #[serde(default)]
    crown: f64,
    #[serde(default)]
    boundary_continuity: Option<ContinuityOrder>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceRevolveWireArgs {
    #[serde(default)]
    name: Option<String>,
    profile: NurbsCurve3D,
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    angle_rad: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PrimitiveWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    primitive: Option<String>,
    #[serde(default)]
    shape: Option<String>,
    #[serde(default)]
    origin: Option<[f64; 3]>,
    #[serde(default)]
    center: Option<[f64; 3]>,
    #[serde(default)]
    u_axis: Option<[f64; 3]>,
    #[serde(default)]
    v_axis: Option<[f64; 3]>,
    #[serde(default)]
    axis: Option<[f64; 3]>,
    #[serde(default)]
    width: Option<f64>,
    #[serde(default)]
    depth: Option<f64>,
    #[serde(default)]
    height: Option<f64>,
    #[serde(default)]
    size_x: Option<f64>,
    #[serde(default)]
    size_y: Option<f64>,
    #[serde(default)]
    size_z: Option<f64>,
    #[serde(default)]
    radius: Option<f64>,
    #[serde(default)]
    bottom_radius: Option<f64>,
    #[serde(default)]
    top_radius: Option<f64>,
    #[serde(default)]
    major_radius: Option<f64>,
    #[serde(default)]
    minor_radius: Option<f64>,
    #[serde(default)]
    degree: Option<usize>,
    #[serde(default)]
    spans: Option<usize>,
    #[serde(default)]
    sweep: Option<f64>,
    #[serde(default)]
    caps: Option<WireCaps>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetPlanarWireArgs {
    #[serde(default)]
    name: Option<String>,
    boundary: NurbsCurve3D,
    #[serde(default = "default_planarity_tol")]
    planarity_tol: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceOffsetWireArgs {
    #[serde(default)]
    name: Option<String>,
    base_surface: NurbsSurfacePatch,
    distance: f64,
}
