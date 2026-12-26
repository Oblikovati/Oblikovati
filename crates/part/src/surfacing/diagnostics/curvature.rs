// SPDX-License-Identifier: GPL-2.0-only
//! Exact surface differential geometry (first and second fundamental forms, Gaussian, Mean,
//! and principal curvatures/directions) and 3D curve curvature combs with peak and inflection
//! detection (Milestone M49 P3, #4255).

use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::curves_math::{basis_funs_ders, find_span};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const INFLECTION_EPS: f64 = 1e-9;

/// Exact point and partial derivatives up to 2nd order on a `NurbsSurfacePatch`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceDerivatives {
    /// Evaluated surface point `S(u, v)`.
    pub point: [f64; 3],
    /// First partial derivative `dS/du`.
    pub du: [f64; 3],
    /// First partial derivative `dS/dv`.
    pub dv: [f64; 3],
    /// Second partial derivative `d^2S/du^2`.
    pub duu: [f64; 3],
    /// Mixed second partial derivative `d^2S/(du dv)`.
    pub duv: [f64; 3],
    /// Second partial derivative `d^2S/dv^2`.
    pub dvv: [f64; 3],
}

/// First fundamental form coefficients `(E, F, G)` of a parametric surface.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FirstFundamentalForm {
    /// `E = du . du`.
    pub e: f64,
    /// `F = du . dv`.
    pub f: f64,
    /// `G = dv . dv`.
    pub g: f64,
}

impl FirstFundamentalForm {
    /// Determinant `E * G - F^2 = ||du x dv||^2`.
    /// Example: `let det = form.determinant();`
    pub fn determinant(&self) -> f64 {
        self.e * self.g - self.f * self.f
    }
}

/// Second fundamental form coefficients `(L, M, N)` of a parametric surface.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SecondFundamentalForm {
    /// `L = duu . normal`.
    pub l: f64,
    /// `M = duv . normal`.
    pub m: f64,
    /// `N = dvv . normal`.
    pub n: f64,
}

impl SecondFundamentalForm {
    /// Determinant `L * N - M^2`.
    /// Example: `let det = form.determinant();`
    pub fn determinant(&self) -> f64 {
        self.l * self.n - self.m * self.m
    }
}

/// Complete differential-geometry curvature sample at `(u, v)` on a `NurbsSurfacePatch`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceCurvatureSample {
    /// U parameter at which the sample was evaluated.
    pub u: f64,
    /// V parameter at which the sample was evaluated.
    pub v: f64,
    /// Surface point `S(u, v)`.
    pub point: [f64; 3],
    /// Unit surface normal `(du x dv) / ||du x dv||`.
    pub normal: [f64; 3],
    /// First fundamental form `(E, F, G)`.
    pub first_form: FirstFundamentalForm,
    /// Second fundamental form `(L, M, N)`.
    pub second_form: SecondFundamentalForm,
    /// Gaussian curvature `K = kappa_max * kappa_min`.
    pub gaussian: f64,
    /// Mean curvature `H = 0.5 * (kappa_max + kappa_min)`.
    pub mean: f64,
    /// Maximum principal curvature `kappa_1 >= kappa_2`.
    pub kappa_max: f64,
    /// Minimum principal curvature `kappa_2 <= kappa_1`.
    pub kappa_min: f64,
    /// Unit 3D principal tangent direction corresponding to `kappa_max`.
    pub dir_max: [f64; 3],
    /// Unit 3D principal tangent direction corresponding to `kappa_min`.
    pub dir_min: [f64; 3],
    /// Radius of curvature `1 / |kappa_max|` (`None` if flat along this direction).
    pub radius_max: Option<f64>,
    /// Radius of curvature `1 / |kappa_min|` (`None` if flat along this direction).
    pub radius_min: Option<f64>,
}

/// Single needle sample along a 3D curve curvature comb.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveCombSample {
    /// Curve parameter `t`.
    pub t: f64,
    /// Point `C(t)` on the curve.
    pub point: [f64; 3],
    /// Unit tangent `T(t)` (zero vector if degenerate).
    pub tangent: [f64; 3],
    /// Curvature vector `kappa(t) * N(t)` orthogonal to the unit tangent.
    pub curvature_vector: [f64; 3],
    /// Scalar curvature magnitude `kappa(t) >= 0`.
    pub curvature: f64,
    /// Radius of curvature `1 / kappa(t)` (`None` when `kappa(t) <= 1e-12`).
    pub radius: Option<f64>,
    /// Comb needle endpoint `point + scale * curvature_vector`.
    pub needle_end: [f64; 3],
}

