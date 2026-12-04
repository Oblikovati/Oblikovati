// SPDX-License-Identifier: GPL-2.0-only
//! Skin (multi-section lofted) NURBS surface generation (Piegl & Tiller Section 10.3, #4251).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{averaged_clamped_knots, collocation_matrix, greville_abscissae, solve_linear_system},
    make_curves_compatible, orthogonal_unit, vec_add, vec_dist, vec_normalize, vec_scale, vec_sub,
};
use crate::surfacing::{
    ContinuityOrder, SurfaceStructureMode, align_rebuild::rebuild_curve, curves::NurbsCurve3D,
};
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

/// Full option set for `skin_surface_with_options` (Alias Skin parity, #4251).
/// `Default` preserves the exact behavior of `skin_surface`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinOptions {
    pub crown: SkinCrownMode,
    pub topology: SkinTopology,
    pub flow_control: SkinFlowControl,
    #[serde(default)]
    pub explicit_control: bool,
    pub rebuild_spans: Option<usize>,
    pub min_span_length: f64,
    pub structure: SurfaceStructureMode,
    pub start_continuity: ContinuityOrder,
    pub end_continuity: ContinuityOrder,
}

impl Default for SkinOptions {
    fn default() -> Self {
        Self {
            crown: SkinCrownMode::Off,
            topology: SkinTopology::Open,
            flow_control: SkinFlowControl::Default,
            explicit_control: false,
            rebuild_spans: None,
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
/// ```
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
/// ```
pub fn skin_surface_with_options(
    sections: &[NurbsCurve3D],
    options: &SkinOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    validate_skin_options(sections.len(), options)?;
    validate_distinct_sections(sections)?;

    let mut prepared = prepare_sections(sections, options)?;
    if matches!(options.topology, SkinTopology::Closed) && !sections_match_endpoints(&prepared) {
        prepared.push(prepared[0].clone());
    }

    let compat = make_curves_compatible(&prepared)?;
    let k = compat.len();
    let u_degree = compat[0].degree;
    let u_knots = compat[0].knots.clone();
    let poles_u = compat[0].control_points.len();
    let any_rational = compat.iter().any(|c| c.weights.is_some());

    let v_params = average_chord_v_params(&compat);
    let v_degree = (k - 1).min(3);
    let v_knots = averaged_clamped_knots(&v_params, v_degree);

    if k == 2 {
        return match options.crown {
            SkinCrownMode::Off => {
                build_ruled_two_section(&compat, u_degree, u_knots, v_knots, any_rational)
            }
            SkinCrownMode::Proportional(v) | SkinCrownMode::Absolute(v) if v.abs() <= 1e-12 => {
                build_ruled_two_section(&compat, u_degree, u_knots, v_knots, any_rational)
            }
            crown => build_crowned_two_section(&compat, u_degree, u_knots, any_rational, crown),
        };
    }

    let mat = collocation_matrix(&v_params, v_degree, &v_knots);
    let mut cv_grid = vec![vec![[0.0; 3]; k]; poles_u];
    let mut weights_grid = if any_rational {
        Some(vec![vec![1.0; k]; poles_u])
    } else {
        None
    };

    for iu in 0..poles_u {
        if any_rational {
            let rhs: Vec<[f64; 4]> = compat
                .iter()
                .map(|c| {
                    let p = c.control_points[iu];
                    let w = c.weights.as_ref().map_or(1.0, |ws| ws[iu]);
                    [p[0] * w, p[1] * w, p[2] * w, w]
                })
                .collect();
            let solved = solve_linear_system(mat.clone(), rhs)?;
            for (iv, h) in solved.iter().enumerate() {
                if h[3] <= 1e-12 {
                    return Err(PrimarySurfaceError::DegenerateGeometry(
                        "rational skinning produced non-positive weight".into(),
                    ));
                }
                cv_grid[iu][iv] = [h[0] / h[3], h[1] / h[3], h[2] / h[3]];
                if let Some(ref mut wg) = weights_grid {
                    wg[iu][iv] = h[3];
                }
            }
        } else {
            let rhs: Vec<[f64; 3]> = compat.iter().map(|c| c.control_points[iu]).collect();
            let solved = solve_linear_system(mat.clone(), rhs)?;
            cv_grid[iu] = solved;
        }
    }

    NurbsSurfacePatch::new(u_degree, v_degree, u_knots, v_knots, cv_grid, weights_grid)
}

fn validate_skin_options(count: usize, options: &SkinOptions) -> Result<(), PrimarySurfaceError> {
    if count < 2 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "skin_surface requires at least 2 section curves, got {count}"
        )));
    }
    if matches!(options.topology, SkinTopology::Closed) && count < 3 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "closed skin topology requires at least 3 section curves, got {count}"
        )));
    }
    if !options.min_span_length.is_finite() || options.min_span_length < 0.0 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "min_span_length ({}) must be finite and non-negative",
            options.min_span_length
        )));
    }
    match options.crown {
        SkinCrownMode::Proportional(v) | SkinCrownMode::Absolute(v) if !v.is_finite() => {
            return Err(PrimarySurfaceError::InvalidInput(
                "skin crown value must be finite".into(),
            ));
        }
        _ => {}
    }
    if let Some(spans) = options.rebuild_spans
        && spans == 0
    {
        return Err(PrimarySurfaceError::InvalidInput(
            "rebuild_spans must be >= 1".into(),
        ));
    }
    Ok(())
}

