// SPDX-License-Identifier: GPL-2.0-only
//! JSON argument parsing into `SurfacingOperation` variants for automation & Lua scripting.

use super::wire::*;
use super::*;
use oblikovati_api::Error;
use oblikovati_model::feature::surfacing_feature::SurfacingOperation;

fn decode<T: serde::de::DeserializeOwned>(kind: &str, raw: serde_json::Value) -> Result<T, Error> {
    serde_json::from_value(raw).map_err(|cause| Error(format!("{kind} arguments: {cause}")))
}

pub(super) fn parse_operation(
    kind: &str,
    raw: serde_json::Value,
) -> Result<(SurfacingOperation, Option<String>), Error> {
    match kind {
        KIND_SKIN => {
            let args: WireSkinArgs = decode(KIND_SKIN, raw)?;
            Ok((
                SurfacingOperation::Skin {
                    sections: args.sections,
                },
                args.name,
            ))
        }
        KIND_RAIL => {
            let args: WireRailArgs = decode(KIND_RAIL, raw)?;
            Ok((
                SurfacingOperation::Rail {
                    profile: args.profile,
                    rail_1: args.rail_1,
                    rail_2: args.rail_2,
                },
                args.name,
            ))
        }
        KIND_SQUARE => {
            let args: WireSquareArgs = decode(KIND_SQUARE, raw)?;
            Ok((
                SurfacingOperation::Square {
                    c0: args.c0,
                    c1: args.c1,
                    d0: args.d0,
                    d1: args.d1,
                },
                args.name,
            ))
        }
        KIND_SURFACE_REVOLVE => {
            let args: WireSurfaceRevolveArgs = decode(KIND_SURFACE_REVOLVE, raw)?;
            Ok((
                SurfacingOperation::Revolve {
                    profile: args.profile,
                    axis_origin: args.axis_origin,
                    axis_dir: args.axis_dir,
                    angle_rad: args.angle_rad,
                },
                args.name,
            ))
        }
        KIND_SURFACE_PRIMITIVE => {
            let args: WireSurfacePrimitiveArgs = decode(KIND_SURFACE_PRIMITIVE, raw)?;
            let op = parse_primitive(&args)?;
            Ok((op, args.name))
        }
        KIND_SET_PLANAR => {
            let args: WireSetPlanarArgs = decode(KIND_SET_PLANAR, raw)?;
            Ok((
                SurfacingOperation::SetPlanar {
                    boundary: args.boundary,
                    planarity_tol: args.planarity_tol,
                },
                args.name,
            ))
        }
        KIND_SURFACE_OFFSET => {
            let args: WireSurfaceOffsetArgs = decode(KIND_SURFACE_OFFSET, raw)?;
            Ok((
                SurfacingOperation::SurfaceOffset {
                    base_surface: args.base_surface,
                    distance: args.distance,
                },
                args.name,
            ))
        }
        KIND_FREEFORM_BLEND => {
            let args: WireFreeformBlendArgs = decode(KIND_FREEFORM_BLEND, raw)?;
            Ok((
                SurfacingOperation::FreeformBlend {
                    spec: Box::new(args.spec),
                },
                args.name,
            ))
        }
        KIND_FLANGE => {
            let args: WireFlangeArgs = decode(KIND_FLANGE, raw)?;
            Ok((
                SurfacingOperation::Flange {
                    spec: Box::new(args.spec),
                },
                args.name,
            ))
        }
        KIND_SURFACE_FILLET => {
            let args: WireSurfaceFilletArgs = decode(KIND_SURFACE_FILLET, raw)?;
            Ok((
                SurfacingOperation::SurfaceFillet {
                    spec: Box::new(args.spec),
                },
                args.name,
            ))
        }
        KIND_TRIM_SURFACE => {
            let args: WireTrimSurfaceArgs = decode(KIND_TRIM_SURFACE, raw)?;
            Ok((
                SurfacingOperation::TrimSurface {
                    base_surface: args.base_surface,
                    tool: args.tool,
                    keep: args.keep,
                },
                args.name,
            ))
        }
        KIND_UNTRIM_SURFACE => {
            let args: WireUntrimSurfaceArgs = decode(KIND_UNTRIM_SURFACE, raw)?;
            Ok((
                SurfacingOperation::UntrimSurface {
                    body: Box::new(args.body),
                    face_index: args.face_index,
                },
                args.name,
            ))
        }
        KIND_EXTEND_SURFACE => {
            let args: WireExtendSurfaceArgs = decode(KIND_EXTEND_SURFACE, raw)?;
            Ok((
                SurfacingOperation::ExtendSurface {
                    base_surface: args.base_surface,
                    edge: args.edge,
                    distance: args.distance,
                    percent: args.percent,
                    mode: args.mode,
                },
                args.name,
            ))
        }
        KIND_ALIGN_SURFACE => {
            let args: WireAlignSurfaceArgs = decode(KIND_ALIGN_SURFACE, raw)?;
            Ok((
                SurfacingOperation::AlignSurface {
                    master_surface: args.master_surface,
                    master_edge: args.master_edge,
                    slave_surface: args.slave_surface,
                    slave_edge: args.slave_edge,
                    continuity: args.continuity,
                },
                args.name,
            ))
        }
        KIND_REBUILD_SURFACE => {
            let args: WireRebuildSurfaceArgs = decode(KIND_REBUILD_SURFACE, raw)?;
            Ok((
                SurfacingOperation::RebuildSurface {
                    base_surface: args.base_surface,
                    u_degree: args.u_degree,
                    v_degree: args.v_degree,
                    u_spans: args.u_spans,
                    v_spans: args.v_spans,
                },
                args.name,
            ))
        }
        KIND_FAIR_SURFACE => {
            let args: WireFairSurfaceArgs = decode(KIND_FAIR_SURFACE, raw)?;
            Ok((
                SurfacingOperation::FairSurface {
                    base_surface: args.base_surface,
                    smoothing_factor: args.smoothing_factor,
                    iterations: args.iterations,
                    lock_boundary: args.lock_boundary,
                },
                args.name,
            ))
        }
        KIND_SUBD_SURFACE => {
            let args: WireSubdSurfaceArgs = decode(KIND_SUBD_SURFACE, raw)?;
            Ok((
                SurfacingOperation::SubdSurface {
                    vertices: args.vertices,
                    faces: args.faces,
                    subdiv_levels: args.subdiv_levels,
                    edge_creases: args.edge_creases,
                    vertex_creases: args.vertex_creases,
                },
                args.name,
            ))
        }
        other => Err(Error(format!(
            "unsupported surfacing feature kind {other:?}"
        ))),
    }
}

