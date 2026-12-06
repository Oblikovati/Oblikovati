// SPDX-License-Identifier: GPL-2.0-only
//! World-space to parametric `(u, v)` closest-point projection on a `NurbsSurfacePatch`
//! via coarse grid seeding and damped Gauss-Newton refinement (#4256).

use super::{NurbsSurfacePatch, vec_dot, vec_sub};

const COARSE_GRID_SAMPLES: usize = 17;
const MAX_SEED_CANDIDATES: usize = 3;
const MAX_NEWTON_ITERS: usize = 40;
const PARAM_CONVERGE_TOL: f64 = 1e-11;
const GRAD_CONVERGE_TOL: f64 = 1e-14;

impl NurbsSurfacePatch {
    /// Project a 3D world-space `target` point onto this surface patch and return
    /// `([u, v], closest_point, distance)` clamped to the patch's parametric domain.
    ///
    /// Uses a 17x17 coarse grid seed (retaining top well-separated candidates for curved
    /// or folded patches) followed by Levenberg-Marquardt damped Gauss-Newton refinement.
    ///
    /// Example: `let ([u, v], pt, dist) = patch.closest_point_uv([1.0, 2.0, 0.5]);`
    pub fn closest_point_uv(&self, target: [f64; 3]) -> ([f64; 2], [f64; 3], f64) {
        let (u_min, u_max) = self.u_domain();
        let (v_min, v_max) = self.v_domain();
        let u_span = (u_max - u_min).max(1e-12);
        let v_span = (v_max - v_min).max(1e-12);

        let seeds = self.coarse_seed_candidates(target, u_min, u_max, v_min, v_max);
        let mut best_u = seeds[0].0;
        let mut best_v = seeds[0].1;
        let mut best_pt = self.eval(best_u, best_v);
        let mut best_dist_sq = dist_sq(best_pt, target);

        for (seed_u, seed_v, _) in seeds {
            let (u, v, pt, d2) = self.refine_closest_point(
                target, seed_u, seed_v, u_min, u_max, v_min, v_max, u_span, v_span,
            );
            if d2 < best_dist_sq {
                best_u = u;
                best_v = v;
                best_pt = pt;
                best_dist_sq = d2;
            }
            if best_dist_sq <= 1e-24 {
                break;
            }
        }

        ([best_u, best_v], best_pt, best_dist_sq.sqrt())
    }

    fn coarse_seed_candidates(
        &self,
        target: [f64; 3],
        u_min: f64,
        u_max: f64,
        v_min: f64,
        v_max: f64,
    ) -> Vec<(f64, f64, f64)> {
        let n = COARSE_GRID_SAMPLES;
        let denom = (n - 1) as f64;
        let u_step = (u_max - u_min) / denom;
        let v_step = (v_max - v_min) / denom;
        let mut samples = Vec::with_capacity(n * n);
        for iu in 0..n {
            let u = if iu + 1 == n {
                u_max
            } else {
                u_min + (iu as f64) * u_step
            };
            for iv in 0..n {
                let v = if iv + 1 == n {
                    v_max
                } else {
                    v_min + (iv as f64) * v_step
                };
                let pt = self.eval(u, v);
                samples.push((u, v, dist_sq(pt, target)));
            }
        }
        samples.sort_by(|a, b| a.2.total_cmp(&b.2));

        let min_sep_u = u_step * 1.5;
        let min_sep_v = v_step * 1.5;
        let mut selected: Vec<(f64, f64, f64)> = Vec::with_capacity(MAX_SEED_CANDIDATES);
        for cand in samples {
            let far_enough = selected
                .iter()
                .all(|s| (cand.0 - s.0).abs() >= min_sep_u || (cand.1 - s.1).abs() >= min_sep_v);
            if far_enough {
                selected.push(cand);
                if selected.len() >= MAX_SEED_CANDIDATES {
                    break;
                }
            }
        }
        if selected.is_empty() {
            selected.push((0.5 * (u_min + u_max), 0.5 * (v_min + v_max), f64::INFINITY));
        }
        selected
    }

