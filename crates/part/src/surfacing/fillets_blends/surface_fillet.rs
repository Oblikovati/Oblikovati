// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Surface Fillet builder supporting exact rational Circular arcs, G1 Tangent
//! cross-sections, constant-width Chordal fillets, degree-5 G2 Curvature cross-sections,
//! variable-radius laws, and support-surface trim modes (Milestone M49, #4252, #4261).

use super::super::{
    blend_curve::{BlendCurveSpec, BlendEndpointState, build_blend_curve},
    curves::NurbsCurve3D,
    primary_surfaces::{NurbsSurfacePatch, skin_surface},
    tool_contract::{ClassAContinuityTolerances, ContinuityOrder},
};
use super::edge_eval::clamped_bezier_knots;
use super::fillet_solver::{
    FilletStation, closest_surface_uv, surface_normal_curvature, trace_fillet_stations_symmetric,
};
use super::fillet_trim::{SurfaceFilletResult, assemble_fillet_result};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const CM_TO_MM: f64 = 10.0;

/// Cross-section profile law for a Class-A surface fillet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceFilletMode {
    /// Linear ruled G0 chamfer cross-section between the two contact lines.
    G0Chamfer,
    /// Exact rational quadratic circular arc of rolling-ball radius (`G1`).
    Circular,
    /// Non-rational cubic Bézier G1 cross-section with tangent length controlled by `form_factor`.
    G1Tangent,
    /// Rational quadratic circular arc with radius adjusted per station to hold constant chordal width.
    Chordal,
    /// Non-rational degree-5 Bézier cross-section matching G2 curvature on both support surfaces.
    G2Curvature,
    /// Non-rational degree-7 Bézier cross-section matching G3 curvature rate on both supports.
    G3Curvature,
}

/// Support-surface trimming behavior for a Class-A surface fillet.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilletTrimType {
    /// Compute contact UV curves on both supports, trim away corner excess, and stitch into a shell.
    Automatic,
    /// Compute and return contact UV curves on both supports without trimming the support surfaces.
    Manual,
    /// Return only the untrimmed fillet strip without contact UV curves or support trimming.
    #[default]
    None,
}

/// Radius (or chordal-width) distribution law evaluated smoothly along the fillet spine `v in [0, 1]`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilletRadiusLaw {
    /// Constant radius along the entire fillet spine.
    Constant(f64),
    /// Linearly varying radius from `start` at `v = 0` to `end` at `v = 1`.
    Linear { start: f64, end: f64 },
    /// Smooth monotone cubic interpolation through sorted `(param, radius)` stations on `[0, 1]`.
    MultiStation(Vec<(f64, f64)>),
}

impl FilletRadiusLaw {
    /// Validate that all radii are finite and strictly positive and station parameters are sorted.
    pub fn validate(&self) -> Result<(), String> {
        match self {
            Self::Constant(r) => check_positive_radius(*r, "constant radius"),
            Self::Linear { start, end } => {
                check_positive_radius(*start, "linear start radius")?;
                check_positive_radius(*end, "linear end radius")
            }
            Self::MultiStation(stations) => {
                if stations.len() < 2 {
                    return Err("multi-station radius law requires at least 2 stations".into());
                }
                for (i, &(t, r)) in stations.iter().enumerate() {
                    if !t.is_finite() || !(0.0..=1.0).contains(&t) {
                        return Err(format!("radius station[{i}] param ({t}) must be in [0, 1]"));
                    }
                    check_positive_radius(r, &format!("radius station[{i}]"))?;
                    if i > 0 && t <= stations[i - 1].0 + GEOM_EPS {
                        return Err(format!(
                            "radius stations must be strictly increasing at index {i}"
                        ));
                    }
                }
                Ok(())
            }
        }
    }

    /// Evaluate the smooth radius law at normalized spine parameter `v in [0, 1]`.
    pub fn eval(&self, v: f64) -> f64 {
        let vc = v.clamp(0.0, 1.0);
        match self {
            Self::Constant(r) => *r,
            Self::Linear { start, end } => start + (end - start) * vc,
            Self::MultiStation(stations) => eval_pchip_stations(stations, vc),
        }
    }
}

