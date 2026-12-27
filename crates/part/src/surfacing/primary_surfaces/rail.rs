// SPDX-License-Identifier: GPL-2.0-only
//! Monorail (parallel-transport frame) and Birail (proportional / non-proportional chord scaling)
//! swept NURBS surface generation with multi-generation curve support (#4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError, make_curves_compatible,
    rail_frames::{
        BirailFrame, FrameStation, birail_frames, blend_local_profiles, merge_param_grids,
        parallel_transport_frames,
    },
    skin::skin_surface,
    vec_add, vec_dot, vec_norm, vec_scale, vec_sub,
};
use crate::surfacing::{ContinuityOrder, curves::NurbsCurve3D};
use serde::{Deserialize, Serialize};

/// Scaling mode for Birail sweeps between two rails (Alias Rail Transform Control, #4251).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum RailTransformControl {
    /// Uniform 3D scaling of the generation profile proportional to rail-to-rail chord length.
    #[default]
    Proportional,
    /// Scale only along the rail-to-rail chord axis without distorting orthogonal height.
    NonProportional,
}

/// Full option set for `rail_surface_multi` (Alias Rail parity, #4251).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RailOptions {
    pub transform_control: RailTransformControl,
    pub max_new_spans: usize,
    pub start_continuity: ContinuityOrder,
    pub end_continuity: ContinuityOrder,
}

impl Default for RailOptions {
    fn default() -> Self {
        Self {
            transform_control: RailTransformControl::Proportional,
            max_new_spans: 10,
            start_continuity: ContinuityOrder::G0Position,
            end_continuity: ContinuityOrder::G0Position,
        }
    }
}

/// Sweep a generation `profile` curve along 1 rail (`rail2 == None`, parallel-transport frame)
/// or 2 rails (`rail2 == Some(r2)`, proportional chord scaling between rails), returning a
/// smooth skinned NURBS surface patch.
///
/// Example:
/// ```ignore
/// let mono = rail_surface(&profile, &rail1, None)?;
/// let bi = rail_surface(&profile, &rail1, Some(&rail2))?;
/// ```ignore
pub fn rail_surface(
    profile: &NurbsCurve3D,
    rail1: &NurbsCurve3D,
    rail2: Option<&NurbsCurve3D>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    rail_surface_multi(
        std::slice::from_ref(profile),
        rail1,
        rail2,
        &RailOptions::default(),
    )
}

/// Sweep 1, 2, or more generation curves along 1 rail (`rail_2 == None`) or 2 rails
/// (`rail_2 == Some(r2)`) with `Proportional` or `NonProportional` transform control and
/// span-limit control (`RailOptions`).
///
/// Example:
/// ```ignore
/// let opts = RailOptions { transform_control: RailTransformControl::NonProportional, ..Default::default() };
/// let patch = rail_surface_multi(&[gen0, gen1], &rail1, Some(&rail2), &opts)?;
/// ```ignore
pub fn rail_surface_multi(
    generations: &[NurbsCurve3D],
    rail_1: &NurbsCurve3D,
    rail_2: Option<&NurbsCurve3D>,
    options: &RailOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_rail_inputs(generations, options)?;
    let compat = make_curves_compatible(generations)?;
    let r1 = rail_1.normalized_domain();
    validate_generations_on_rail(&compat, &r1)?;
    match rail_2 {
        None => monorail_sweep_multi(&compat, &r1, options),
        Some(r2) => birail_sweep_multi(&compat, &r1, &r2.normalized_domain(), options),
    }
}

fn validate_rail_inputs(
    generations: &[NurbsCurve3D],
    options: &RailOptions,
) -> Result<(), PrimarySurfaceError> {
    if generations.is_empty() {
        let msg = "rail_surface_multi requires at least 1 generation curve";
        return Err(PrimarySurfaceError::InvalidInput(msg.into()));
    }
    if options.max_new_spans == 0 {
        let msg = "rail max_new_spans must be >= 1";
        return Err(PrimarySurfaceError::InvalidInput(msg.into()));
    }
    Ok(())
}

/// Closest parameter `v in [0, 1]` and Euclidean distance from `pt` to `rail`.
fn closest_param_on_rail(rail: &NurbsCurve3D, pt: [f64; 3]) -> (f64, f64) {
    let samples = 64usize;
    let (mut best_v, mut best_d) = (0.0, f64::INFINITY);
    for i in 0..=samples {
        let v = (i as f64) / (samples as f64);
        let d = vec_norm(vec_sub(rail.eval(v), pt));
        if d < best_d {
            (best_d, best_v) = (d, v);
        }
    }
    refine_closest_on_rail(rail, pt, (best_v, best_d), 1.0 / (samples as f64))
}

