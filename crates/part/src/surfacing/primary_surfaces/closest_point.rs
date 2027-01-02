// SPDX-License-Identifier: GPL-2.0-only
//! World-space to parametric `(u, v)` closest-point projection on a `NurbsSurfacePatch`
//! via coarse grid seeding and damped Gauss-Newton refinement (#4256).

use super::{NurbsSurfacePatch, vec_dot, vec_sub};

const COARSE_GRID_SAMPLES: usize = 17;
const MAX_SEED_CANDIDATES: usize = 3;
const MAX_NEWTON_ITERS: usize = 40;
const PARAM_CONVERGE_TOL: f64 = 1e-11;
const GRAD_CONVERGE_TOL: f64 = 1e-14;

struct RefineState {
    u: f64,
    v: f64,
    pt: [f64; 3],
    du: [f64; 3],
    dv: [f64; 3],
    r: [f64; 3],
    d2: f64,
    lambda: f64,
}

struct DomainBounds {
    u_min: f64,
    u_max: f64,
    v_min: f64,
    v_max: f64,
    u_span: f64,
    v_span: f64,
}

impl DomainBounds {
    fn from_patch(patch: &NurbsSurfacePatch) -> Self {
        let ((u_min, u_max), (v_min, v_max)) = (patch.u_domain(), patch.v_domain());
        let tol = crate::tolerances::SINGULARITY_TOL;
        Self {
            u_min,
            u_max,
            v_min,
            v_max,
            u_span: (u_max - u_min).max(tol),
            v_span: (v_max - v_min).max(tol),
        }
    }

    fn converged(&self, u0: f64, v0: f64, u1: f64, v1: f64) -> bool {
        (u1 - u0).abs() <= PARAM_CONVERGE_TOL * self.u_span
            && (v1 - v0).abs() <= PARAM_CONVERGE_TOL * self.v_span
    }
}

impl NurbsSurfacePatch {
    /// Project a 3D world-space `target` point onto this surface patch and return
    /// `([u, v], closest_point, distance)` clamped to the patch's parametric domain.
    ///
    /// Uses a 17x17 coarse grid seed (retaining top well-separated candidates for curved
    /// or folded patches) followed by Levenberg-Marquardt damped Gauss-Newton refinement.
    ///
    /// Example: `let ([u, v], pt, dist) = patch.closest_point_uv([1.0, 2.0, 0.5]);`
    pub fn closest_point_uv(&self, target: [f64; 3]) -> ([f64; 2], [f64; 3], f64) {
        let dom = DomainBounds::from_patch(self);
        let seeds = self.coarse_seed_candidates(target, &dom);
        let mut best = (seeds[0].0, seeds[0].1, self.eval(seeds[0].0, seeds[0].1));
        let mut best_d2 = dist_sq(best.2, target);
        for (su, sv, _) in seeds {
            let (u, v, pt, d2) = self.refine_closest_point(target, (su, sv), &dom);
            if d2 < best_d2 {
                (best, best_d2) = ((u, v, pt), d2);
            }
            if best_d2 <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
                break;
            }
        }
        ([best.0, best.1], best.2, best_d2.sqrt())
    }

    fn coarse_seed_candidates(&self, target: [f64; 3], dom: &DomainBounds) -> Vec<(f64, f64, f64)> {
        let denom = (COARSE_GRID_SAMPLES - 1) as f64;
        let (u_step, v_step) = (
            (dom.u_max - dom.u_min) / denom,
            (dom.v_max - dom.v_min) / denom,
        );
        let mut samples = self.sample_coarse_grid(target, dom, (u_step, v_step));
        samples.sort_by(|a, b| a.2.total_cmp(&b.2));
        select_separated_seeds(samples, dom, (u_step * 1.5, v_step * 1.5))
    }

    fn sample_coarse_grid(
        &self,
        target: [f64; 3],
        dom: &DomainBounds,
        (u_step, v_step): (f64, f64),
    ) -> Vec<(f64, f64, f64)> {
        let n = COARSE_GRID_SAMPLES;
        let mut samples = Vec::with_capacity(n * n);
        for iu in 0..n {
            let u = grid_coord(iu, n, dom.u_min, dom.u_max, u_step);
            for iv in 0..n {
                let v = grid_coord(iv, n, dom.v_min, dom.v_max, v_step);
                samples.push((u, v, dist_sq(self.eval(u, v), target)));
            }
        }
        samples
    }

    fn refine_closest_point(
        &self,
        target: [f64; 3],
        (su, sv): (f64, f64),
        dom: &DomainBounds,
    ) -> (f64, f64, [f64; 3], f64) {
        let mut st = self.init_refine_state(
            target,
            su.clamp(dom.u_min, dom.u_max),
            sv.clamp(dom.v_min, dom.v_max),
        );
        for _ in 0..MAX_NEWTON_ITERS {
            if !self.lm_outer_step(target, dom, &mut st) {
                break;
            }
        }
        (st.u, st.v, st.pt, st.d2)
    }

    fn init_refine_state(&self, target: [f64; 3], u: f64, v: f64) -> RefineState {
        let (pt, du, dv) = self.eval_with_partials(u, v);
        let r = vec_sub(pt, target);
        let d2 = vec_dot(r, r);
        RefineState {
            u,
            v,
            pt,
            du,
            dv,
            r,
            d2,
            lambda: crate::tolerances::DIRECTION_TOL,
        }
    }

    fn lm_outer_step(&self, target: [f64; 3], dom: &DomainBounds, st: &mut RefineState) -> bool {
        if st.d2 <= crate::tolerances::SQUARED_PARAMETRIC_TOL {
            return false;
        }
        let (g_u, g_v) = (vec_dot(st.r, st.du), vec_dot(st.r, st.dv));
        if g_u.abs() <= GRAD_CONVERGE_TOL && g_v.abs() <= GRAD_CONVERGE_TOL {
            return false;
        }
        let hess = (
            vec_dot(st.du, st.du),
            vec_dot(st.du, st.dv),
            vec_dot(st.dv, st.dv),
        );
        self.lm_damping_search(target, dom, st, ((g_u, g_v), hess))
    }

    fn lm_damping_search(
        &self,
        target: [f64; 3],
        dom: &DomainBounds,
        st: &mut RefineState,
        gh: ((f64, f64), (f64, f64, f64)),
    ) -> bool {
        for _ in 0..12 {
            if let Some(keep) = self.lm_damping_step(target, dom, st, gh) {
                return keep;
            }
        }
        false
    }

    fn lm_damping_step(
        &self,
        target: [f64; 3],
        dom: &DomainBounds,
        st: &mut RefineState,
        (grad, hess): ((f64, f64), (f64, f64, f64)),
    ) -> Option<bool> {
        let (su, sv) = lm_step(grad, hess, st.lambda);
        if !su.is_finite() || !sv.is_finite() {
            st.lambda = (st.lambda * 10.0).min(1e12);
            return None;
        }
        let next = dom.clamp_uv(st.u + su, st.v + sv);
        if dom.converged(st.u, st.v, next.0, next.1) {
            return Some(false);
        }
        self.try_accept_lm(target, dom, st, next)
    }

    fn try_accept_lm(
        &self,
        target: [f64; 3],
        dom: &DomainBounds,
        st: &mut RefineState,
        (nu, nv): (f64, f64),
    ) -> Option<bool> {
        let (pt, du, dv) = self.eval_with_partials(nu, nv);
        let r = vec_sub(pt, target);
        let d2 = vec_dot(r, r);
        if d2 >= st.d2 {
            st.lambda = (st.lambda * 10.0).min(1e12);
            return None;
        }
        let done = dom.converged(st.u, st.v, nu, nv);
        let lam = (st.lambda * 0.3).max(crate::tolerances::SINGULARITY_TOL);
        *st = RefineState::new((nu, nv), (pt, du, dv), (r, d2), lam);
        Some(!done)
    }
}

