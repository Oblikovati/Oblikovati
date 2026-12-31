// SPDX-License-Identifier: GPL-2.0-only
//! Explicit NURBS surface, 3D curve, and 2D pcurve builders for Martensite B-Rep (ADR-0044, #4246).

use crate::feature::non_parametric_base::{
    BsplineCurve2dModel, BsplineCurveModel, BsplineSurfaceModel,
};
use crate::kernel::checked_shape::kernel_parallel_enabled;
use martensite_tkbrep::topods::{Edge, Shape, Wire};
use martensite_tkernel::{
    ncollection::{Array1, Array2},
    standard::Handle,
};
use martensite_tkg2d::geom2d::{Geom2dBSplineCurve, Geom2dCurve};
use martensite_tkg3d::geom::{GeomBSplineCurve, GeomBSplineSurface, GeomCurve, GeomSurface};
use martensite_tkmath::gp::{Point2, Point3};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeFace},
    brep_check::BRepCheckAnalyzer,
    brep_lib::build_curves3d_default,
};

const KNOT_MERGE_TOL: f64 = 1e-12;
const NATURAL_FACE_TOL: f64 = 1e-6;

/// Compress an expanded flat knot vector into Martensite `(unique_knots, multiplicities)`.
/// Example: `compress_expanded_knots(&[0.0, 0.0, 1.0, 1.0], 1, 2, false)?`.
pub(crate) fn compress_expanded_knots(
    knots: &[f64],
    degree: i32,
    pole_count: usize,
    periodic: bool,
    label: &str,
) -> Result<(Vec<f64>, Vec<i32>), String> {
    validate_knot_order(knots, degree, label)?;
    let (unique, mults) = dedup_knots(knots);
    if unique.len() < 2 {
        return Err(format!("{label}: expected at least 2 distinct knots"));
    }
    let meta = (degree as usize, pole_count, periodic);
    validate_knot_counts(knots.len(), &mults, meta, label)?;
    Ok((unique, mults))
}

fn validate_knot_order(knots: &[f64], degree: i32, label: &str) -> Result<(), String> {
    if degree < 1 {
        return Err(format!("{label}: degree {degree} must be >= 1"));
    }
    if knots.is_empty() || knots.iter().any(|k| !k.is_finite()) {
        return Err(format!("{label}: knots must be non-empty finite values"));
    }
    for pair in knots.windows(2) {
        if pair[1] < pair[0] - KNOT_MERGE_TOL {
            return Err(format!(
                "{label}: knots must be non-decreasing ({} followed by {})",
                pair[0], pair[1]
            ));
        }
    }
    Ok(())
}

fn dedup_knots(knots: &[f64]) -> (Vec<f64>, Vec<i32>) {
    let mut unique: Vec<f64> = Vec::new();
    let mut mults = Vec::new();
    for &k in knots {
        if let Some(&last) = unique.last()
            && (k - last).abs() <= KNOT_MERGE_TOL
        {
            if let Some(m) = mults.last_mut() {
                *m += 1;
            }
        } else {
            unique.push(k);
            mults.push(1i32);
        }
    }
    (unique, mults)
}

fn validate_knot_counts(
    knot_len: usize,
    mults: &[i32],
    (degree, pole_count, periodic): (usize, usize, bool),
    label: &str,
) -> Result<(), String> {
    if periodic {
        return validate_periodic_knots(mults, pole_count, label);
    }
    validate_non_periodic_knots(knot_len, degree, pole_count, label)
}

fn validate_non_periodic_knots(
    knot_len: usize,
    degree: usize,
    pole_count: usize,
    label: &str,
) -> Result<(), String> {
    if pole_count < degree + 1 {
        let min = degree + 1;
        return Err(format!(
            "{label}: pole count {pole_count} must be >= degree + 1 ({min})"
        ));
    }
    let expected = pole_count + degree + 1;
    if knot_len != expected {
        return Err(format!(
            "{label}: expected {expected} expanded knots (poles + degree + 1), got {knot_len}"
        ));
    }
    Ok(())
}

fn validate_periodic_knots(mults: &[i32], pole_count: usize, label: &str) -> Result<(), String> {
    let interior_sum: usize = mults[..mults.len() - 1].iter().map(|&m| m as usize).sum();
    if interior_sum != pole_count {
        return Err(format!(
            "{label}: periodic knot multiplicity sum {interior_sum} must equal pole count {pole_count}"
        ));
    }
    if mults[0] != *mults.last().unwrap_or(&0) {
        return Err(format!(
            "{label}: periodic end knot multiplicities ({}, {}) must match",
            mults[0],
            mults[mults.len() - 1]
        ));
    }
    Ok(())
}