/// Evaluated 3D curve curvature comb with peak curvature and inflection-point detection.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CurveCurvatureComb {
    /// Ordered comb samples across the curve domain.
    pub samples: Vec<CurveCombSample>,
    /// Index of the sample with the maximum scalar curvature, if any.
    pub peak_index: Option<usize>,
    /// Maximum scalar curvature across all samples.
    pub max_curvature: f64,
    /// Minimum scalar curvature across all samples.
    pub min_curvature: f64,
    /// Estimated parameter values `t` where the curvature vector reverses sign (inflections).
    pub inflection_parameters: Vec<f64>,
}

/// Compute radius of curvature `R = 1 / |kappa|`, returning `None` when `|kappa| <= 1e-12`.
///
/// Example: `assert_eq!(radius_of_curvature(0.5), Some(2.0));`
pub fn radius_of_curvature(kappa: f64) -> Option<f64> {
    let abs_k = kappa.abs();
    (abs_k.is_finite() && abs_k > GEOM_EPS).then_some(1.0 / abs_k)
}

/// Evaluate exact analytical point and 1st/2nd partial derivatives (`S`, `du`, `dv`, `duu`,
/// `duv`, `dvv`) on a rational or non-rational `NurbsSurfacePatch` via Piegl & Tiller
/// Algorithm A4.4 (`RatSurfaceDerivs`).
///
/// Example: `let d = eval_surface_derivatives(&patch, 0.5, 0.5);`
pub fn eval_surface_derivatives(patch: &NurbsSurfacePatch, u: f64, v: f64) -> SurfaceDerivatives {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let uc = u.clamp(u_min, u_max);
    let vc = v.clamp(v_min, v_max);

    let uspan = find_span(nu - 1, patch.u_degree, uc, &patch.u_knots);
    let vspan = find_span(nv - 1, patch.v_degree, vc, &patch.v_knots);
    let bu = basis_funs_ders(uspan, uc, patch.u_degree, 2, &patch.u_knots);
    let bv = basis_funs_ders(vspan, vc, patch.v_degree, 2, &patch.v_knots);

    let mut a00 = [0.0; 3];
    let mut a10 = [0.0; 3];
    let mut a01 = [0.0; 3];
    let mut a20 = [0.0; 3];
    let mut a11 = [0.0; 3];
    let mut a02 = [0.0; 3];
    let (mut w00, mut w10, mut w01, mut w20, mut w11, mut w02) = (0.0, 0.0, 0.0, 0.0, 0.0, 0.0);

    for (a, &nu0) in bu[0].iter().enumerate().take(patch.u_degree + 1) {
        let iu = uspan - patch.u_degree + a;
        let (nu1, nu2) = (bu[1][a], bu[2][a]);
        for (b, &mv0) in bv[0].iter().enumerate().take(patch.v_degree + 1) {
            let iv = vspan - patch.v_degree + b;
            let (mv1, mv2) = (bv[1][b], bv[2][b]);
            let w = patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
            let p = patch.cv_grid[iu][iv];

            let c00 = nu0 * mv0 * w;
            let c10 = nu1 * mv0 * w;
            let c01 = nu0 * mv1 * w;
            let c20 = nu2 * mv0 * w;
            let c11 = nu1 * mv1 * w;
            let c02 = nu0 * mv2 * w;

            for k in 0..3 {
                a00[k] += c00 * p[k];
                a10[k] += c10 * p[k];
                a01[k] += c01 * p[k];
                a20[k] += c20 * p[k];
                a11[k] += c11 * p[k];
                a02[k] += c02 * p[k];
            }
            w00 += c00;
            w10 += c10;
            w01 += c01;
            w20 += c20;
            w11 += c11;
            w02 += c02;
        }
    }

    let inv_w = if w00.abs() > GEOM_EPS { 1.0 / w00 } else { 1.0 };
    let point = vec3::scale(a00, inv_w);
    let du = vec3::scale(vec3::sub(a10, vec3::scale(point, w10)), inv_w);
    let dv = vec3::scale(vec3::sub(a01, vec3::scale(point, w01)), inv_w);

    let duu_num = vec3::sub(
        vec3::sub(a20, vec3::scale(du, 2.0 * w10)),
        vec3::scale(point, w20),
    );
    let duv_num = vec3::sub(
        vec3::sub(vec3::sub(a11, vec3::scale(dv, w10)), vec3::scale(du, w01)),
        vec3::scale(point, w11),
    );
    let dvv_num = vec3::sub(
        vec3::sub(a02, vec3::scale(dv, 2.0 * w01)),
        vec3::scale(point, w02),
    );

    SurfaceDerivatives {
        point,
        du,
        dv,
        duu: vec3::scale(duu_num, inv_w),
        duv: vec3::scale(duv_num, inv_w),
        dvv: vec3::scale(dvv_num, inv_w),
    }
}

