// SPDX-License-Identifier: GPL-2.0-only
//! The place, the tangent, and the curvature that Project Tangent gives to an end (#4405).
use super::project_tangent::{ContactTarget, TangentAlign, TangentProjection};
use crate::{
    feature::rigid_point::rotate_point,
    surfacing::{
        align_rebuild::closest_param_on_curve_norm,
        curves::NurbsCurve3D,
        primary_surfaces::NurbsSurfacePatch,
        surface_jet::{SurfaceJet, section_curvature},
    },
    tolerances::SINGULARITY_TOL,
    vec3,
};

const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// The condition for the start of a curve.
pub(super) struct Contact {
    pub(super) at: [f64; 3],
    /// The unit tangent, which goes into the curve.
    pub(super) along: [f64; 3],
    /// The curvature vector (1/cm), which is square to the tangent.
    pub(super) curvature: [f64; 3],
    pub(super) length_factor: f64,
}

impl Contact {
    /// The contact of the start of `curve` with its target.
    pub(super) fn find(
        curve: &NurbsCurve3D,
        target: &ContactTarget<'_>,
        options: &TangentProjection,
    ) -> Result<Self, String> {
        let (start, _) = curve.domain();
        let (at, own) = (curve.eval(start), curve.d1(start));
        match target {
            ContactTarget::Surface(patch) => on_surface(patch, (at, own), options),
            ContactTarget::Crossing(curves) => at_crossing(curves, (at, own), options),
        }
    }
}

type PointAndTangent = ([f64; 3], [f64; 3]);

fn on_surface(
    patch: &NurbsSurfacePatch,
    (end, own): PointAndTangent,
    options: &TangentProjection,
) -> Result<Contact, String> {
    let (nearest, _, gap) = patch.closest_point_uv(end);
    refuse_gap(gap, options)?;
    let uv = moved_contact(patch, options.target_uv.unwrap_or(nearest), options)?;
    let jet = SurfaceJet::of_patch(patch, uv);
    let normal = jet.normal();
    let normal = normal.ok_or_else(|| format!("surface at {uv:?}: it has no tangent plane"))?;
    let along = turned(aligned(&jet, normal, own, options.align), own, options)?;
    let bend = section_curvature(&jet, normal, along).unwrap_or_default();
    Ok(Contact {
        at: patch.eval(uv[0], uv[1]),
        along,
        curvature: vec3::scale(normal, bend),
        length_factor: length_factor(options),
    })
}

/// The direction in the tangent plane that the alignment selects.
fn aligned(jet: &SurfaceJet, normal: [f64; 3], own: [f64; 3], align: TangentAlign) -> [f64; 3] {
    let along = match align {
        TangentAlign::Normal => own,
        TangentAlign::U => facing(jet.first[0], own),
        TangentAlign::V => facing(jet.first[1], own),
    };
    vec3::sub(along, vec3::scale(normal, vec3::dot(along, normal)))
}

/// The tangents of two curves that cross give the direction between them.
fn at_crossing(
    curves: &[&NurbsCurve3D; 2],
    (end, own): PointAndTangent,
    options: &TangentProjection,
) -> Result<Contact, String> {
    if options.match_curvature {
        return Err(
            "matchCurvature true: expected a surface, because two curves give no curvature".into(),
        );
    }
    let (at, first) = place_on(curves[0], end, options.parameter, options)?;
    let (_, second) = place_on(curves[1], end, 0.0, options)?;
    let [first, second] = [first, second].map(|tangent| facing(tangent, own));
    Ok(Contact {
        at,
        along: turned(vec3::add(first, second), own, options)?,
        curvature: [0.0; 3],
        length_factor: length_factor(options),
    })
}

/// The place on `curve` that is `step` of its range after the one nearest to `end`, and its tangent.
fn place_on(
    curve: &NurbsCurve3D,
    end: [f64; 3],
    step: f64,
    options: &TangentProjection,
) -> Result<PointAndTangent, String> {
    let (from, to) = curve.domain();
    let place = |fraction: f64| from + fraction * (to - from);
    let nearest = closest_param_on_curve_norm(curve, end);
    refuse_gap(vec3::dist(curve.eval(place(nearest)), end), options)?;
    let moved = place(inside(nearest + step)?);
    let tangent = curve.unit_tangent(moved);
    let tangent = tangent.ok_or("target curve: expected a tangent at the contact")?;
    Ok((curve.eval(moved), tangent))
}

fn refuse_gap(gap: f64, options: &TangentProjection) -> Result<(), String> {
    match gap <= options.contact_tolerance {
        true => Ok(()),
        false => Err(format!(
            "curve end does not touch target: the gap is {gap} cm, expected {} cm or less",
            options.contact_tolerance
        )),
    }
}

/// The contact after the step along the surface, in the direction of the alignment.
fn moved_contact(
    patch: &NurbsSurfacePatch,
    uv: [f64; 2],
    options: &TangentProjection,
) -> Result<[f64; 2], String> {
    let index = usize::from(options.align == TangentAlign::V);
    let (from, to) = [patch.u_domain(), patch.v_domain()][index];
    let mut moved = uv;
    moved[index] =
        from + inside((uv[index] - from) / (to - from) + options.parameter)? * (to - from);
    Ok(moved)
}

fn inside(fraction: f64) -> Result<f64, String> {
    match (-SINGULARITY_TOL..=1.0 + SINGULARITY_TOL).contains(&fraction) {
        true => Ok(fraction.clamp(0.0, 1.0)),
        false => Err(format!(
            "parameter: the contact goes to {fraction} of the target, expected 0 to 1"
        )),
    }
}

/// `direction`, or its opposite, whichever goes more along `own`.
fn facing(direction: [f64; 3], own: [f64; 3]) -> [f64; 3] {
    let side = if vec3::dot(direction, own) < 0.0 {
        -1.0
    } else {
        1.0
    };
    vec3::scale(direction, side)
}

fn turned(
    direction: [f64; 3],
    own: [f64; 3],
    options: &TangentProjection,
) -> Result<[f64; 3], String> {
    let least = vec3::norm(own).max(vec3::norm(direction)) * SINGULARITY_TOL.sqrt();
    let unit = vec3::normalize(direction, least).ok_or(
        "tangent: the curve goes square to its target, expected the alignment \"u\" or \"v\"",
    )?;
    let axes = AXES.into_iter().zip(options.rotation);
    let unit = axes.fold(unit, |unit, (axis, angle)| {
        rotate_point(unit, [0.0; 3], axis, angle)
    });
    Ok(vec3::scale(unit, if options.reverse { -1.0 } else { 1.0 }))
}

fn length_factor(options: &TangentProjection) -> f64 {
    match options.keep_tangent_length || options.tangent_scale == 0.0 {
        true => 1.0,
        false => options.tangent_scale,
    }
}