/// Validate a 3D NURBS curve recipe without constructing kernel geometry.
pub(crate) fn validate_bspline_curve(def: &BsplineCurveModel, label: &str) -> Result<(), String> {
    if def.poles.len() < 2 {
        return Err(format!("{label}: expected at least 2 poles"));
    }
    if def
        .poles
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return Err(format!("{label}: all poles must have finite coordinates"));
    }
    validate_weights(def.weights.as_deref(), def.poles.len(), label)?;
    let _ = compress_expanded_knots(&def.knots, def.degree, def.poles.len(), def.periodic, label)?;
    Ok(())
}

/// Validate a 2D NURBS pcurve recipe without constructing kernel geometry.
pub(crate) fn validate_bspline_curve2d(
    def: &BsplineCurve2dModel,
    label: &str,
) -> Result<(), String> {
    if def.poles.len() < 2 {
        return Err(format!("{label}: expected at least 2 poles"));
    }
    if def
        .poles
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite())
    {
        return Err(format!(
            "{label}: all 2D poles must have finite coordinates"
        ));
    }
    validate_weights(def.weights.as_deref(), def.poles.len(), label)?;
    let _ = compress_expanded_knots(&def.knots, def.degree, def.poles.len(), def.periodic, label)?;
    Ok(())
}

/// Validate a NURBS surface recipe without constructing kernel geometry.
pub(crate) fn validate_bspline_surface(
    def: &BsplineSurfaceModel,
    label: &str,
) -> Result<(), String> {
    let expected = validate_surface_poles(def, label)?;
    validate_weights(def.weights.as_deref(), expected, label)?;
    let _ = compress_surface_knots(def, label)?;
    Ok(())
}

type SurfaceKnots = ((Vec<f64>, Vec<i32>), (Vec<f64>, Vec<i32>));

fn compress_surface_knots(def: &BsplineSurfaceModel, label: &str) -> Result<SurfaceKnots, String> {
    let u = compress_expanded_knots(
        &def.knots_u,
        def.degree_u,
        def.poles_u as usize,
        def.periodic_u,
        &format!("{label}.knotsU"),
    )?;
    let v = compress_expanded_knots(
        &def.knots_v,
        def.degree_v,
        def.poles_v as usize,
        def.periodic_v,
        &format!("{label}.knotsV"),
    )?;
    Ok((u, v))
}

fn validate_surface_poles(def: &BsplineSurfaceModel, label: &str) -> Result<usize, String> {
    let expected = validate_surface_pole_counts(def, label)?;
    let all_finite = def
        .poles
        .iter()
        .all(|p| p.x.is_finite() && p.y.is_finite() && p.z.is_finite());
    if !all_finite {
        return Err(format!("{label}: all poles must have finite coordinates"));
    }
    Ok(expected)
}

fn validate_surface_pole_counts(def: &BsplineSurfaceModel, label: &str) -> Result<usize, String> {
    if def.poles_u < 2 || def.poles_v < 2 {
        return Err(format!(
            "{label}: polesU ({}) and polesV ({}) must be >= 2",
            def.poles_u, def.poles_v
        ));
    }
    let expected = (def.poles_u as usize).saturating_mul(def.poles_v as usize);
    if def.poles.len() != expected {
        let got = def.poles.len();
        return Err(format!(
            "{label}: expected {expected} poles (polesU * polesV), got {got}"
        ));
    }
    Ok(expected)
}

fn validate_weights(
    weights: Option<&[f64]>,
    expected_len: usize,
    label: &str,
) -> Result<(), String> {
    let Some(w) = weights else {
        return Ok(());
    };
    if w.len() != expected_len {
        return Err(format!(
            "{label}: expected {expected_len} weights, got {}",
            w.len()
        ));
    }
    if w.iter().any(|v| !v.is_finite() || *v <= 0.0) {
        return Err(format!("{label}: all weights must be finite and positive"));
    }
    Ok(())
}