impl RefineState {
    fn new(
        (u, v): (f64, f64),
        (pt, du, dv): ([f64; 3], [f64; 3], [f64; 3]),
        (r, d2): ([f64; 3], f64),
        lambda: f64,
    ) -> Self {
        Self {
            u,
            v,
            pt,
            du,
            dv,
            r,
            d2,
            lambda,
        }
    }
}

impl DomainBounds {
    fn clamp_uv(&self, u: f64, v: f64) -> (f64, f64) {
        (
            u.clamp(self.u_min, self.u_max),
            v.clamp(self.v_min, self.v_max),
        )
    }

    fn center_seed(&self) -> (f64, f64, f64) {
        (
            0.5 * (self.u_min + self.u_max),
            0.5 * (self.v_min + self.v_max),
            f64::INFINITY,
        )
    }
}

fn grid_coord(i: usize, n: usize, lo: f64, hi: f64, step: f64) -> f64 {
    if i + 1 == n {
        hi
    } else {
        lo + (i as f64) * step
    }
}

fn select_separated_seeds(
    samples: Vec<(f64, f64, f64)>,
    dom: &DomainBounds,
    (min_u, min_v): (f64, f64),
) -> Vec<(f64, f64, f64)> {
    let mut sel: Vec<(f64, f64, f64)> = Vec::with_capacity(MAX_SEED_CANDIDATES);
    for c in samples {
        if is_far_from_all(&sel, c, min_u, min_v) {
            sel.push(c);
            if sel.len() >= MAX_SEED_CANDIDATES {
                break;
            }
        }
    }
    if sel.is_empty() {
        sel.push(dom.center_seed());
    }
    sel
}

fn is_far_from_all(sel: &[(f64, f64, f64)], c: (f64, f64, f64), min_u: f64, min_v: f64) -> bool {
    sel.iter()
        .all(|s| (c.0 - s.0).abs() >= min_u || (c.1 - s.1).abs() >= min_v)
}

fn lm_step((g_u, g_v): (f64, f64), (h_uu, h_uv, h_vv): (f64, f64, f64), lambda: f64) -> (f64, f64) {
    let scale = (h_uu + h_vv).max(1.0);
    let (a, d) = (h_uu + lambda * scale, h_vv + lambda * scale);
    let det = a * d - h_uv * h_uv;
    if det.abs() > crate::tolerances::SQUARED_PARAMETRIC_TOL {
        ((-g_u * d + g_v * h_uv) / det, (-g_v * a + g_u * h_uv) / det)
    } else {
        let den = scale * (1.0 + lambda);
        (-g_u / den, -g_v / den)
    }
}

#[inline]
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = vec_sub(a, b);
    vec_dot(d, d)
}

#[cfg(test)]
#[path = "closest_point_tests.rs"]
mod tests;