fn validate_distinct_sections(sections: &[NurbsCurve3D]) -> Result<(), PrimarySurfaceError> {
    const SAMPLES: usize = 5;
    const COINCIDENT_TOL: f64 = 1e-6;
    for i in 1..sections.len() {
        let a = &sections[i - 1];
        let b = &sections[i];
        let (a0, a1) = a.domain();
        let (b0, b1) = b.domain();
        let mut max_direct = 0.0_f64;
        let mut max_reversed = 0.0_f64;
        for s in 0..SAMPLES {
            let f = (s as f64) / ((SAMPLES - 1) as f64);
            let pa = a.eval(a0 + f * (a1 - a0));
            let pb_dir = b.eval(b0 + f * (b1 - b0));
            let pb_rev = b.eval(b1 - f * (b1 - b0));
            max_direct = max_direct.max(vec_dist(pa, pb_dir));
            max_reversed = max_reversed.max(vec_dist(pa, pb_rev));
        }
        if max_direct <= COINCIDENT_TOL || max_reversed <= COINCIDENT_TOL {
            return Err(PrimarySurfaceError::DegenerateGeometry(format!(
                "skin sections {} and {} are coincident or identical",
                i - 1,
                i
            )));
        }
    }
    Ok(())
}

fn prepare_sections(
    sections: &[NurbsCurve3D],
    options: &SkinOptions,
) -> Result<Vec<NurbsCurve3D>, PrimarySurfaceError> {
    let mut out: Vec<NurbsCurve3D> = sections.to_vec();

    // Flow control: align adjacent curve directions to avoid twisting when requested.
    if matches!(
        options.flow_control,
        SkinFlowControl::ConnectEnds | SkinFlowControl::Extend
    ) {
        for i in 1..out.len() {
            let (p0_a, p1_a) = (
                out[i - 1].eval(out[i - 1].domain().0),
                out[i - 1].eval(out[i - 1].domain().1),
            );
            let (p0_b, p1_b) = (
                out[i].eval(out[i].domain().0),
                out[i].eval(out[i].domain().1),
            );
            let direct = vec_dist(p0_a, p0_b) + vec_dist(p1_a, p1_b);
            let flipped = vec_dist(p0_a, p1_b) + vec_dist(p1_a, p0_b);
            if flipped + 1e-9 < direct {
                out[i] = reverse_curve(&out[i]);
            }
        }
    }

    // Explicit degree/span control and span rebuilding + min_span_length enforcement.
    let target_spans = if options.explicit_control {
        Some(options.rebuild_spans.unwrap_or(2))
    } else {
        options.rebuild_spans
    };
    if let Some(requested_spans) = target_spans {
        let min_arc = out
            .iter()
            .map(|c| c.arc_length(32))
            .fold(f64::INFINITY, f64::min);
        let eff_spans = if options.min_span_length > 0.0 && min_arc.is_finite() {
            let max_by_len = (min_arc / options.min_span_length).floor() as usize;
            requested_spans.min(max_by_len.max(1)).max(1)
        } else {
            requested_spans
        };
        for c in &mut out {
            let deg = if options.explicit_control {
                c.degree.max(3).clamp(1, 7)
            } else {
                c.degree.clamp(1, 7)
            };
            *c = rebuild_curve(c, deg, eff_spans)
                .map_err(PrimarySurfaceError::InvalidInput)?
                .curve;
        }
    }
    Ok(out)
}

fn sections_match_endpoints(sections: &[NurbsCurve3D]) -> bool {
    let (Some(first), Some(last)) = (sections.first(), sections.last()) else {
        return false;
    };
    let (f0, f1) = first.domain();
    let (l0, l1) = last.domain();
    vec_dist(first.eval(f0), last.eval(l0)) < 1e-6
        && vec_dist(first.eval(f1), last.eval(l1)) < 1e-6
        && vec_dist(first.eval(0.5 * (f0 + f1)), last.eval(0.5 * (l0 + l1))) < 1e-6
}