fn refine_closest_on_rail(
    rail: &NurbsCurve3D,
    pt: [f64; 3],
    (mut best_v, mut best_d): (f64, f64),
    step: f64,
) -> (f64, f64) {
    let (mut lo, mut hi) = ((best_v - step).max(0.0), (best_v + step).min(1.0));
    for _ in 0..16 {
        let (mv, md) = ternary_rail_step(rail, pt, &mut lo, &mut hi);
        if md < best_d {
            (best_d, best_v) = (md, mv);
        }
    }
    (best_v, best_d)
}

fn ternary_rail_step(rail: &NurbsCurve3D, pt: [f64; 3], lo: &mut f64, hi: &mut f64) -> (f64, f64) {
    let (m1, m2) = (*lo + (*hi - *lo) / 3.0, *hi - (*hi - *lo) / 3.0);
    let d1 = vec_norm(vec_sub(rail.eval(m1), pt));
    let d2 = vec_norm(vec_sub(rail.eval(m2), pt));
    if d1 < d2 {
        *hi = m2;
        (m1, d1)
    } else {
        *lo = m1;
        (m2, d2)
    }
}

fn validate_generations_on_rail(
    gens: &[NurbsCurve3D],
    rail: &NurbsCurve3D,
) -> Result<(), PrimarySurfaceError> {
    let mut prev = None;
    for (i, g) in gens.iter().enumerate() {
        let v = generation_rail_contact(i, g, rail)?;
        if let Some(p) = prev.filter(|&p| v + 1e-4 < p) {
            let msg = format!(
                "generation curves are out of order along rail: G{} (v={v:.3}) precedes G{i} (v={p:.3})",
                i + 1
            );
            return Err(PrimarySurfaceError::InvalidInput(msg));
        }
        prev = Some(v);
    }
    Ok(())
}

fn generation_rail_contact(
    idx: usize,
    gen_curve: &NurbsCurve3D,
    rail: &NurbsCurve3D,
) -> Result<f64, PrimarySurfaceError> {
    const CONTACT_TOL: f64 = 1e-2;
    let (v0, d0) = closest_param_on_rail(rail, gen_curve.eval(0.0));
    let (v1, d1) = closest_param_on_rail(rail, gen_curve.eval(1.0));
    let (v_touch, min_d) = if d0 <= d1 { (v0, d0) } else { (v1, d1) };
    if min_d > CONTACT_TOL {
        let msg = format!(
            "generation curve G{} and rail must intersect (minimum gap {min_d:.4} > {CONTACT_TOL})",
            idx + 1
        );
        return Err(PrimarySurfaceError::InvalidInput(msg));
    }
    Ok(v_touch)
}

fn station_params_for_rails(
    max_rail_poles: usize,
    gen_count: usize,
    max_new_spans: usize,
) -> Vec<f64> {
    let base = (max_rail_poles * 2 + 1).max(9);
    let cap = max_new_spans.saturating_add(3).max(4);
    let count = base.min(cap).max(gen_count.max(2));
    (0..count)
        .map(|k| (k as f64) / ((count - 1) as f64))
        .collect()
}

fn generation_v_params(gen_count: usize) -> Vec<f64> {
    if gen_count <= 1 {
        vec![0.0]
    } else {
        (0..gen_count)
            .map(|m| (m as f64) / ((gen_count - 1) as f64))
            .collect()
    }
}

fn monorail_sweep_multi(
    gens: &[NurbsCurve3D],
    rail: &NurbsCurve3D,
    opt: &RailOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let st = station_params_for_rails(rail.control_points.len(), gens.len(), opt.max_new_spans);
    let gv = generation_v_params(gens.len());
    let (merged, si, gi) = merge_param_grids(&st, &gv);
    let fr = parallel_transport_frames(rail, &merged, &gens[0])?;
    let locs = project_monorail_profiles(gens, &gi, &fr);
    let bl = blend_local_profiles(&locs, &gv, &st)?;
    let secs = lift_monorail_sections(&gens[0], &si, &bl, &fr);
    skin_surface(&secs)
}