fn check_positive_radius(r: f64, label: &str) -> Result<(), String> {
    if !r.is_finite() || r <= GEOM_EPS {
        return Err(format!(
            "surface fillet {label} ({r}) must be finite and > 0"
        ));
    }
    Ok(())
}

fn eval_pchip_stations(stations: &[(f64, f64)], t: f64) -> f64 {
    let n = stations.len();
    if t <= stations[0].0 {
        return stations[0].1;
    }
    if t >= stations[n - 1].0 {
        return stations[n - 1].1;
    }
    if n == 2 {
        let s = (t - stations[0].0) / (stations[1].0 - stations[0].0);
        return stations[0].1 + (stations[1].1 - stations[0].1) * s;
    }
    let h: Vec<f64> = (0..n - 1)
        .map(|i| stations[i + 1].0 - stations[i].0)
        .collect();
    let d: Vec<f64> = (0..n - 1)
        .map(|i| (stations[i + 1].1 - stations[i].1) / h[i])
        .collect();
    let mut m = vec![0.0; n];
    for k in 1..n - 1 {
        if d[k - 1] * d[k] > 0.0 {
            let w1 = 2.0 * h[k] + h[k - 1];
            let w2 = h[k] + 2.0 * h[k - 1];
            m[k] = (w1 + w2) / (w1 / d[k - 1] + w2 / d[k]);
        }
    }
    m[0] = pchip_endpoint_slope(h[0], h[1], d[0], d[1]);
    m[n - 1] = pchip_endpoint_slope(h[n - 2], h[n - 3], d[n - 2], d[n - 3]);

    let mut seg = n - 2;
    for i in 0..n - 1 {
        if t <= stations[i + 1].0 {
            seg = i;
            break;
        }
    }
    let hk = h[seg];
    let s = (t - stations[seg].0) / hk;
    let s2 = s * s;
    let s3 = s2 * s;
    (2.0 * s3 - 3.0 * s2 + 1.0) * stations[seg].1
        + (s3 - 2.0 * s2 + s) * hk * m[seg]
        + (-2.0 * s3 + 3.0 * s2) * stations[seg + 1].1
        + (s3 - s2) * hk * m[seg + 1]
}

fn pchip_endpoint_slope(h0: f64, h1: f64, d0: f64, d1: f64) -> f64 {
    let mut slope = ((2.0 * h0 + h1) * d0 - h0 * d1) / (h0 + h1);
    if slope.signum() != d0.signum() {
        slope = 0.0;
    } else if d0.signum() != d1.signum() && slope.abs() > 3.0 * d0.abs() {
        slope = 3.0 * d0;
    }
    slope
}

/// Specification for a surface fillet strip between two intersecting or adjacent NURBS surfaces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SurfaceFilletSpec {
    pub surface_a: NurbsSurfacePatch,
    pub surface_b: NurbsSurfacePatch,
    pub mode: SurfaceFilletMode,
    /// Rolling-ball radius in `cm` (or target chordal width in `cm` when `mode == Chordal`).
    pub radius: f64,
    /// Optional variable-radius law along spine parameter `v in [0, 1]` (overrides `radius` when `Some`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radius_law: Option<FilletRadiusLaw>,
    /// Fullness / tangent-magnitude scale for `G1Tangent` and `G2Curvature` sections (default `1.0`, `> 0`).
    pub form_factor: f64,
    /// Target cross-boundary continuity (`G1Tangent` for circular/g1/chordal, `G2Curvature` for G2).
    pub continuity: ContinuityOrder,
    /// Support-surface trimming behavior (`Automatic`, `Manual`, or `None`).
    #[serde(default)]
    pub trim_type: FilletTrimType,
    /// Flip `surface_a` normal orientation when placing the rolling ball.
    #[serde(default)]
    pub flip_normal_a: bool,
    /// Flip `surface_b` normal orientation when placing the rolling ball.
    #[serde(default)]
    pub flip_normal_b: bool,
    /// Number of cross-section stations along the fillet spine (`>= 2`, default `9`).
    #[serde(default = "default_u_samples")]
    pub u_samples: usize,
}