/// Construct a Martensite `GeomBSplineSurface` handle from an explicit NURBS recipe.
pub(crate) fn build_bspline_surface(
    def: &BsplineSurfaceModel,
) -> Result<Handle<dyn GeomSurface>, String> {
    validate_bspline_surface(def, "bspline surface")?;
    let ((uk, um), (vk, vm)) = compress_surface_knots(def, "bspline surface")?;
    let poles = build_pole_grid(def)?;
    let surface = build_native_bspline_surface(def, &poles, (&uk, &um), (&vk, &vm))?;
    Ok(Handle::new(surface).cast())
}

fn build_pole_grid(def: &BsplineSurfaceModel) -> Result<Array2<'static, Point3>, String> {
    let mut poles: Array2<'static, Point3> =
        Array2::with_bounds(1, def.poles_u, 1, def.poles_v).map_err(|c| c.to_string())?;
    let pv = def.poles_v as usize;
    for iu in 0..def.poles_u as usize {
        for iv in 0..pv {
            let p = def.poles[iu * pv + iv];
            poles
                .set_value((iu + 1) as i32, (iv + 1) as i32, Point3::new(p.x, p.y, p.z))
                .map_err(|c| c.to_string())?;
        }
    }
    Ok(poles)
}

fn build_weight_grid(def: &BsplineSurfaceModel, w: &[f64]) -> Result<Array2<'static, f64>, String> {
    let mut weights: Array2<'static, f64> =
        Array2::with_bounds(1, def.poles_u, 1, def.poles_v).map_err(|c| c.to_string())?;
    let pv = def.poles_v as usize;
    for iu in 0..def.poles_u as usize {
        for iv in 0..pv {
            weights
                .set_value((iu + 1) as i32, (iv + 1) as i32, w[iu * pv + iv])
                .map_err(|c| c.to_string())?;
        }
    }
    Ok(weights)
}

fn build_native_bspline_surface(
    def: &BsplineSurfaceModel,
    poles: &Array2<'static, Point3>,
    (uk, um): (&[f64], &[i32]),
    (vk, vm): (&[f64], &[i32]),
) -> Result<GeomBSplineSurface, String> {
    let (uk_a, um_a) = (Array1::from_shared(uk, 1), Array1::from_shared(um, 1));
    let (vk_a, vm_a) = (Array1::from_shared(vk, 1), Array1::from_shared(vm, 1));
    let deg = (def.degree_u, def.degree_v);
    let per = (def.periodic_u, def.periodic_v);
    let res = match &def.weights {
        None => GeomBSplineSurface::new(poles, (&uk_a, &um_a), (&vk_a, &vm_a), deg, per),
        Some(w) => {
            let wts = build_weight_grid(def, w)?;
            GeomBSplineSurface::with_weights(poles, &wts, (&uk_a, &um_a), (&vk_a, &vm_a), deg, per)
        }
    };
    res.map_err(|cause| format!("bspline surface construction: {cause}"))
}

/// Construct a Martensite `GeomBSplineCurve` handle from an explicit 3D NURBS recipe.
pub(crate) fn build_bspline_curve(
    def: &BsplineCurveModel,
) -> Result<Handle<dyn GeomCurve>, String> {
    validate_bspline_curve(def, "bspline curve")?;
    let (knots, mults) = compress_expanded_knots(
        &def.knots,
        def.degree,
        def.poles.len(),
        def.periodic,
        "bspline curve knots",
    )?;
    let pts: Vec<Point3> = def
        .poles
        .iter()
        .map(|p| Point3::new(p.x, p.y, p.z))
        .collect();
    let curve = make_bspline_curve_3d(&pts, &knots, &mults, def)?;
    Ok(Handle::new(curve).cast())
}

fn make_bspline_curve_3d(
    pts: &[Point3],
    knots: &[f64],
    mults: &[i32],
    def: &BsplineCurveModel,
) -> Result<GeomBSplineCurve, String> {
    let p = Array1::from_shared(pts, 1);
    let k = Array1::from_shared(knots, 1);
    let m = Array1::from_shared(mults, 1);
    let (deg, per) = (def.degree, def.periodic);
    let res = match &def.weights {
        None => GeomBSplineCurve::new(&p, &k, &m, deg, per),
        Some(w) => GeomBSplineCurve::with_weights(&p, &Array1::from_shared(w, 1), &k, &m, deg, per),
    };
    res.map_err(|cause| format!("bspline curve construction: {cause}"))
}

