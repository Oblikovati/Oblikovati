// SPDX-License-Identifier: GPL-2.0-only
//! Skin (multi-section lofted) NURBS surface generation (Piegl & Tiller Section 10.3, #4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{averaged_clamped_knots, collocation_matrix, greville_abscissae, solve_linear_system},
    compat::with_bezier_spans,
    make_curves_compatible, orthogonal_unit,
    skin_closed::closed_skin,
    skin_helpers::{
        average_chord_v_params, prepare_sections, sections_match_endpoints,
        validate_distinct_sections, validate_skin_options,
    },
    vec_add, vec_dist, vec_normalize, vec_scale, vec_sub,
};
use crate::surfacing::{ContinuityOrder, SurfaceStructureMode, curves::NurbsCurve3D};
use serde::{Deserialize, Serialize};

/// Crown control for 2-section ruled Skin surfaces (Alias Skin parity, #4251).
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SkinCrownMode {
    #[default]
    Off,
    /// Crown height as a fraction of the local chord distance between the 2 sections.
    Proportional(f64),
    /// Fixed crown height in model units (cm) along the ruled surface normal.
    Absolute(f64),
}

/// Open or closed (periodic loop) V-topology for Skin surfaces.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SkinTopology {
    #[default]
    Open,
    Closed,
}

/// Flow control for aligning section curve directions and parameter ranges.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SkinFlowControl {
    #[default]
    Default,
    Extend,
    ConnectEnds,
}

/// The largest crown shape: the weight of the middle row is then 2.5.
pub(super) const MAX_CROWN_SHAPE: f64 = 2.0;

fn default_crown_position() -> f64 {
    0.5
}

/// Full option set for `skin_surface_with_options` (Alias Skin parity, #4251).
/// `Default` preserves the exact behavior of `skin_surface`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinOptions {
    pub crown: SkinCrownMode,
    #[serde(default)]
    pub crown_flip: bool,
    #[serde(default)]
    pub crown_shape: f64,
    #[serde(default = "default_crown_position")]
    pub crown_position: f64,
    pub topology: SkinTopology,
    pub flow_control: SkinFlowControl,
    #[serde(default)]
    pub explicit_control: bool,
    pub rebuild_spans: Option<usize>,
    /// The degree along the sections with explicit control; `None` keeps their own degree.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub degree_u: Option<usize>,
    pub min_span_length: f64,
    pub structure: SurfaceStructureMode,
    pub start_continuity: ContinuityOrder,
    pub end_continuity: ContinuityOrder,
}

impl Default for SkinOptions {
    fn default() -> Self {
        Self {
            crown: SkinCrownMode::Off,
            crown_flip: false,
            crown_shape: 0.0,
            crown_position: default_crown_position(),
            topology: SkinTopology::Open,
            flow_control: SkinFlowControl::Default,
            explicit_control: false,
            rebuild_spans: None,
            degree_u: None,
            min_span_length: 0.01,
            structure: SurfaceStructureMode::default(),
            start_continuity: ContinuityOrder::G0Position,
            end_continuity: ContinuityOrder::G0Position,
        }
    }
}

/// Construct a lofted NURBS skin surface interpolating `N >= 2` section curves.
///
/// - For `N == 2`, produces an exact linear ruled surface (`v_degree = 1`).
/// - For `N == 3`, produces a clamped quadratic skinned surface (`v_degree = 2`).
/// - For `N >= 4`, produces a clamped cubic skinned surface (`v_degree = 3`).
///
/// Section curves with differing degrees or knot vectors are made compatible automatically via
/// exact degree elevation and knot refinement, and every input section is interpolated exactly.
///
/// Example:
/// ```ignore
/// let patch = skin_surface(&[section0, section1, section2])?;
/// ```ignore
pub fn skin_surface(sections: &[NurbsCurve3D]) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    skin_surface_with_options(sections, &SkinOptions::default())
}

/// Construct a lofted NURBS skin surface with full Alias option parity (Crown, Closed topology,
/// Flow Control, Rebuild / Min Span Length, Structure, and boundary continuity metadata).
///
/// Example:
/// ```ignore
/// let opts = SkinOptions { crown: SkinCrownMode::Proportional(0.15), ..Default::default() };
/// let patch = skin_surface_with_options(&[s0, s1], &opts)?;
/// ```ignore
pub fn skin_surface_with_options(
    sections: &[NurbsCurve3D],
    options: &SkinOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_skin_options(sections.len(), options)?;
    validate_distinct_sections(sections)?;
    let compat = compatible_sections(sections, options)?;
    let v_params = average_chord_v_params(&compat);
    if options.topology == SkinTopology::Closed {
        return closed_skin(&compat, &v_params);
    }
    let v_degree = (compat.len() - 1).min(3);
    let v_knots = averaged_clamped_knots(&v_params, v_degree);
    if compat.len() == 2 {
        return build_two_section_skin(&compat, v_knots, options);
    }
    solve_multi_section_skin(&compat, v_degree, &v_params, v_knots)
}

