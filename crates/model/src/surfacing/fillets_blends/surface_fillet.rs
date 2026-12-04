// SPDX-License-Identifier: GPL-2.0-only
//! Class-A Surface Fillet builder supporting exact rational Circular arcs, constant-width
//! Chordal fillets, and degree-5 G2 Curvature cross-sections (Milestone M49 P1, #4252).

use super::super::{
    blend_curve::{BlendCurveSpec, BlendEndpointState, build_blend_curve},
    primary_surfaces::{NurbsCurve3d, NurbsSurfacePatch, skin_surface},
    tool_contract::{ClassAContinuityTolerances, ContinuityOrder},
};
use super::edge_eval::clamped_bezier_knots;
use super::fillet_solver::{
    FilletStation, closest_surface_uv, select_spine_direction, surface_normal_curvature,
    trace_fillet_stations,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const GEOM_EPS: f64 = 1e-12;
const CM_TO_MM: f64 = 10.0;

/// Cross-section profile law for a Class-A surface fillet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceFilletMode {
    /// Exact rational quadratic circular arc of constant rolling-ball radius (`G1`).
    Circular,
    /// Rational quadratic circular arc with radius adjusted per station to hold constant chordal width.
    Chordal,
    /// Non-rational degree-5 Bézier cross-section matching G2 curvature on both support surfaces.
    G2Curvature,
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
    /// Fullness / tangent-magnitude scale for `G2Curvature` sections (default `1.0`, must be `> 0`).
    pub form_factor: f64,
    /// Target cross-boundary continuity (`G1Tangent` for circular/chordal, `G2Curvature` for G2).
    pub continuity: ContinuityOrder,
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
    /// Build the NURBS surface fillet strip for this specification.
    ///
    /// Example: `let fillet = spec.build()?;`
    pub fn build(&self) -> Result<NurbsSurfacePatch, String> {
        build_surface_fillet(self)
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
    if !spec.radius.is_finite() || spec.radius <= GEOM_EPS {
        return Err(format!(
            "surface fillet radius ({}) must be finite and > 0",
            spec.radius
        ));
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

    let initial_r = if spec.mode == SurfaceFilletMode::Chordal {
        spec.radius / std::f64::consts::SQRT_2
    } else {
        spec.radius
    };

    let (sweep_u_a, seed_x) =
        select_spine_direction(&spec.surface_a, &spec.surface_b, sign_a, sign_b, initial_r)?;

    let stations = trace_fillet_stations(
        spec, sweep_u_a, seed_x, sign_a, sign_b, initial_r, n_stations,
    )?;

    let mut sections = Vec::with_capacity(stations.len());
    for st in &stations {
        sections.push(build_fillet_section(spec, st, sign_a, sign_b)?);
    }

    let raw = skin_surface(&sections).map_err(|e| e.to_string())?;
    transpose_patch(&raw)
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
) -> Result<NurbsCurve3d, String> {
    let ra_hat =
        vec3::normalize(vec3::sub(st.pa, st.center), GEOM_EPS).ok_or("degenerate radius A")?;
    let rb_hat =
        vec3::normalize(vec3::sub(st.pb, st.center), GEOM_EPS).ok_or("degenerate radius B")?;
    let half_phi = 0.5 * vec3::dot(ra_hat, rb_hat).clamp(-1.0, 1.0).acos();
    let cos_half = half_phi.cos();
    if cos_half.abs() < 1e-6 {
        return Err(
            "fillet arc angle approaches 180 degrees; cannot form single quadratic arc".into(),
        );
    }
    let bisector =
        vec3::normalize(vec3::add(ra_hat, rb_hat), GEOM_EPS).ok_or("degenerate fillet bisector")?;
    let q1 = vec3::add(st.center, vec3::scale(bisector, st.radius / cos_half));

    if spec.mode != SurfaceFilletMode::G2Curvature
        && spec.continuity != ContinuityOrder::G2Curvature
    {
        return NurbsCurve3d::new(
            2,
            clamped_bezier_knots(2),
            vec![st.pa, q1, st.pb],
            Some(vec![1.0, cos_half, 1.0]),
        )
        .map_err(|e| e.to_string());
    }

    let tan_a = vec3::normalize(vec3::sub(q1, st.pa), GEOM_EPS).ok_or("degenerate fillet tan_a")?;
    let tan_b = vec3::normalize(vec3::sub(st.pb, q1), GEOM_EPS).ok_or("degenerate fillet tan_b")?;
    let ka = surface_normal_curvature(&spec.surface_a, st.ua, st.va, tan_a, sign_a);
    let kb = surface_normal_curvature(&spec.surface_b, st.ub, st.vb, tan_b, sign_b);

    let blend = build_blend_curve(&BlendCurveSpec {
        start: BlendEndpointState {
            point: st.pa,
            tangent: tan_a,
            curvature: ka,
            d3: None,
        },
        end: BlendEndpointState {
            point: st.pb,
            tangent: tan_b,
            curvature: kb,
            d3: None,
        },
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: spec.form_factor,
        scale_b: spec.form_factor,
    })?;

    NurbsCurve3d::new(
        blend.degree,
        blend.knots,
        blend.control_points,
        blend.weights,
    )
    .map_err(|e| e.to_string())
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::surfacing::primary_surfaces::primitive_plane;

    fn orthogonal_planes() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
        let plane_a = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 6.0)
            .expect("plane_a");
        let plane_b = primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 6.0, 10.0)
            .expect("plane_b");
        (plane_a, plane_b)
    }

    #[test]
    fn circular_fillet_has_exact_radius_and_g1_contact() {
        let (plane_a, plane_b) = orthogonal_planes();
        let fillet = SurfaceFilletSpec {
            surface_a: plane_a.clone(),
            surface_b: plane_b.clone(),
            mode: SurfaceFilletMode::Circular,
            radius: 1.5,
            form_factor: 1.0,
            continuity: ContinuityOrder::G1Tangent,
            flip_normal_a: false,
            flip_normal_b: false,
            u_samples: 5,
        }
        .build()
        .expect("circular fillet");
        assert_eq!(fillet.v_degree, 2);
        assert!(fillet.weights.is_some());

        for i in 0..=8 {
            let u = i as f64 / 8.0;
            for j in 0..=8 {
                let v = j as f64 / 8.0;
                let p = fillet.eval(u, v);
                let dist = ((p[1] - 1.5).powi(2) + (p[2] - 1.5).powi(2)).sqrt();
                assert!((dist - 1.5).abs() < 1e-6, "radius mismatch: {dist}");
            }
        }
        let report = verify_fillet_contact(&fillet, &plane_a, &plane_b, 10).expect("contact");
        assert!(
            report.satisfies_g1(ClassAContinuityTolerances::default()),
            "{report:?}"
        );
    }

    #[test]
    fn chordal_and_g2_fillets_satisfy_contact_tangency() {
        let (plane_a, plane_b) = orthogonal_planes();
        let chordal = SurfaceFilletSpec {
            surface_a: plane_a.clone(),
            surface_b: plane_b.clone(),
            mode: SurfaceFilletMode::Chordal,
            radius: 2.0,
            form_factor: 1.0,
            continuity: ContinuityOrder::G1Tangent,
            flip_normal_a: false,
            flip_normal_b: false,
            u_samples: 5,
        }
        .build()
        .expect("chordal");
        let chord = vec3::dist(chordal.eval(0.5, 0.0), chordal.eval(0.5, 1.0));
        assert!((chord - 2.0).abs() < 1e-5, "chord width {chord} != 2.0");

        let g2 = SurfaceFilletSpec {
            surface_a: plane_a.clone(),
            surface_b: plane_b.clone(),
            mode: SurfaceFilletMode::G2Curvature,
            radius: 1.5,
            form_factor: 1.0,
            continuity: ContinuityOrder::G2Curvature,
            flip_normal_a: false,
            flip_normal_b: false,
            u_samples: 5,
        }
        .build()
        .expect("g2");
        assert_eq!(g2.v_degree, 5);
        let report = verify_fillet_contact(&g2, &plane_a, &plane_b, 10).expect("g2 contact");
        assert!(
            report.satisfies_g1(ClassAContinuityTolerances::default()),
            "{report:?}"
        );
    }
}