    #[allow(clippy::too_many_arguments)]
    fn refine_closest_point(
        &self,
        target: [f64; 3],
        seed_u: f64,
        seed_v: f64,
        u_min: f64,
        u_max: f64,
        v_min: f64,
        v_max: f64,
        u_span: f64,
        v_span: f64,
    ) -> (f64, f64, [f64; 3], f64) {
        let mut u = seed_u.clamp(u_min, u_max);
        let mut v = seed_v.clamp(v_min, v_max);
        let (mut pt, mut du, mut dv) = self.eval_with_partials(u, v);
        let mut r = vec_sub(pt, target);
        let mut cur_d2 = vec_dot(r, r);
        let mut lambda = 1e-9;

        for _ in 0..MAX_NEWTON_ITERS {
            if cur_d2 <= 1e-24 {
                break;
            }
            let g_u = vec_dot(r, du);
            let g_v = vec_dot(r, dv);
            if g_u.abs() <= GRAD_CONVERGE_TOL && g_v.abs() <= GRAD_CONVERGE_TOL {
                break;
            }

            let h_uu = vec_dot(du, du);
            let h_uv = vec_dot(du, dv);
            let h_vv = vec_dot(dv, dv);
            let scale = (h_uu + h_vv).max(1.0);

            let mut accepted = false;
            for _ in 0..12 {
                let a = h_uu + lambda * scale;
                let d = h_vv + lambda * scale;
                let det = a * d - h_uv * h_uv;
                let (step_u, step_v) = if det.abs() > 1e-24 {
                    (
                        (-g_u * d + g_v * h_uv) / det,
                        (-g_v * a + g_u * h_uv) / det,
                    )
                } else {
                    (-g_u / (scale * (1.0 + lambda)), -g_v / (scale * (1.0 + lambda)))
                };
                if !step_u.is_finite() || !step_v.is_finite() {
                    lambda = (lambda * 10.0).min(1e12);
                    continue;
                }

                let next_u = (u + step_u).clamp(u_min, u_max);
                let next_v = (v + step_v).clamp(v_min, v_max);
                if (next_u - u).abs() <= PARAM_CONVERGE_TOL * u_span
                    && (next_v - v).abs() <= PARAM_CONVERGE_TOL * v_span
                {
                    return (u, v, pt, cur_d2);
                }

                let (next_pt, next_du, next_dv) = self.eval_with_partials(next_u, next_v);
                let next_r = vec_sub(next_pt, target);
                let next_d2 = vec_dot(next_r, next_r);
                if next_d2 < cur_d2 {
                    let converged = (next_u - u).abs() <= PARAM_CONVERGE_TOL * u_span
                        && (next_v - v).abs() <= PARAM_CONVERGE_TOL * v_span;
                    u = next_u;
                    v = next_v;
                    pt = next_pt;
                    du = next_du;
                    dv = next_dv;
                    r = next_r;
                    cur_d2 = next_d2;
                    lambda = (lambda * 0.3).max(1e-12);
                    accepted = true;
                    if converged {
                        return (u, v, pt, cur_d2);
                    }
                    break;
                }
                lambda = (lambda * 10.0).min(1e12);
            }

            if !accepted {
                break;
            }
        }

        (u, v, pt, cur_d2)
    }
}

#[inline]
fn dist_sq(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = vec_sub(a, b);
    vec_dot(d, d)
}

#[cfg(test)]
mod tests {
    use super::super::{skin_surface, vec_dist};
    use crate::surfacing::curves::NurbsCurve3D;

    fn curved_skinned_patch() -> super::NurbsSurfacePatch {
        let s0 = NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 0.0, 0.0],
                [2.0, 0.0, 1.2],
                [4.0, 0.0, 0.8],
                [6.0, 0.0, 0.2],
            ],
            None,
        )
        .expect("section 0");
        let s1 = NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 2.5, 0.4],
                [2.0, 2.5, 2.1],
                [4.0, 2.5, 1.6],
                [6.0, 2.5, 0.5],
            ],
            None,
        )
        .expect("section 1");
        let s2 = NurbsCurve3D::from_cvs(
            3,
            vec![
                [0.0, 5.0, 0.1],
                [2.0, 5.0, 1.4],
                [4.0, 5.0, 1.1],
                [6.0, 5.0, 0.0],
            ],
            None,
        )
        .expect("section 2");
        skin_surface(&[s0, s1, s2]).expect("curved skin")
    }

    #[test]
    fn closest_point_uv_recovers_points_on_curved_skinned_patch() {
        let patch = curved_skinned_patch();
        let test_uvs = [
            (0.0, 0.0),
            (1.0, 1.0),
            (0.0, 0.65),
            (0.42, 0.0),
            (0.23, 0.77),
            (0.5, 0.5),
            (0.83, 0.19),
            (0.95, 0.91),
        ];
        for (u_exp, v_exp) in test_uvs {
            let target = patch.eval(u_exp, v_exp);
            let ([u, v], projected, distance) = patch.closest_point_uv(target);
            assert!(
                (u - u_exp).abs() < 1e-6,
                "u mismatch for ({u_exp}, {v_exp}): got {u}"
            );
            assert!(
                (v - v_exp).abs() < 1e-6,
                "v mismatch for ({u_exp}, {v_exp}): got {v}"
            );
            assert!(
                distance < 1e-6,
                "distance mismatch for ({u_exp}, {v_exp}): got {distance}"
            );
            assert!(
                vec_dist(projected, target) < 1e-6,
                "projected point mismatch for ({u_exp}, {v_exp})"
            );
        }
    }

    #[test]
    fn closest_point_uv_projects_off_surface_point_along_normal() {
        let patch = curved_skinned_patch();
        let (u_exp, v_exp) = (0.37, 0.61);
        let (base_pt, normal) = patch
            .eval_point_and_normal(u_exp, v_exp)
            .expect("non-degenerate point");
        let offset = 0.25;
        let target = [
            base_pt[0] + normal[0] * offset,
            base_pt[1] + normal[1] * offset,
            base_pt[2] + normal[2] * offset,
        ];
        let ([u, v], projected, distance) = patch.closest_point_uv(target);
        assert!(
            (u - u_exp).abs() < 1e-6,
            "off-surface u mismatch: expected {u_exp}, got {u}"
        );
        assert!(
            (v - v_exp).abs() < 1e-6,
            "off-surface v mismatch: expected {v_exp}, got {v}"
        );
        assert!(
            (distance - offset).abs() < 1e-6,
            "off-surface distance mismatch: expected {offset}, got {distance}"
        );
        assert!(vec_dist(projected, base_pt) < 1e-6);
    }
}
