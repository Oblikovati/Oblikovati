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
    let spec_in = args.spec.unwrap_or_default();
    let mut ref_iter = body_refs.iter().chain(&face_refs);
    let surface_a = match spec_in.surface_a.or(args.surface_a) {
        Some(s) => s,
        None => resolve_surface_ref(
            snapshot,
            ref_iter.next().ok_or_else(|| {
                Error(
                    "freeformBlend: provide spec, surfaceA/surfaceB, or 2 bodyRefs/faceRefs".into(),
                )
            })?,
        )
        .map_err(Error)?,
    };
    let surface_b = match spec_in.surface_b.or(args.surface_b) {
        Some(s) => s,
        None => resolve_surface_ref(
            snapshot,
            ref_iter.next().ok_or_else(|| {
                Error("freeformBlend: missing surfaceB or second bodyRef/faceRef".into())
            })?,
        )
        .map_err(Error)?,
    };
    let default_cont = spec_in
        .continuity
        .or(args.continuity)
        .unwrap_or(ContinuityOrder::G2Curvature);
    let spec = FreeformBlendSpec {
        surface_a,
        edge_a: spec_in
            .edge_a
            .or(args.edge_a)
            .unwrap_or(SurfaceEdgeSide::UMax),
        surface_b,
        edge_b: spec_in
            .edge_b
            .or(args.edge_b)
            .unwrap_or(SurfaceEdgeSide::UMin),
        continuity_a: spec_in
            .continuity_a
            .or(args.continuity_a)
            .unwrap_or(default_cont),
        continuity_b: spec_in
            .continuity_b
            .or(args.continuity_b)
            .unwrap_or(default_cont),
        scale_a: spec_in.scale_a.or(args.scale_a).unwrap_or(1.0),
        scale_b: spec_in.scale_b.or(args.scale_b).unwrap_or(1.0),
        crown: spec_in.crown.or(args.crown).unwrap_or(0.0),
        flip_edge_b: spec_in.flip_edge_b.or(args.flip_edge_b).unwrap_or(false),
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
    let spec_in = args.spec.unwrap_or_default();
    let base_surface = resolve_first_surface(
        snapshot,
        spec_in.base_surface.or(args.base_surface),
        &body_refs,
        &face_refs,
        KIND_FLANGE,
    )?;
    let direction = spec_in
        .direction
        .or(args.direction)
        .map(WireFlangeDirection::into_flange_direction)
        .or_else(|| {
            spec_in
                .pull_direction
                .or(args.pull_direction)
                .map(FlangeDirection::PullDirection)
        })
        .unwrap_or(FlangeDirection::SurfaceNormal);
    let draft_angle_deg = spec_in
        .draft_angle_deg
        .or(spec_in.angle_deg)
        .or(spec_in.draft_angle)
        .or(args.draft_angle_deg)
        .or(args.angle_deg)
        .or(args.draft_angle)
        .unwrap_or(0.0);
    let length = spec_in
        .length
        .or(spec_in.height)
        .or(args.length)
        .or(args.height)
        .unwrap_or(1.0);
    let spec = FlangeSpec {
        base_surface,
        edge: spec_in.edge.or(args.edge).unwrap_or(SurfaceEdgeSide::UMax),
        direction,
        draft_angle_deg,
        length,
        crown: spec_in.crown.or(args.crown).unwrap_or(0.0),
        flip: spec_in.flip.or(args.flip).unwrap_or(false),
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
