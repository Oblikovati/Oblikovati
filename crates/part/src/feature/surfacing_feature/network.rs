// SPDX-License-Identifier: GPL-2.0-only
//! Replay of the surfaces that go through curves, and evaluation of the network surface (#4308).
use super::{
    SurfacingEvalOptions, SurfacingOperation, eval_ops::unexpected_variant_err, resolve::ResolveCtx,
};
use crate::surfacing::{
    advanced_ops::closed_loops,
    curve_tools::keypoint_join_curves,
    curves::NurbsCurve3D,
    network::network_sections,
    primary_surfaces::{
        NurbsSurfacePatch, PrimarySurfaceError, SkinCrownMode, SkinOptions, skin_surface,
        skin_surface_with_options,
    },
};
use crate::{tolerances::SPATIAL_CLOSURE_TOL_CM, vec3};

fn eval_four_sided_network(
    c0: &NurbsCurve3D,
    c1: &NurbsCurve3D,
    d0: &NurbsCurve3D,
    d1: &NurbsCurve3D,
    crown: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let square = SurfacingOperation::Square {
        c0: c0.clone(),
        c1: c1.clone(),
        d0: d0.clone(),
        d1: d1.clone(),
        crown,
        boundary_continuity: None,
        fill: Default::default(),
    };
    square.build_patch_with_options(&SurfacingEvalOptions::default())
}

fn eval_skinned_network(
    u_curves: &[NurbsCurve3D],
    v_curves: &[NurbsCurve3D],
    crown: f64,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let sections =
        network_sections(u_curves, v_curves).map_err(PrimarySurfaceError::InvalidInput)?;
    if crown == 0.0 {
        return skin_surface(&sections);
    }
    let options = SkinOptions {
        crown: SkinCrownMode::Absolute(crown),
        ..Default::default()
    };
    skin_surface_with_options(&sections, &options)
}

pub(super) fn eval_network(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::Network {
        u_curves,
        v_curves,
        crown,
    } = op
    else {
        return unexpected_variant_err("network");
    };
    if let ([c0, c1], [d0, d1]) = (u_curves.as_slice(), v_curves.as_slice()) {
        return eval_four_sided_network(c0, c1, d0, d1, *crown);
    }
    eval_skinned_network(u_curves, v_curves, *crown)
}

/// The references are the U curves, and then the V curves.
pub(super) fn refresh_network(
    u_curves: &mut Vec<NurbsCurve3D>,
    v_curves: &mut Vec<NurbsCurve3D>,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let mut u_new = ctx.resolve_curves()?;
    let expected = u_curves.len() + v_curves.len();
    if u_new.len() != expected {
        return Err(format!(
            "network surface has {} curves: expected {expected}",
            u_new.len()
        ));
    }
    *v_curves = u_new.split_off(u_curves.len());
    *u_curves = u_new;
    Ok(())
}

/// One curve through all curves of a profile, in their order.
///
/// # Example
/// ```ignore
/// let outline = join_profile(&[bottom, right, top, left])?;
/// ```
pub(crate) fn join_profile(curves: &[NurbsCurve3D]) -> Result<NurbsCurve3D, String> {
    let mut rest = curves.iter();
    let first = rest
        .next()
        .ok_or("profile with 0 curves: expected at least one curve")?;
    rest.try_fold(first.clone(), |joined, next| {
        keypoint_join_curves(&joined, next, SPATIAL_CLOSURE_TOL_CM)
    })
}

/// The rail of a ruled surface starts at the profile, so it moves together with the profile.
pub(super) fn refresh_ruled_profile(
    profile: &mut NurbsCurve3D,
    rail: &mut NurbsCurve3D,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let curves = ctx.resolve_curves()?;
    if curves.is_empty() {
        return Ok(());
    }
    let start = profile.control_points[0];
    *profile = join_profile(&curves)?;
    let step = vec3::sub(profile.control_points[0], start);
    for point in &mut rail.control_points {
        *point = vec3::add(*point, step);
    }
    Ok(())
}

pub(super) fn refresh_skin_sections(
    sections: &mut Vec<NurbsCurve3D>,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let resolved = ctx.resolve_curves()?;
    if !resolved.is_empty() {
        *sections = resolved;
    }
    Ok(())
}

/// The sides of the loops can move, thus they make their loops again.
pub(super) fn refresh_planar_loops(
    op: &mut SurfacingOperation,
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let curves = ctx.resolve_curves()?;
    let count = curves.len();
    let loops = closed_loops(&curves)
        .ok_or_else(|| format!("set planar with {count} curves: expected only closed loops"))?;
    op.set_planar_loops(loops);
    Ok(())
}

impl SurfacingOperation {
    fn set_planar_loops(&mut self, loops: Vec<NurbsCurve3D>) {
        let Self::SetPlanar {
            boundary,
            more_loops,
            ..
        } = self
        else {
            return;
        };
        let mut loops = loops.into_iter();
        if let Some(first) = loops.next() {
            *boundary = first;
            *more_loops = loops.collect();
        }
    }

    /// All closed curves of a planar surface, in the picked order.
    pub(crate) fn planar_loops(&self) -> Option<Vec<NurbsCurve3D>> {
        let Self::SetPlanar {
            boundary,
            more_loops,
            ..
        } = self
        else {
            return None;
        };
        Some([std::slice::from_ref(boundary), more_loops].concat())
    }
}

/// The references have the first generation curve, the rails, and then the other generation curves.
pub(super) fn refresh_rail_curves(
    (profile, more_profiles): (&mut NurbsCurve3D, &mut [NurbsCurve3D]),
    (rail_1, rail_2): (&mut NurbsCurve3D, &mut Option<NurbsCurve3D>),
    ctx: &ResolveCtx<'_>,
) -> Result<(), String> {
    let targets = [profile, rail_1].into_iter().chain(rail_2.as_mut());
    let resolved = ctx.resolve_curves()?;
    for (target, live) in targets.chain(more_profiles).zip(resolved.iter()) {
        *target = live.clone();
    }
    Ok(())
}