fn project_monorail_profiles(
    gens: &[NurbsCurve3D],
    gi: &[usize],
    fr: &[FrameStation],
) -> Vec<Vec<[f64; 3]>> {
    gens.iter()
        .zip(gi)
        .map(|(g, &i)| project_monorail_local(g, fr[i]))
        .collect()
}

fn lift_monorail_sections(
    tmpl: &NurbsCurve3D,
    si: &[usize],
    bl: &[Vec<[f64; 3]>],
    fr: &[FrameStation],
) -> Vec<NurbsCurve3D> {
    si.iter()
        .zip(bl)
        .map(|(&i, l)| lift_monorail_section(tmpl, l, fr[i]))
        .collect()
}

fn project_monorail_local(g: &NurbsCurve3D, (o, t, n, b): FrameStation) -> Vec<[f64; 3]> {
    g.control_points
        .iter()
        .map(|&p| {
            let d = vec_sub(p, o);
            [vec_dot(d, t), vec_dot(d, n), vec_dot(d, b)]
        })
        .collect()
}

fn lift_monorail_section(
    template: &NurbsCurve3D,
    local_prof: &[[f64; 3]],
    (origin, t, n, b): FrameStation,
) -> NurbsCurve3D {
    let cps = local_prof
        .iter()
        .map(|&[a, bt, gm]| {
            vec_add(
                origin,
                vec_add(vec_scale(t, a), vec_add(vec_scale(n, bt), vec_scale(b, gm))),
            )
        })
        .collect();
    curve_with_cps(template, cps)
}

fn birail_sweep_multi(
    gens: &[NurbsCurve3D],
    r1: &NurbsCurve3D,
    r2: &NurbsCurve3D,
    opt: &RailOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let max_p = r1.control_points.len().max(r2.control_points.len());
    let st = station_params_for_rails(max_p, gens.len(), opt.max_new_spans);
    let gv = generation_v_params(gens.len());
    let (merged, si, gi) = merge_param_grids(&st, &gv);
    let fr = birail_frames(r1, r2, &merged)?;
    let prop = matches!(opt.transform_control, RailTransformControl::Proportional);
    let locs = project_birail_profiles(gens, &gi, &fr, prop);
    let bl = blend_local_profiles(&locs, &gv, &st)?;
    let secs = lift_birail_sections(&gens[0], &si, &bl, &fr, prop);
    skin_surface(&secs)
}

fn project_birail_profiles(
    gens: &[NurbsCurve3D],
    gi: &[usize],
    fr: &[BirailFrame],
    prop: bool,
) -> Vec<Vec<[f64; 3]>> {
    gens.iter()
        .zip(gi)
        .map(|(g, &i)| project_birail_local(g, fr[i], prop))
        .collect()
}

fn lift_birail_sections(
    tmpl: &NurbsCurve3D,
    si: &[usize],
    bl: &[Vec<[f64; 3]>],
    fr: &[BirailFrame],
    prop: bool,
) -> Vec<NurbsCurve3D> {
    si.iter()
        .zip(bl)
        .map(|(&i, l)| lift_birail_section(tmpl, l, fr[i], prop))
        .collect()
}

fn project_birail_local(
    g: &NurbsCurve3D,
    (p1, x, y, z, len): BirailFrame,
    prop: bool,
) -> Vec<[f64; 3]> {
    let orth = if prop { len } else { 1.0 };
    g.control_points
        .iter()
        .map(|&p| {
            let d = vec_sub(p, p1);
            [
                vec_dot(d, x) / len,
                vec_dot(d, y) / orth,
                vec_dot(d, z) / orth,
            ]
        })
        .collect()
}

fn lift_birail_section(
    template: &NurbsCurve3D,
    local_prof: &[[f64; 3]],
    (p1, xk, yk, zk, len): BirailFrame,
    prop: bool,
) -> NurbsCurve3D {
    let orth = if prop { len } else { 1.0 };
    let cps = local_prof
        .iter()
        .map(|&[ux, uy, uz]| {
            let yz = vec_add(vec_scale(yk, uy * orth), vec_scale(zk, uz * orth));
            vec_add(p1, vec_add(vec_scale(xk, ux * len), yz))
        })
        .collect();
    curve_with_cps(template, cps)
}

fn curve_with_cps(template: &NurbsCurve3D, control_points: Vec<[f64; 3]>) -> NurbsCurve3D {
    NurbsCurve3D {
        degree: template.degree,
        control_points,
        weights: template.weights.clone(),
        knots: template.knots.clone(),
        periodic: template.periodic,
    }
}