fn parse_primitive(args: &WireSurfacePrimitiveArgs) -> Result<SurfacingOperation, Error> {
    match args.primitive.trim() {
        "plane" => Ok(SurfacingOperation::PrimitivePlane {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            u_axis: args.u_axis.unwrap_or([1.0, 0.0, 0.0]),
            v_axis: args.v_axis.unwrap_or([0.0, 1.0, 0.0]),
            width: args
                .width
                .ok_or_else(|| Error("surfacePrimitive plane: missing width".into()))?,
            height: args
                .height
                .ok_or_else(|| Error("surfacePrimitive plane: missing height".into()))?,
        }),
        "cylinder" => Ok(SurfacingOperation::PrimitiveCylinder {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            radius: args
                .radius
                .ok_or_else(|| Error("surfacePrimitive cylinder: missing radius".into()))?,
            height: args
                .height
                .ok_or_else(|| Error("surfacePrimitive cylinder: missing height".into()))?,
        }),
        "sphere" => Ok(SurfacingOperation::PrimitiveSphere {
            center: args.center.or(args.origin).unwrap_or([0.0, 0.0, 0.0]),
            radius: args
                .radius
                .ok_or_else(|| Error("surfacePrimitive sphere: missing radius".into()))?,
        }),
        "cone" => Ok(SurfacingOperation::PrimitiveCone {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            bottom_radius: args
                .bottom_radius
                .ok_or_else(|| Error("surfacePrimitive cone: missing bottomRadius".into()))?,
            top_radius: args.top_radius.unwrap_or(0.0),
            height: args
                .height
                .ok_or_else(|| Error("surfacePrimitive cone: missing height".into()))?,
        }),
        "torus" => Ok(SurfacingOperation::PrimitiveTorus {
            center: args.center.or(args.origin).unwrap_or([0.0, 0.0, 0.0]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            major_radius: args
                .major_radius
                .ok_or_else(|| Error("surfacePrimitive torus: missing majorRadius".into()))?,
            minor_radius: args
                .minor_radius
                .ok_or_else(|| Error("surfacePrimitive torus: missing minorRadius".into()))?,
        }),
        other => Err(Error(format!(
            "surfacePrimitive {other:?}: expected \"plane\", \"cylinder\", \"sphere\", \"cone\", or \"torus\""
        ))),
    }
}