fn default_u_samples() -> usize {
    9
}

impl SurfaceFilletSpec {
    /// Evaluate the effective radius (or chordal width) at normalized spine parameter `v in [0, 1]`.
    pub fn effective_radius_at(&self, v: f64) -> f64 {
        match &self.radius_law {
            Some(law) => law.eval(v),
            None => self.radius,
        }
    }

    /// Build the NURBS surface fillet strip for this specification.
    ///
    /// Example: `let fillet = spec.build()?;`
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_surface_fillet(self)
    }

    /// Build the fillet strip along with contact UV curves, trimmed support surfaces, and stitched
    /// shell according to `self.trim_type`.
    ///
    /// Example: `let result = spec.build_with_trim()?;`
    pub fn build_with_trim(&self) -> Result<SurfaceFilletResult, String> {
        build_surface_fillet_with_trim(self)
    }
}

/// Contact-line G0/G1 verification report between a fillet strip and its two support surfaces.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilletContactReport {
    pub max_gap_a_mm: f64,
    pub max_gap_b_mm: f64,
    pub max_normal_angle_a_deg: f64,
    pub max_normal_angle_b_deg: f64,
}

impl FilletContactReport {
    /// Return `true` if both contact rails satisfy G0 position and G1 tangency within `tol`.
    ///
    /// Example: `assert!(report.satisfies_g1(ClassAContinuityTolerances::default()));`
    pub fn satisfies_g1(&self, tol: ClassAContinuityTolerances) -> bool {
        tol.passes_g0(self.max_gap_a_mm)
            && tol.passes_g0(self.max_gap_b_mm)
            && tol.passes_g1(self.max_normal_angle_a_deg)
            && tol.passes_g1(self.max_normal_angle_b_deg)
    }
}

/// Build a clean NURBS fillet strip between `spec.surface_a` and `spec.surface_b`.
///
/// The resulting patch has `v = 0` on `surface_a`, `v = 1` on `surface_b`, and `u` running
/// along the fillet spine.
///
/// Example: `let fillet = build_surface_fillet(&spec)?;`
pub fn build_surface_fillet(spec: &SurfaceFilletSpec) -> Result<NurbsSurfacePatch, String> {
    let (patch, _) = build_fillet_patch_and_stations(spec)?;
    Ok(patch)
}

/// Build the fillet strip together with contact UV curves, trimmed support surfaces, and stitched
/// shell according to `spec.trim_type`.
///
/// Example: `let result = build_surface_fillet_with_trim(&spec)?;`
pub fn build_surface_fillet_with_trim(
    spec: &SurfaceFilletSpec,
) -> Result<SurfaceFilletResult, String> {
    let (patch, stations) = build_fillet_patch_and_stations(spec)?;
    assemble_fillet_result(spec, patch, &stations)
}

