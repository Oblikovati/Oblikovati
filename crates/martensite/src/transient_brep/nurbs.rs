// SPDX-License-Identifier: GPL-2.0-only
//! Explicit NURBS surface, 3D curve, and 2D pcurve builders for Martensite B-Rep (ADR-0044, #4246).

use martensite_tkbrep::topods::{Edge, Face, Shape, Wire};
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
use oblikovati_model::feature::non_parametric_base::{
    BsplineCurve2dModel, BsplineCurveModel, BsplineSurfaceModel,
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
    let mut unique: Vec<f64> = Vec::new();
    let mut mults: Vec<i32> = Vec::new();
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
    if unique.len() < 2 {
        return Err(format!("{label}: expected at least 2 distinct knots"));
    }
    let degree_usize = degree as usize;
    if periodic {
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
    } else {
        if pole_count < degree_usize + 1 {
            return Err(format!(
                "{label}: pole count {pole_count} must be >= degree + 1 ({})",
                degree_usize + 1
            ));
        }
        let expected = pole_count + degree_usize + 1;
        if knots.len() != expected {
            return Err(format!(
                "{label}: expected {expected} expanded knots (poles + degree + 1), got {}",
                knots.len()
            ));
        }
    }
    Ok((unique, mults))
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
    if def.poles_u < 2 || def.poles_v < 2 {
        return Err(format!(
            "{label}: polesU ({}) and polesV ({}) must be >= 2",
            def.poles_u, def.poles_v
        ));
    }
    let expected_poles = (def.poles_u as usize).saturating_mul(def.poles_v as usize);
    if def.poles.len() != expected_poles {
        return Err(format!(
            "{label}: expected {expected_poles} poles (polesU * polesV), got {}",
            def.poles.len()
        ));
    }
    if def
        .poles
        .iter()
        .any(|p| !p.x.is_finite() || !p.y.is_finite() || !p.z.is_finite())
    {
        return Err(format!("{label}: all poles must have finite coordinates"));
    }
    validate_weights(def.weights.as_deref(), expected_poles, label)?;
    let _ = compress_expanded_knots(
        &def.knots_u,
        def.degree_u,
        def.poles_u as usize,
        def.periodic_u,
        &format!("{label}.knotsU"),
    )?;
    let _ = compress_expanded_knots(
        &def.knots_v,
        def.degree_v,
        def.poles_v as usize,
        def.periodic_v,
        &format!("{label}.knotsV"),
    )?;
    Ok(())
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
    let (uk, um) = compress_expanded_knots(
        &def.knots_u,
        def.degree_u,
        def.poles_u as usize,
        def.periodic_u,
        "bspline surface knotsU",
    )?;
    let (vk, vm) = compress_expanded_knots(
        &def.knots_v,
        def.degree_v,
        def.poles_v as usize,
        def.periodic_v,
        "bspline surface knotsV",
    )?;
    let mut poles: Array2<'static, Point3> =
        Array2::with_bounds(1, def.poles_u, 1, def.poles_v).map_err(|cause| cause.to_string())?;
    let pv = def.poles_v as usize;
    for iu in 0..def.poles_u as usize {
        for iv in 0..pv {
            let p = def.poles[iu * pv + iv];
            poles
                .set_value((iu + 1) as i32, (iv + 1) as i32, Point3::new(p.x, p.y, p.z))
                .map_err(|cause| cause.to_string())?;
        }
    }
    let uk_arr = Array1::from_shared(&uk, 1);
    let um_arr = Array1::from_shared(&um, 1);
    let vk_arr = Array1::from_shared(&vk, 1);
    let vm_arr = Array1::from_shared(&vm, 1);
    let surface = match &def.weights {
        None => GeomBSplineSurface::new(
            &poles,
            (&uk_arr, &um_arr),
            (&vk_arr, &vm_arr),
            (def.degree_u, def.degree_v),
            (def.periodic_u, def.periodic_v),
        ),
        Some(w) => {
            let mut weights: Array2<'static, f64> =
                Array2::with_bounds(1, def.poles_u, 1, def.poles_v)
                    .map_err(|cause| cause.to_string())?;
            for iu in 0..def.poles_u as usize {
                for iv in 0..pv {
                    weights
                        .set_value((iu + 1) as i32, (iv + 1) as i32, w[iu * pv + iv])
                        .map_err(|cause| cause.to_string())?;
                }
            }
            GeomBSplineSurface::with_weights(
                &poles,
                &weights,
                (&uk_arr, &um_arr),
                (&vk_arr, &vm_arr),
                (def.degree_u, def.degree_v),
                (def.periodic_u, def.periodic_v),
            )
        }
    }
    .map_err(|cause| format!("bspline surface construction: {cause}"))?;
    Ok(Handle::new(surface).cast())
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
    let poles = Array1::from_shared(&pts, 1);
    let knots_arr = Array1::from_shared(&knots, 1);
    let mults_arr = Array1::from_shared(&mults, 1);
    let curve = match &def.weights {
        None => GeomBSplineCurve::new(&poles, &knots_arr, &mults_arr, def.degree, def.periodic),
        Some(w) => GeomBSplineCurve::with_weights(
            &poles,
            &Array1::from_shared(w, 1),
            &knots_arr,
            &mults_arr,
            def.degree,
            def.periodic,
        ),
    }
    .map_err(|cause| format!("bspline curve construction: {cause}"))?;
    Ok(Handle::new(curve).cast())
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
    let poles = Array1::from_shared(&pts, 1);
    let knots_arr = Array1::from_shared(&knots, 1);
    let mults_arr = Array1::from_shared(&mults, 1);
    let curve = match &def.weights {
        None => Geom2dBSplineCurve::new(&poles, &knots_arr, &mults_arr, def.degree, def.periodic),
        Some(w) => Geom2dBSplineCurve::with_weights(
            &poles,
            &Array1::from_shared(w, 1),
            &knots_arr,
            &mults_arr,
            def.degree,
            def.periodic,
        ),
    }
    .map_err(|cause| format!("bspline pcurve construction: {cause}"))?;
    Ok(Handle::new(curve).cast())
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
    let valid = BRepCheckAnalyzer::new(shape, true, false, false)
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

/// Certify a constructed face with `BRepCheckAnalyzer`.
pub(crate) fn certify_face(face: &Face, label: &str) -> Result<(), String> {
    certify_shape(&Shape::from(face.clone()), label)
}