/// Evaluate exact first/second fundamental forms, Gaussian/Mean/principal curvatures,
/// principal directions, and radii of curvature at `(u, v)` on `patch`.
/// Returns `None` at a degenerate point (e.g., sphere pole) where `||du x dv|| <= 1e-12`.
///
/// Example: `let sample = eval_surface_curvature(&patch, 0.5, 0.5);`
pub fn eval_surface_curvature(
    patch: &NurbsSurfacePatch,
    u: f64,
    v: f64,
) -> Option<SurfaceCurvatureSample> {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let uc = u.clamp(u_min, u_max);
    let vc = v.clamp(v_min, v_max);
    let d = eval_surface_derivatives(patch, uc, vc);

    let cross = vec3::cross(d.du, d.dv);
    let normal = vec3::normalize(cross, GEOM_EPS)?;

    let first_form = FirstFundamentalForm {
        e: vec3::dot(d.du, d.du),
        f: vec3::dot(d.du, d.dv),
        g: vec3::dot(d.dv, d.dv),
    };
    let det_first = first_form.determinant();
    if !det_first.is_finite() || det_first <= GEOM_EPS * GEOM_EPS {
        return None;
    }

    let second_form = SecondFundamentalForm {
        l: vec3::dot(d.duu, normal),
        m: vec3::dot(d.duv, normal),
        n: vec3::dot(d.dvv, normal),
    };

    let gaussian = second_form.determinant() / det_first;
    let mean = (first_form.e * second_form.n - 2.0 * first_form.f * second_form.m
        + first_form.g * second_form.l)
        / (2.0 * det_first);
    let disc = (mean * mean - gaussian).max(0.0).sqrt();
    let kappa_max = mean + disc;
    let kappa_min = mean - disc;

    let (dir_max, dir_min) = principal_directions(
        d.du,
        d.dv,
        normal,
        first_form,
        second_form,
        det_first,
        kappa_max,
    );

    Some(SurfaceCurvatureSample {
        u: uc,
        v: vc,
        point: d.point,
        normal,
        first_form,
        second_form,
        gaussian,
        mean,
        kappa_max,
        kappa_min,
        dir_max,
        dir_min,
        radius_max: radius_of_curvature(kappa_max),
        radius_min: radius_of_curvature(kappa_min),
    })
}

/// Sample curvature across a uniform `nu x nv` parameter grid over `patch`.
///
/// Example: `let grid = sample_surface_curvature_grid(&patch, 5, 5);`
pub fn sample_surface_curvature_grid(
    patch: &NurbsSurfacePatch,
    nu: usize,
    nv: usize,
) -> Vec<Vec<Option<SurfaceCurvatureSample>>> {
    let rows = nu.max(1);
    let cols = nv.max(1);
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    (0..rows)
        .map(|iu| {
            let u = grid_param(u_min, u_max, iu, rows);
            (0..cols)
                .map(|iv| {
                    let v = grid_param(v_min, v_max, iv, cols);
                    eval_surface_curvature(patch, u, v)
                })
                .collect()
        })
        .collect()
}