pub(crate) fn build_fillet_patch_and_stations(
    spec: &SurfaceFilletSpec,
) -> Result<(NurbsSurfacePatch, Vec<FilletStation>), String> {
    if let Some(law) = &spec.radius_law {
        law.validate()?;
    } else {
        check_positive_radius(spec.radius, "radius")?;
    }
    if !spec.form_factor.is_finite() || spec.form_factor <= GEOM_EPS {
        return Err(format!(
            "surface fillet form_factor ({}) must be finite and > 0",
            spec.form_factor
        ));
    }
    let n_stations = spec.u_samples.max(2);
    let sign_a = if spec.flip_normal_a { -1.0 } else { 1.0 };
    let sign_b = if spec.flip_normal_b { -1.0 } else { 1.0 };

    let mid_r = spec.effective_radius_at(0.5);
    let initial_r = if spec.mode == SurfaceFilletMode::Chordal {
        mid_r / std::f64::consts::SQRT_2
    } else {
        mid_r
    };

    let stations = match trace_fillet_stations_symmetric(
        spec, sign_a, sign_b, initial_r, n_stations,
    ) {
        Ok(stations) => stations,
        Err(err) if err.contains("No fillet: sets do not meet within radius") => {
            if let Some((fa, fb)) = spec.probe_working_flip_combination(
                &[(spec.flip_normal_a, spec.flip_normal_b)],
                initial_r,
                n_stations,
            ) {
                return Err(format!(
                    "No fillet: sets do not meet within radius (flipNormalA={fa}, flipNormalB={fb} succeeds)"
                ));
            }
            return Err(err);
        }
        Err(err) => return Err(err),
    };

    let mut sections = Vec::with_capacity(stations.len());
    for st in &stations {
        sections.push(build_fillet_section(spec, st, sign_a, sign_b)?);
    }

    let raw = skin_surface(&sections).map_err(|e| e.to_string())?;
    let patch = transpose_patch(&raw)?;
    Ok((patch, stations))
}

/// Measure contact position gaps (mm) and normal tangency angles (deg) along both rails
/// (`v = 0` on `surface_a`, `v = 1` on `surface_b`) of `fillet`.
///
/// Example: `let report = verify_fillet_contact(&fillet, &surf_a, &surf_b, 12)?;`
pub fn verify_fillet_contact(
    fillet: &NurbsSurfacePatch,
    surface_a: &NurbsSurfacePatch,
    surface_b: &NurbsSurfacePatch,
    samples: usize,
) -> Result<FilletContactReport, String> {
    let n = samples.max(2);
    let (u0, u1) = fillet.u_domain();
    let (v0, v1) = fillet.v_domain();

    let mut max_gap_a = 0.0_f64;
    let mut max_gap_b = 0.0_f64;
    let mut max_ang_a = 0.0_f64;
    let mut max_ang_b = 0.0_f64;

    for i in 0..=n {
        let u = u0 + (u1 - u0) * (i as f64) / (n as f64);

        let pa = fillet.eval(u, v0);
        let (ua, va) = closest_surface_uv(surface_a, pa);
        max_gap_a = max_gap_a.max(vec3::dist(pa, surface_a.eval(ua, va)) * CM_TO_MM);
        if let (Some(nf), Some(na)) = (fillet.normal(u, v0), surface_a.normal(ua, va)) {
            let ang = vec3::dot(nf, na).abs().clamp(0.0, 1.0).acos().to_degrees();
            max_ang_a = max_ang_a.max(ang);
        }

        let pb = fillet.eval(u, v1);
        let (ub, vb) = closest_surface_uv(surface_b, pb);
        max_gap_b = max_gap_b.max(vec3::dist(pb, surface_b.eval(ub, vb)) * CM_TO_MM);
        if let (Some(nf), Some(nb)) = (fillet.normal(u, v1), surface_b.normal(ub, vb)) {
            let ang = vec3::dot(nf, nb).abs().clamp(0.0, 1.0).acos().to_degrees();
            max_ang_b = max_ang_b.max(ang);
        }
    }

    Ok(FilletContactReport {
        max_gap_a_mm: max_gap_a,
        max_gap_b_mm: max_gap_b,
        max_normal_angle_a_deg: max_ang_a,
        max_normal_angle_b_deg: max_ang_b,
    })
}