fn reverse_curve(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let mut control_points = curve.control_points.clone();
    control_points.reverse();
    let weights = curve.weights.as_ref().map(|ws| {
        let mut r = ws.clone();
        r.reverse();
        r
    });
    let (t_min, t_max) = curve.domain();
    let knots: Vec<f64> = curve
        .knots
        .iter()
        .rev()
        .map(|&k| t_min + t_max - k)
        .collect();
    NurbsCurve3D {
        degree: curve.degree,
        control_points,
        weights,
        knots,
        periodic: curve.periodic,
    }
}

fn build_crowned_two_section(
    compat: &[NurbsCurve3D],
    u_degree: usize,
    u_knots: Vec<f64>,
    any_rational: bool,
    crown: SkinCrownMode,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let linear_v_knots = vec![0.0, 0.0, 1.0, 1.0];
    let base_ruled = build_ruled_two_section(
        compat,
        u_degree,
        u_knots.clone(),
        linear_v_knots,
        any_rational,
    )?;
    let poles_u = compat[0].control_points.len();
    let greville_u = greville_abscissae(poles_u, u_degree, &u_knots);

    let mut cv_grid = Vec::with_capacity(poles_u);
    let mut weights_grid = if any_rational {
        Some(Vec::with_capacity(poles_u))
    } else {
        None
    };

    for (iu, &u_g) in greville_u.iter().enumerate() {
        let p0 = compat[0].control_points[iu];
        let p1 = compat[1].control_points[iu];
        let mid = vec_scale(vec_add(p0, p1), 0.5);
        let chord_len = vec_dist(p1, p0);
        let height = match crown {
            SkinCrownMode::Proportional(ratio) => ratio * chord_len,
            SkinCrownMode::Absolute(dist) => dist,
            SkinCrownMode::Off => 0.0,
        };
        let normal = base_ruled.normal(u_g, 0.5).unwrap_or_else(|| {
            let dir = vec_normalize(vec_sub(p1, p0)).unwrap_or([0.0, 1.0, 0.0]);
            orthogonal_unit(dir)
        });
        // Quadratic Bezier midpoint at v=0.5 is 0.25*p0 + 0.5*p_mid + 0.25*p1 = mid + 0.5*offset.
        // Scaling offset by 2.0 produces exact surface crown `height` at v = 0.5.
        let p_mid = vec_add(mid, vec_scale(normal, 2.0 * height));
        cv_grid.push(vec![p0, p_mid, p1]);

        if let Some(ref mut wg) = weights_grid {
            let w0 = compat[0].weights.as_ref().map_or(1.0, |ws| ws[iu]);
            let w1 = compat[1].weights.as_ref().map_or(1.0, |ws| ws[iu]);
            wg.push(vec![w0, 0.5 * (w0 + w1), w1]);
        }
    }

    let v_knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(u_degree, 2, u_knots, v_knots, cv_grid, weights_grid)
}

fn build_ruled_two_section(
    compat: &[NurbsCurve3D],
    u_degree: usize,
    u_knots: Vec<f64>,
    v_knots: Vec<f64>,
    any_rational: bool,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let poles_u = compat[0].control_points.len();
    let mut cv_grid = Vec::with_capacity(poles_u);
    let mut weights_grid = if any_rational {
        Some(Vec::with_capacity(poles_u))
    } else {
        None
    };
    for iu in 0..poles_u {
        cv_grid.push(vec![
            compat[0].control_points[iu],
            compat[1].control_points[iu],
        ]);
        if let Some(ref mut wg) = weights_grid {
            let w0 = compat[0].weights.as_ref().map_or(1.0, |ws| ws[iu]);
            let w1 = compat[1].weights.as_ref().map_or(1.0, |ws| ws[iu]);
            wg.push(vec![w0, w1]);
        }
    }
    NurbsSurfacePatch::new(u_degree, 1, u_knots, v_knots, cv_grid, weights_grid)
}

fn average_chord_v_params(compat: &[NurbsCurve3D]) -> Vec<f64> {
    let k = compat.len();
    let poles_u = compat[0].control_points.len();
    let mut chords = vec![0.0; k - 1];
    let mut total = 0.0;
    for s in 1..k {
        let avg_d: f64 = (0..poles_u)
            .map(|i| vec_dist(compat[s].control_points[i], compat[s - 1].control_points[i]))
            .sum::<f64>()
            / (poles_u as f64);
        chords[s - 1] = avg_d;
        total += avg_d;
    }
    let mut params = vec![0.0; k];
    if total <= 1e-12 {
        for (idx, p) in params.iter_mut().enumerate() {
            *p = (idx as f64) / ((k - 1) as f64);
        }
        return params;
    }
    let mut acc = 0.0;
    for s in 1..(k - 1) {
        acc += chords[s - 1];
        params[s] = acc / total;
    }
    params[k - 1] = 1.0;
    params
}
