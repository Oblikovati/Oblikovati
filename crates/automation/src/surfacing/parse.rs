// SPDX-License-Identifier: GPL-2.0-only
//! JSON argument parsing into `SurfacingOperation` variants (with optional document geometry
//! reference resolution for Section 1 / S14) for automation & Lua scripting.

use super::parse_curve3d::parse_curve3d;
use super::parse_refs::*;
use super::wire::*;
use super::wire_refs::{into_curve_refs, into_surface_refs};
use super::*;
use oblikovati_api::Error;
use oblikovati_model::{
    feature::surfacing_feature::{SurfacingInputRefs, SurfacingOperation, resolve_curve_ref},
    history::DocumentSnapshot,
};

fn decode<T: serde::de::DeserializeOwned>(kind: &str, raw: serde_json::Value) -> Result<T, Error> {
    serde_json::from_value(raw).map_err(|cause| Error(format!("{kind} arguments: {cause}")))
}

pub(super) fn parse_operation(
    snapshot: &DocumentSnapshot,
    kind: &str,
    raw: serde_json::Value,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    match kind {
        KIND_SKIN => parse_skin(snapshot, decode(KIND_SKIN, raw)?),
        KIND_RAIL => parse_rail(snapshot, decode(KIND_RAIL, raw)?),
        KIND_SQUARE => parse_square(snapshot, decode(KIND_SQUARE, raw)?),
        KIND_SURFACE_REVOLVE => {
            let args: WireSurfaceRevolveArgs = decode(KIND_SURFACE_REVOLVE, raw)?;
            let curve_refs = into_curve_refs(args.sketch_curve_refs, args.curve_refs);
            let profile = match args.profile {
                Some(p) => p,
                None => {
                    let r = curve_refs.first().ok_or_else(|| {
                        Error("surfaceRevolve: missing profile or curveRefs/sketchCurveRefs".into())
                    })?;
                    resolve_curve_ref(snapshot, r).map_err(Error)?
                }
            };
            let refs = refs_bag(curve_refs, Vec::new(), Vec::new());
            Ok((
                SurfacingOperation::Revolve {
                    profile,
                    axis_origin: args.axis_origin,
                    axis_dir: args.axis_dir,
                    angle_rad: args.angle_rad,
                },
                refs,
                args.name,
            ))
        }
        KIND_SURFACE_PRIMITIVE => {
            let args: WireSurfacePrimitiveArgs = decode(KIND_SURFACE_PRIMITIVE, raw)?;
            Ok((
                parse_primitive(&args)?,
                SurfacingInputRefs::default(),
                args.name,
            ))
        }
        KIND_SET_PLANAR => {
            let args: WireSetPlanarArgs = decode(KIND_SET_PLANAR, raw)?;
            let curve_refs = into_curve_refs(args.sketch_curve_refs, args.curve_refs);
            let boundary = match args.boundary {
                Some(b) => b,
                None => {
                    let r = curve_refs.first().ok_or_else(|| {
                        Error("setPlanar: missing boundary or curveRefs/sketchCurveRefs".into())
                    })?;
                    resolve_curve_ref(snapshot, r).map_err(Error)?
                }
            };
            let refs = refs_bag(curve_refs, Vec::new(), Vec::new());
            Ok((
                SurfacingOperation::SetPlanar {
                    boundary,
                    planarity_tol: args.planarity_tol,
                },
                refs,
                args.name,
            ))
        }
        KIND_SURFACE_OFFSET => {
            let args: WireSurfaceOffsetArgs = decode(KIND_SURFACE_OFFSET, raw)?;
            let body_refs = into_surface_refs(args.body_refs);
            let face_refs = into_surface_refs(args.face_refs);
            let base_surface = resolve_first_surface(
                snapshot,
                args.base_surface,
                &body_refs,
                &face_refs,
                KIND_SURFACE_OFFSET,
            )?;
            let refs = refs_bag(Vec::new(), body_refs, face_refs);
            Ok((
                SurfacingOperation::SurfaceOffset {
                    base_surface,
                    distance: args.distance,
                },
                refs,
                args.name,
            ))
        }
        KIND_FREEFORM_BLEND => {
            let args: WireFreeformBlendArgs = decode(KIND_FREEFORM_BLEND, raw)?;
            Ok((
                SurfacingOperation::FreeformBlend {
                    spec: Box::new(args.spec),
                },
                SurfacingInputRefs::default(),
                args.name,
            ))
        }
        KIND_FLANGE => {
            let args: WireFlangeArgs = decode(KIND_FLANGE, raw)?;
            Ok((
                SurfacingOperation::Flange {
                    spec: Box::new(args.spec),
                },
                SurfacingInputRefs::default(),
                args.name,
            ))
        }
        KIND_SURFACE_FILLET => {
            let spec_explicit_flips = raw
                .get("spec")
                .and_then(|s| s.as_object())
                .map(|obj| {
                    (
                        obj.get("flipNormalA").and_then(|v| v.as_bool()),
                        obj.get("flipNormalB").and_then(|v| v.as_bool()),
                    )
                })
                .unwrap_or((None, None));
            parse_fillet(
                snapshot,
                decode(KIND_SURFACE_FILLET, raw)?,
                spec_explicit_flips,
            )
        }
        KIND_TRIM_SURFACE => parse_trim(snapshot, decode(KIND_TRIM_SURFACE, raw)?),
        KIND_UNTRIM_SURFACE => {
            let args: WireUntrimSurfaceArgs = decode(KIND_UNTRIM_SURFACE, raw)?;
            Ok((
                SurfacingOperation::UntrimSurface {
                    body: Box::new(args.body),
                    face_index: args.face_index,
                },
                SurfacingInputRefs::default(),
                args.name,
            ))
        }
        KIND_EXTEND_SURFACE => {
            let args: WireExtendSurfaceArgs = decode(KIND_EXTEND_SURFACE, raw)?;
            let body_refs = into_surface_refs(args.body_refs);
            let face_refs = into_surface_refs(args.face_refs);
            let base_surface = resolve_first_surface(
                snapshot,
                args.base_surface,
                &body_refs,
                &face_refs,
                KIND_EXTEND_SURFACE,
            )?;
            let refs = refs_bag(Vec::new(), body_refs, face_refs);
            Ok((
                SurfacingOperation::ExtendSurface {
                    base_surface,
                    edge: args.edge,
                    distance: args.distance,
                    percent: args.percent,
                    mode: args.mode,
                    merge: args.merge,
                },
                refs,
                args.name,
            ))
        }
        KIND_ALIGN_SURFACE => parse_align(snapshot, decode(KIND_ALIGN_SURFACE, raw)?),
        KIND_REBUILD_SURFACE => {
            let args: WireRebuildSurfaceArgs = decode(KIND_REBUILD_SURFACE, raw)?;
            let body_refs = into_surface_refs(args.body_refs);
            let face_refs = into_surface_refs(args.face_refs);
            let base_surface = resolve_first_surface(
                snapshot,
                args.base_surface,
                &body_refs,
                &face_refs,
                KIND_REBUILD_SURFACE,
            )?;
            let refs = refs_bag(Vec::new(), body_refs, face_refs);
            Ok((
                SurfacingOperation::RebuildSurface {
                    base_surface,
                    u_degree: args.u_degree,
                    v_degree: args.v_degree,
                    u_spans: args.u_spans,
                    v_spans: args.v_spans,
                    non_rational: false,
                    max_deviation: None,
                },
                refs,
                args.name,
            ))
        }
        KIND_FAIR_SURFACE => {
            let args: WireFairSurfaceArgs = decode(KIND_FAIR_SURFACE, raw)?;
            if !args.smoothing_factor.is_finite()
                || args.smoothing_factor <= 0.0
                || args.smoothing_factor > 1.0
            {
                return Err(Error(format!(
                    "fairSurface: smoothingFactor ({}) must be finite and in (0, 1]",
                    args.smoothing_factor
                )));
            }
            let body_refs = into_surface_refs(args.body_refs);
            let face_refs = into_surface_refs(args.face_refs);
            let base_surface = resolve_first_surface(
                snapshot,
                args.base_surface,
                &body_refs,
                &face_refs,
                KIND_FAIR_SURFACE,
            )?;
            let refs = refs_bag(Vec::new(), body_refs, face_refs);
            Ok((
                SurfacingOperation::FairSurface {
                    base_surface,
                    smoothing_factor: args.smoothing_factor,
                    iterations: args.iterations,
                    lock_boundary: args.lock_boundary,
                    smooth_u: args.smooth_u,
                    smooth_v: args.smooth_v,
                    edge_influence: args.edge_influence,
                },
                refs,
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
                SurfacingInputRefs::default(),
                args.name,
            ))
        }
        KIND_CURVE_3D => parse_curve3d(snapshot, None, decode(KIND_CURVE_3D, raw)?),
        KIND_CV_CURVE => parse_curve3d(snapshot, Some("cv"), decode(KIND_CV_CURVE, raw)?),
        KIND_EDIT_POINT_CURVE => parse_curve3d(
            snapshot,
            Some("editPoint"),
            decode(KIND_EDIT_POINT_CURVE, raw)?,
        ),
        KIND_SECTION_CURVE => {
            parse_curve3d(snapshot, Some("section"), decode(KIND_SECTION_CURVE, raw)?)
        }
        other => Err(Error(format!(
            "unsupported surfacing feature kind {other:?}"
        ))),
    }
}