fn build_fillet_section(
    spec: &SurfaceFilletSpec,
    st: &FilletStation,
    sign_a: f64,
    sign_b: f64,
) -> Result<NurbsCurve3D, String> {
    let ra_hat =
        vec3::normalize(vec3::sub(st.pa, st.center), GEOM_EPS).ok_or("degenerate radius A")?;
    let rb_hat =
        vec3::normalize(vec3::sub(st.pb, st.center), GEOM_EPS).ok_or("degenerate radius B")?;
    let half_phi = 0.5 * vec3::dot(ra_hat, rb_hat).clamp(-1.0, 1.0).acos();
    let cos_half = half_phi.cos();
    if cos_half.abs() < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(
            "fillet arc angle approaches 180 degrees; cannot form single quadratic arc".into(),
        );
    }
    let bisector =
        vec3::normalize(vec3::add(ra_hat, rb_hat), GEOM_EPS).ok_or("degenerate fillet bisector")?;
    let q1 = vec3::add(st.center, vec3::scale(bisector, st.radius / cos_half));

    let tan_a = vec3::normalize(vec3::sub(q1, st.pa), GEOM_EPS).ok_or("degenerate fillet tan_a")?;
    let tan_b = vec3::normalize(vec3::sub(st.pb, q1), GEOM_EPS).ok_or("degenerate fillet tan_b")?;

    if spec.mode == SurfaceFilletMode::G0Chamfer {
        return Ok(NurbsCurve3D::line(st.pa, st.pb));
    }

    if spec.mode == SurfaceFilletMode::G1Tangent
        && !matches!(
            spec.continuity,
            ContinuityOrder::G2Curvature | ContinuityOrder::G3CurvatureRate
        )
    {
        return build_blend_curve(&BlendCurveSpec {
            start: BlendEndpointState {
                point: st.pa,
                tangent: tan_a,
                curvature: [0.0; 3],
                d3: None,
            },
            end: BlendEndpointState {
                point: st.pb,
                tangent: tan_b,
                curvature: [0.0; 3],
                d3: None,
            },
            continuity_a: ContinuityOrder::G1Tangent,
            continuity_b: ContinuityOrder::G1Tangent,
            scale_a: spec.form_factor,
            scale_b: spec.form_factor,
        });
    }

    if !matches!(
        spec.mode,
        SurfaceFilletMode::G2Curvature | SurfaceFilletMode::G3Curvature
    ) && !matches!(
        spec.continuity,
        ContinuityOrder::G2Curvature | ContinuityOrder::G3CurvatureRate
    ) {
        return NurbsCurve3D::from_explicit(
            2,
            vec![st.pa, q1, st.pb],
            Some(vec![1.0, cos_half, 1.0]),
            clamped_bezier_knots(2),
        );
    }

    let ka = surface_normal_curvature(&spec.surface_a, st.ua, st.va, tan_a, sign_a);
    let kb = surface_normal_curvature(&spec.surface_b, st.ub, st.vb, tan_b, sign_b);
    let is_g3 = spec.mode == SurfaceFilletMode::G3Curvature
        || spec.continuity == ContinuityOrder::G3CurvatureRate;
    let order = if is_g3 {
        ContinuityOrder::G3CurvatureRate
    } else {
        ContinuityOrder::G2Curvature
    };

    let blend = build_blend_curve(&BlendCurveSpec {
        start: BlendEndpointState {
            point: st.pa,
            tangent: tan_a,
            curvature: ka,
            d3: is_g3.then_some([0.0; 3]),
        },
        end: BlendEndpointState {
            point: st.pb,
            tangent: tan_b,
            curvature: kb,
            d3: is_g3.then_some([0.0; 3]),
        },
        continuity_a: order,
        continuity_b: order,
        scale_a: spec.form_factor,
        scale_b: spec.form_factor,
    })?;

    Ok(blend)
}

fn transpose_patch(patch: &NurbsSurfacePatch) -> Result<NurbsSurfacePatch, String> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let cv_grid: Vec<Vec<[f64; 3]>> = (0..nv)
        .map(|iv| (0..nu).map(|iu| patch.cv_grid[iu][iv]).collect())
        .collect();
    let weights = patch.weights.as_ref().map(|w| {
        (0..nv)
            .map(|iv| (0..nu).map(|iu| w[iu][iv]).collect())
            .collect()
    });
    NurbsSurfacePatch::new(
        patch.v_degree,
        patch.u_degree,
        patch.v_knots.clone(),
        patch.u_knots.clone(),
        cv_grid,
        weights,
    )
    .map_err(|e| e.to_string())
}