/// The sections with one knot vector; a closed skin has the first section again at the end.
fn compatible_sections(
    sections: &[NurbsCurve3D],
    options: &SkinOptions,
) -> Result<Vec<NurbsCurve3D>, PrimarySurfaceError> {
    let mut prepared = prepare_sections(sections, options)?;
    if matches!(options.topology, SkinTopology::Closed) && !sections_match_endpoints(&prepared) {
        prepared.push(prepared[0].clone());
    }
    let compat = make_curves_compatible(&prepared)?;
    Ok(match options.structure {
        SurfaceStructureMode::Bezier => compat.iter().map(with_bezier_spans).collect(),
        _ => compat,
    })
}

fn build_two_section_skin(
    compat: &[NurbsCurve3D],
    v_knots: Vec<f64>,
    options: &SkinOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let any_rat = compat.iter().any(|c| c.weights.is_some());
    let (u_deg, u_knots) = (compat[0].degree, compat[0].knots.clone());
    let flat = match options.crown {
        SkinCrownMode::Off => true,
        SkinCrownMode::Proportional(v) | SkinCrownMode::Absolute(v) => {
            v.abs() <= crate::tolerances::SINGULARITY_TOL
        }
    };
    if flat {
        build_ruled_two_section(compat, u_deg, u_knots, v_knots, any_rat)
    } else {
        build_crowned_two_section(compat, u_deg, u_knots, any_rat, options)
    }
}

fn solve_multi_section_skin(
    compat: &[NurbsCurve3D],
    v_deg: usize,
    v_params: &[f64],
    v_knots: Vec<f64>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let (k, pu) = (compat.len(), compat[0].control_points.len());
    let mat = collocation_matrix(v_params, v_deg, &v_knots);
    let mut cv = vec![vec![[0.0; 3]; k]; pu];
    let any_w = compat.iter().any(|c| c.weights.is_some());
    let mut wt = any_w.then(|| vec![vec![1.0; k]; pu]);
    for iu in 0..pu {
        let wr = wt.as_mut().map(|g| g[iu].as_mut_slice());
        solve_skin_row(compat, &mat, iu, &mut cv[iu], wr)?;
    }
    let (u_deg, uk) = (compat[0].degree, compat[0].knots.clone());
    NurbsSurfacePatch::new(u_deg, v_deg, uk, v_knots, cv, wt)
}

fn solve_skin_row(
    compat: &[NurbsCurve3D],
    mat: &[Vec<f64>],
    iu: usize,
    cv_row: &mut [[f64; 3]],
    w_row: Option<&mut [f64]>,
) -> Result<(), PrimarySurfaceError> {
    if let Some(wr) = w_row {
        return solve_rational_skin_row(compat, mat, iu, cv_row, wr);
    }
    let rhs: Vec<_> = compat.iter().map(|c| c.control_points[iu]).collect();
    cv_row.copy_from_slice(&solve_linear_system(mat.to_vec(), rhs)?);
    Ok(())
}

fn solve_rational_skin_row(
    compat: &[NurbsCurve3D],
    mat: &[Vec<f64>],
    iu: usize,
    cv_row: &mut [[f64; 3]],
    w_row: &mut [f64],
) -> Result<(), PrimarySurfaceError> {
    let rhs: Vec<[f64; 4]> = compat.iter().map(|c| hom_pole(c, iu)).collect();
    for (iv, h) in solve_linear_system(mat.to_vec(), rhs)?.iter().enumerate() {
        if h[3] <= crate::tolerances::SINGULARITY_TOL {
            return Err(PrimarySurfaceError::DegenerateGeometry(
                "rational skinning produced non-positive weight".into(),
            ));
        }
        (cv_row[iv], w_row[iv]) = ([h[0] / h[3], h[1] / h[3], h[2] / h[3]], h[3]);
    }
    Ok(())
}

fn hom_pole(c: &NurbsCurve3D, iu: usize) -> [f64; 4] {
    let (p, w) = (
        c.control_points[iu],
        c.weights.as_ref().map_or(1.0, |ws| ws[iu]),
    );
    [p[0] * w, p[1] * w, p[2] * w, w]
}

