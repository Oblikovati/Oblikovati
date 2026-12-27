// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Surface Fillet builder supporting exact rational Circular arcs, G1 Tangent
//! cross-sections, constant-width Chordal fillets, degree-5 G2 Curvature cross-sections,
//! variable-radius laws, and support-surface trim modes (Milestone M49, #4252, #4261).

use super::super::{
    blend_curve::{BlendCurveSpec, BlendEndpointState, build_blend_curve},
    curves::NurbsCurve3D,
    primary_surfaces::{NurbsSurfacePatch, skin_surface},
    tool_contract::ContinuityOrder,
};
use super::edge_eval::clamped_bezier_knots;
use super::fillet_solver::{
    FilletStation, surface_normal_curvature, trace_fillet_stations_symmetric,
};
use super::fillet_trim::{SurfaceFilletResult, assemble_fillet_result};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;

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
            Self::MultiStation(stations) => validate_multi_station(stations),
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

fn validate_multi_station(stations: &[(f64, f64)]) -> Result<(), String> {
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

fn eval_pchip_stations(stations: &[(f64, f64)], t: f64) -> f64 {
    let n = stations.len();
    if t <= stations[0].0 {
        return stations[0].1;
    }
    if t >= stations[n - 1].0 {
        return stations[n - 1].1;
    }
    if n == 2 {
        let (a, b) = (stations[0], stations[1]);
        return a.1 + (b.1 - a.1) * (t - a.0) / (b.0 - a.0);
    }
    let (h, m) = pchip_slopes(stations);
    let s = (0..n - 1)
        .find(|&i| t <= stations[i + 1].0)
        .unwrap_or(n - 2);
    eval_hermite_segment(stations[s], stations[s + 1], (m[s], m[s + 1]), h[s], t)
}

fn pchip_slopes(stations: &[(f64, f64)]) -> (Vec<f64>, Vec<f64>) {
    let n = stations.len();
    let h: Vec<f64> = (0..n - 1)
        .map(|i| stations[i + 1].0 - stations[i].0)
        .collect();
    let d: Vec<f64> = (0..n - 1)
        .map(|i| (stations[i + 1].1 - stations[i].1) / h[i])
        .collect();
    let mut m = vec![0.0; n];
    for k in 1..n - 1 {
        if d[k - 1] * d[k] > 0.0 {
            let (w1, w2) = (2.0 * h[k] + h[k - 1], h[k] + 2.0 * h[k - 1]);
            m[k] = (w1 + w2) / (w1 / d[k - 1] + w2 / d[k]);
        }
    }
    m[0] = pchip_endpoint_slope(h[0], h[1], d[0], d[1]);
    m[n - 1] = pchip_endpoint_slope(h[n - 2], h[n - 3], d[n - 2], d[n - 3]);
    (h, m)
}

fn eval_hermite_segment(
    (t0, y0): (f64, f64),
    (_, y1): (f64, f64),
    (m0, m1): (f64, f64),
    hk: f64,
    t: f64,
) -> f64 {
    let s = (t - t0) / hk;
    let (s2, s3) = (s * s, s * s * s);
    (2.0 * s3 - 3.0 * s2 + 1.0) * y0
        + (s3 - 2.0 * s2 + s) * hk * m0
        + (-2.0 * s3 + 3.0 * s2) * y1
        + (s3 - s2) * hk * m1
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
    validate_fillet_spec(spec)?;
    let (sa, sb) = (sign_for(spec.flip_normal_a), sign_for(spec.flip_normal_b));
    let mid_r = spec.effective_radius_at(0.5);
    let init_r = if spec.mode == SurfaceFilletMode::Chordal {
        mid_r / std::f64::consts::SQRT_2
    } else {
        mid_r
    };
    let stations = trace_with_flip_hint(spec, (sa, sb), init_r, spec.u_samples.max(2))?;
    let sections: Vec<_> = stations
        .iter()
        .map(|st| build_fillet_section(spec, st, sa, sb))
        .collect::<Result<_, _>>()?;
    let patch = transpose_patch(&skin_surface(&sections).map_err(|e| e.to_string())?)?;
    Ok((patch, stations))
}

fn sign_for(flip: bool) -> f64 {
    if flip { -1.0 } else { 1.0 }
}

fn validate_fillet_spec(spec: &SurfaceFilletSpec) -> Result<(), String> {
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
    Ok(())
}

fn trace_with_flip_hint(
    spec: &SurfaceFilletSpec,
    (sa, sb): (f64, f64),
    init_r: f64,
    n: usize,
) -> Result<Vec<FilletStation>, String> {
    let err = match trace_fillet_stations_symmetric(spec, sa, sb, init_r, n) {
        Ok(stations) => return Ok(stations),
        Err(err) => err,
    };
    if err.contains("No fillet: sets do not meet within radius") {
        let tried = [(spec.flip_normal_a, spec.flip_normal_b)];
        if let Some((fa, fb)) = spec.probe_working_flip_combination(&tried, init_r, n) {
            return Err(format!(
                "No fillet: sets do not meet within radius (flipNormalA={fa}, flipNormalB={fb} succeeds)"
            ));
        }
    }
    Err(err)
}

fn build_fillet_section(
    spec: &SurfaceFilletSpec,
    st: &FilletStation,
    sign_a: f64,
    sign_b: f64,
) -> Result<NurbsCurve3D, String> {
    let (q1, cos_half, tan_a, tan_b) = station_section_frame(st)?;
    if spec.mode == SurfaceFilletMode::G0Chamfer {
        return Ok(NurbsCurve3D::line(st.pa, st.pb));
    }
    let Some(order) = high_order_continuity(spec) else {
        return build_low_order_section(spec, st, (q1, cos_half), (tan_a, tan_b));
    };
    let ka = surface_normal_curvature(&spec.surface_a, st.ua, st.va, tan_a, sign_a);
    let kb = surface_normal_curvature(&spec.surface_b, st.ub, st.vb, tan_b, sign_b);
    build_blend_section(st, (tan_a, tan_b), (ka, kb), order, spec.form_factor)
}

fn high_order_continuity(spec: &SurfaceFilletSpec) -> Option<ContinuityOrder> {
    if spec.mode == SurfaceFilletMode::G3Curvature
        || spec.continuity == ContinuityOrder::G3CurvatureRate
    {
        Some(ContinuityOrder::G3CurvatureRate)
    } else if spec.mode == SurfaceFilletMode::G2Curvature
        || spec.continuity == ContinuityOrder::G2Curvature
    {
        Some(ContinuityOrder::G2Curvature)
    } else {
        None
    }
}

fn build_low_order_section(
    spec: &SurfaceFilletSpec,
    st: &FilletStation,
    (q1, cos_half): ([f64; 3], f64),
    tans: ([f64; 3], [f64; 3]),
) -> Result<NurbsCurve3D, String> {
    if spec.mode == SurfaceFilletMode::G1Tangent {
        return build_blend_section(
            st,
            tans,
            ([0.0; 3], [0.0; 3]),
            ContinuityOrder::G1Tangent,
            spec.form_factor,
        );
    }
    let w = Some(vec![1.0, cos_half, 1.0]);
    NurbsCurve3D::from_explicit(2, vec![st.pa, q1, st.pb], w, clamped_bezier_knots(2))
}

type StationSectionFrame = ([f64; 3], f64, [f64; 3], [f64; 3]);

fn station_section_frame(st: &FilletStation) -> Result<StationSectionFrame, String> {
    let ra = vec3::normalize(vec3::sub(st.pa, st.center), GEOM_EPS).ok_or("degenerate radius A")?;
    let rb = vec3::normalize(vec3::sub(st.pb, st.center), GEOM_EPS).ok_or("degenerate radius B")?;
    let cos_half = (0.5 * vec3::dot(ra, rb).clamp(-1.0, 1.0).acos()).cos();
    if cos_half.abs() < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(
            "fillet arc angle approaches 180 degrees; cannot form single quadratic arc".into(),
        );
    }
    let bis = vec3::normalize(vec3::add(ra, rb), GEOM_EPS).ok_or("degenerate fillet bisector")?;
    let q1 = vec3::add(st.center, vec3::scale(bis, st.radius / cos_half));
    let tan_a = vec3::normalize(vec3::sub(q1, st.pa), GEOM_EPS).ok_or("degenerate fillet tan_a")?;
    let tan_b = vec3::normalize(vec3::sub(st.pb, q1), GEOM_EPS).ok_or("degenerate fillet tan_b")?;
    Ok((q1, cos_half, tan_a, tan_b))
}