/// Construct a Martensite `Geom2dBSplineCurve` handle from an explicit 2D UV pcurve recipe.
pub(crate) fn build_bspline_curve2d(
    def: &BsplineCurve2dModel,
) -> Result<Handle<dyn Geom2dCurve>, String> {
    validate_bspline_curve2d(def, "bspline pcurve")?;
    let (knots, mults) = compress_expanded_knots(
        &def.knots,
        def.degree,
        def.poles.len(),
        def.periodic,
        "bspline pcurve knots",
    )?;
    let pts: Vec<Point2> = def.poles.iter().map(|p| Point2::new(p.x, p.y)).collect();
    let curve = make_bspline_curve_2d(&pts, &knots, &mults, def)?;
    Ok(Handle::new(curve).cast())
}

fn make_bspline_curve_2d(
    pts: &[Point2],
    knots: &[f64],
    mults: &[i32],
    def: &BsplineCurve2dModel,
) -> Result<Geom2dBSplineCurve, String> {
    let p = Array1::from_shared(pts, 1);
    let k = Array1::from_shared(knots, 1);
    let m = Array1::from_shared(mults, 1);
    let (deg, per) = (def.degree, def.periodic);
    let res = match &def.weights {
        None => Geom2dBSplineCurve::new(&p, &k, &m, deg, per),
        Some(w) => {
            Geom2dBSplineCurve::with_weights(&p, &Array1::from_shared(w, 1), &k, &m, deg, per)
        }
    };
    res.map_err(|cause| format!("bspline pcurve construction: {cause}"))
}

/// Wrap a 3D NURBS curve into a topological `Edge` and certify it.
pub(crate) fn build_nurbs_edge(def: &BsplineCurveModel) -> Result<Edge, String> {
    let curve = build_bspline_curve(def)?;
    let edge = BRepBuilderAPIMakeEdge::from_curve(&curve)
        .map_err(|cause| format!("bspline edge: {cause}"))?
        .edge()
        .map_err(|cause| format!("bspline edge: {cause}"))?;
    certify_shape(&Shape::from(edge.clone()), "bspline edge")?;
    Ok(edge)
}

/// Wrap a 2D UV pcurve on a surface into a topological `Edge` with its 3D curve built.
pub(crate) fn build_pcurve_edge(
    pcurve: &BsplineCurve2dModel,
    surface: &Handle<dyn GeomSurface>,
) -> Result<Edge, String> {
    let c2d = build_bspline_curve2d(pcurve)?;
    let edge = BRepBuilderAPIMakeEdge::from_pcurve(&c2d, surface)
        .map_err(|cause| format!("bspline pcurve edge: {cause}"))?
        .edge()
        .map_err(|cause| format!("bspline pcurve edge: {cause}"))?;
    build_curves3d_default(&Shape::from(edge.clone()))
        .map_err(|cause| format!("bspline pcurve build_curves3d: {cause}"))?;
    Ok(edge)
}

/// Build an untrimmed natural-domain face on a NURBS surface.
pub(crate) fn make_untrimmed_nurbs_face(
    surface: &Handle<dyn GeomSurface>,
) -> Result<BRepBuilderAPIMakeFace, String> {
    BRepBuilderAPIMakeFace::from_surface(surface, NATURAL_FACE_TOL)
        .map_err(|cause| format!("bspline untrimmed face: {cause}"))
}

/// Build a trimmed face on a NURBS surface from an outer boundary wire.
pub(crate) fn make_trimmed_nurbs_face(
    surface: &Handle<dyn GeomSurface>,
    outer: &Wire,
) -> Result<BRepBuilderAPIMakeFace, String> {
    BRepBuilderAPIMakeFace::from_surface_wire(surface, outer, true)
        .map_err(|cause| format!("bspline trimmed face: {cause}"))
}

/// Certify a constructed B-Rep shape with `BRepCheckAnalyzer`.
pub(crate) fn certify_shape(shape: &Shape, label: &str) -> Result<(), String> {
    let valid = BRepCheckAnalyzer::new(shape, true, kernel_parallel_enabled(), false)
        .map_err(|cause| format!("{label}: BRepCheckAnalyzer error: {cause}"))?
        .is_valid()
        .map_err(|cause| format!("{label}: BRepCheckAnalyzer is_valid error: {cause}"))?;
    if !valid {
        return Err(format!(
            "{label}: BRepCheckAnalyzer reported invalid topology"
        ));
    }
    Ok(())
}
