// SPDX-License-Identifier: GPL-2.0-only
//! Argument parsers for `setPlanar`, `freeformBlend`, and `flange` supporting document
//! geometry references (`bodyRefs`/`faceRefs`/`curveRefs`) and Lua-friendly shorthands
//! (Gaps 26 & 27, #4251, #4252).

use super::KIND_FLANGE;
use super::parse_refs::{refs_bag, resolve_first_surface};
use super::wire::WireSetPlanarArgs;
use super::wire_refs::{
    WireFlangeArgs, WireFlangeDirection, WireFreeformBlendArgs, WirePlanarBoundary,
    into_curve_refs, into_surface_refs,
};
use oblikovati_api::Error;
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfacingInputRefs, SurfacingOperation, resolve_curve_ref, resolve_surface_ref,
    },
    history::DocumentSnapshot,
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FlangeDirection, FlangeSpec, FreeformBlendSpec, SurfaceEdgeSide},
    },
};

pub(super) fn parse_set_planar(
    snapshot: &DocumentSnapshot,
    args: WireSetPlanarArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let mut curve_refs = into_curve_refs(args.sketch_curve_refs, args.curve_refs);
    let boundary = match args.boundary {
        Some(WirePlanarBoundary::Curve(c)) => c,
        Some(WirePlanarBoundary::Points(mut pts)) => {
            if pts.len() < 3 {
                return Err(Error(
                    "setPlanar: boundary point loop requires at least 3 points".into(),
                ));
            }
            let first = pts[0];
            let last = *pts.last().expect("non-empty points");
            let gap = ((first[0] - last[0]).powi(2)
                + (first[1] - last[1]).powi(2)
                + (first[2] - last[2]).powi(2))
            .sqrt();
            if gap > 1e-6 {
                pts.push(first);
            }
            NurbsCurve3D::from_cvs(1, pts, None).map_err(Error)?
        }
        Some(WirePlanarBoundary::Ref(wire_ref)) => {
            let g_ref = wire_ref.into_geometry_ref();
            let curve = resolve_curve_ref(snapshot, &g_ref).map_err(Error)?;
            curve_refs.push(g_ref);
            curve
        }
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

pub(super) fn parse_freeform_blend(
    snapshot: &DocumentSnapshot,
    args: WireFreeformBlendArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    let body_refs = into_surface_refs(args.body_refs);
    let face_refs = into_surface_refs(args.face_refs);
    let spec = if let Some(spec) = args.spec {
        spec
    } else {
        let mut ref_iter = body_refs.iter().chain(&face_refs);
        let surface_a = match args.surface_a {
            Some(s) => s,
            None => resolve_surface_ref(
                snapshot,
                ref_iter.next().ok_or_else(|| {
                    Error(
                        "freeformBlend: provide spec, surfaceA/surfaceB, or 2 bodyRefs/faceRefs"
                            .into(),
                    )
                })?,
            )
            .map_err(Error)?,
        };
        let surface_b = match args.surface_b {
            Some(s) => s,
            None => resolve_surface_ref(
                snapshot,
                ref_iter.next().ok_or_else(|| {
                    Error("freeformBlend: missing surfaceB or second bodyRef/faceRef".into())
                })?,
            )
            .map_err(Error)?,
        };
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
    };
    let refs = refs_bag(Vec::new(), body_refs, face_refs);
    Ok((
        SurfacingOperation::FreeformBlend {
            spec: Box::new(spec),
        },
        refs,
        args.name,
    ))
}

pub(super) fn parse_flange(
    snapshot: &DocumentSnapshot,
    args: WireFlangeArgs,
) -> Result<(SurfacingOperation, SurfacingInputRefs, Option<String>), Error> {
    if let Some(radius) = args.radius
        && (!radius.is_finite() || radius < 0.0)
    {
        return Err(Error(format!(
            "flange: radius ({radius}) must be finite and >= 0"
        )));
    }
    let body_refs = into_surface_refs(args.body_refs);
    let face_refs = into_surface_refs(args.face_refs);
    let spec = if let Some(spec) = args.spec {
        spec
    } else {
        let base_surface = resolve_first_surface(
            snapshot,
            args.base_surface,
            &body_refs,
            &face_refs,
            KIND_FLANGE,
        )?;
        let direction = args
            .direction
            .map(WireFlangeDirection::into_flange_direction)
            .or_else(|| args.pull_direction.map(FlangeDirection::PullDirection))
            .unwrap_or(FlangeDirection::SurfaceNormal);
        let draft_angle_deg = args
            .draft_angle_deg
            .or(args.angle_deg)
            .or(args.draft_angle)
            .unwrap_or(0.0);
        let length = args.length.or(args.height).unwrap_or(1.0);
        FlangeSpec {
            base_surface,
            edge: args.edge.unwrap_or(SurfaceEdgeSide::UMax),
            direction,
            draft_angle_deg,
            length,
            crown: args.crown.unwrap_or(0.0),
            flip: args.flip.unwrap_or(false),
        }
    };
    let refs = refs_bag(Vec::new(), body_refs, face_refs);
    Ok((
        SurfacingOperation::Flange {
            spec: Box::new(spec),
        },
        refs,
        args.name,
    ))
}