struct CrownParams {
    pos: f64,
    flip_sign: f64,
    w_mid_factor: f64,
    height_gain: f64,
    use_shape_weight: bool,
}

impl CrownParams {
    fn from_options(options: &SkinOptions) -> Self {
        let pos = options.crown_position.clamp(0.05, 0.95);
        let shape = options.crown_shape.clamp(-1.0, MAX_CROWN_SHAPE);
        let w_mid_factor = (1.0 + 0.75 * shape).clamp(0.2, 3.0);
        let (b0, b1, b2) = (
            (1.0 - pos).powi(2),
            2.0 * pos * (1.0 - pos) * w_mid_factor,
            pos * pos,
        );
        Self {
            pos,
            flip_sign: if options.crown_flip { -1.0 } else { 1.0 },
            w_mid_factor,
            height_gain: (b0 + b1 + b2) / b1,
            use_shape_weight: shape.abs() > crate::tolerances::SINGULARITY_TOL,
        }
    }
}

fn build_crowned_two_section(
    compat: &[NurbsCurve3D],
    u_deg: usize,
    u_knots: Vec<f64>,
    any_rat: bool,
    opt: &SkinOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let lin_vk = vec![0.0, 0.0, 1.0, 1.0];
    let base = build_ruled_two_section(compat, u_deg, u_knots.clone(), lin_vk, any_rat)?;
    let cp = CrownParams::from_options(opt);
    let gu = greville_abscissae(compat[0].control_points.len(), u_deg, &u_knots);
    let cv = (0..gu.len())
        .map(|i| crowned_row(&base, compat, i, gu[i], &cp, opt.crown))
        .collect();
    let use_w = any_rat || cp.use_shape_weight;
    let wt = use_w.then(|| crowned_weights(compat, gu.len(), cp.w_mid_factor));
    let vk = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(u_deg, 2, u_knots, vk, cv, wt)
}

fn crowned_row(
    base_ruled: &NurbsSurfacePatch,
    compat: &[NurbsCurve3D],
    iu: usize,
    u_g: f64,
    cp: &CrownParams,
    crown: SkinCrownMode,
) -> Vec<[f64; 3]> {
    let (p0, p1) = (compat[0].control_points[iu], compat[1].control_points[iu]);
    let base = vec_add(vec_scale(p0, 1.0 - cp.pos), vec_scale(p1, cp.pos));
    let height = cp.flip_sign * crown_height(crown, vec_dist(p1, p0));
    let n = base_ruled.normal(u_g, cp.pos).unwrap_or_else(|| {
        orthogonal_unit(vec_normalize(vec_sub(p1, p0)).unwrap_or([0.0, 1.0, 0.0]))
    });
    vec![p0, vec_add(base, vec_scale(n, height * cp.height_gain)), p1]
}

fn crown_height(crown: SkinCrownMode, chord: f64) -> f64 {
    match crown {
        SkinCrownMode::Proportional(ratio) => ratio * chord,
        SkinCrownMode::Absolute(dist) => dist,
        SkinCrownMode::Off => 0.0,
    }
}

fn crowned_weights(compat: &[NurbsCurve3D], poles_u: usize, w_mid_factor: f64) -> Vec<Vec<f64>> {
    (0..poles_u)
        .map(|iu| {
            let w0 = compat[0].weights.as_ref().map_or(1.0, |ws| ws[iu]);
            let w1 = compat[1].weights.as_ref().map_or(1.0, |ws| ws[iu]);
            vec![w0, 0.5 * (w0 + w1) * w_mid_factor, w1]
        })
        .collect()
}

fn build_ruled_two_section(
    compat: &[NurbsCurve3D],
    u_deg: usize,
    u_knots: Vec<f64>,
    v_knots: Vec<f64>,
    any_rat: bool,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let pu = compat[0].control_points.len();
    let cv = (0..pu)
        .map(|i| vec![compat[0].control_points[i], compat[1].control_points[i]])
        .collect();
    let wt = any_rat.then(|| ruled_weights(compat, pu));
    NurbsSurfacePatch::new(u_deg, 1, u_knots, v_knots, cv, wt)
}

fn ruled_weights(compat: &[NurbsCurve3D], pu: usize) -> Vec<Vec<f64>> {
    (0..pu)
        .map(|i| {
            let w0 = compat[0].weights.as_ref().map_or(1.0, |ws| ws[i]);
            let w1 = compat[1].weights.as_ref().map_or(1.0, |ws| ws[i]);
            vec![w0, w1]
        })
        .collect()
}