fn blend_endpoint(
    point: [f64; 3],
    tangent: [f64; 3],
    curvature: [f64; 3],
    d3: Option<[f64; 3]>,
) -> BlendEndpointState {
    BlendEndpointState {
        point,
        tangent,
        curvature,
        d3,
    }
}

fn build_blend_section(
    st: &FilletStation,
    (ta, tb): ([f64; 3], [f64; 3]),
    (ka, kb): ([f64; 3], [f64; 3]),
    order: ContinuityOrder,
    scale: f64,
) -> Result<NurbsCurve3D, String> {
    let d3 = (order == ContinuityOrder::G3CurvatureRate).then_some([0.0; 3]);
    let spec = BlendCurveSpec {
        start: blend_endpoint(st.pa, ta, ka, d3),
        end: blend_endpoint(st.pb, tb, kb, d3),
        continuity_a: order,
        continuity_b: order,
        scale_a: scale,
        scale_b: scale,
    };
    build_blend_curve(&spec)
}

fn transpose_patch(patch: &NurbsSurfacePatch) -> Result<NurbsSurfacePatch, String> {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    let cv_grid = (0..nv)
        .map(|iv| (0..nu).map(|iu| patch.cv_grid[iu][iv]).collect())
        .collect();
    let weights = patch.weights.as_ref().map(|w| {
        (0..nv)
            .map(|iv| (0..nu).map(|iu| w[iu][iv]).collect())
            .collect()
    });
    let (vk, uk) = (patch.v_knots.clone(), patch.u_knots.clone());
    NurbsSurfacePatch::new(patch.v_degree, patch.u_degree, vk, uk, cv_grid, weights)
        .map_err(|e| e.to_string())
}