/// Sample a 3D curve curvature comb with needle endpoints, peak curvature, and inflection
/// point detection.
///
/// Example: `let comb = sample_curve_curvature_comb(&curve, 21, 1.0);`
pub fn sample_curve_curvature_comb(
    curve: &NurbsCurve3D,
    samples: usize,
    scale: f64,
) -> CurveCurvatureComb {
    let count = samples.max(2);
    let (t_min, t_max) = curve.domain();
    let mut comb_samples = Vec::with_capacity(count);
    let mut peak_index = None;
    let mut max_curvature = 0.0_f64;
    let mut min_curvature = f64::INFINITY;

    for i in 0..count {
        let t = grid_param(t_min, t_max, i, count);
        let point = curve.eval(t);
        let tangent = curve.unit_tangent(t).unwrap_or([0.0; 3]);
        let curvature_vector = curve.curvature_vector(t);
        let curvature = vec3::norm(curvature_vector);
        let needle_end = vec3::add(point, vec3::scale(curvature_vector, scale));
        if peak_index.is_none() || curvature > max_curvature {
            max_curvature = curvature;
            peak_index = Some(i);
        }
        if curvature < min_curvature {
            min_curvature = curvature;
        }
        comb_samples.push(CurveCombSample {
            t,
            point,
            tangent,
            curvature_vector,
            curvature,
            radius: radius_of_curvature(curvature),
            needle_end,
        });
    }

    let inflection_parameters = detect_inflections(&comb_samples);
    if !min_curvature.is_finite() {
        min_curvature = 0.0;
    }
    CurveCurvatureComb {
        samples: comb_samples,
        peak_index,
        max_curvature,
        min_curvature,
        inflection_parameters,
    }
}

fn principal_directions(
    du: [f64; 3],
    dv: [f64; 3],
    normal: [f64; 3],
    first: FirstFundamentalForm,
    second: SecondFundamentalForm,
    det_first: f64,
    kappa_max: f64,
) -> ([f64; 3], [f64; 3]) {
    // Shape operator S = I^{-1} II in the (du, dv) tangent basis.
    let s11 = (first.g * second.l - first.f * second.m) / det_first;
    let s12 = (first.g * second.m - first.f * second.n) / det_first;
    let s21 = (first.e * second.m - first.f * second.l) / det_first;
    let s22 = (first.e * second.n - first.f * second.m) / det_first;

    // Two candidate eigenvectors of (S - kappa_max * I) v = 0.
    let cand1 = (-s12, s11 - kappa_max);
    let cand2 = (s22 - kappa_max, -s21);
    let n1 = cand1.0 * cand1.0 + cand1.1 * cand1.1;
    let n2 = cand2.0 * cand2.0 + cand2.1 * cand2.1;

    let (alpha, beta) = if n1 >= n2 { cand1 } else { cand2 };
    let tangent_max = if n1.max(n2) > GEOM_EPS * GEOM_EPS {
        vec3::add(vec3::scale(du, alpha), vec3::scale(dv, beta))
    } else {
        // Umbilic point (e.g., plane or sphere): pick any orthonormal tangent pair.
        du
    };

    let dir_max = vec3::normalize(tangent_max, GEOM_EPS)
        .or_else(|| vec3::normalize(du, GEOM_EPS))
        .unwrap_or([1.0, 0.0, 0.0]);
    let dir_min =
        vec3::normalize(vec3::cross(normal, dir_max), GEOM_EPS).unwrap_or([0.0, 1.0, 0.0]);
    (dir_max, dir_min)
}

fn detect_inflections(samples: &[CurveCombSample]) -> Vec<f64> {
    let mut inflections = Vec::new();
    let mut prev_nz: Option<usize> = None;
    for (idx, sample) in samples.iter().enumerate() {
        if sample.curvature <= INFLECTION_EPS {
            continue;
        }
        if let Some(p_idx) = prev_nz {
            let prev = &samples[p_idx];
            if vec3::dot(prev.curvature_vector, sample.curvature_vector) < 0.0
                && let Some(axis) = vec3::normalize(prev.curvature_vector, INFLECTION_EPS)
            {
                let s0 = vec3::dot(prev.curvature_vector, axis);
                let s1 = vec3::dot(sample.curvature_vector, axis);
                let denom = s0 - s1;
                let alpha = if denom.abs() > GEOM_EPS {
                    (s0 / denom).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                inflections.push(prev.t + alpha * (sample.t - prev.t));
            }
        }
        prev_nz = Some(idx);
    }
    inflections
}

pub(crate) fn grid_param(min: f64, max: f64, idx: usize, count: usize) -> f64 {
    if count <= 1 {
        0.5 * (min + max)
    } else {
        let frac = idx as f64 / (count - 1) as f64;
        min + frac * (max - min)
    }
}
