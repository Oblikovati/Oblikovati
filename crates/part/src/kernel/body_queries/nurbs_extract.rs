// SPDX-License-Identifier: GPL-2.0-only
//! NURBS curve, 2D pcurve, and surface extraction + analytic-to-NURBS promotion (ADR-0044, G1).

use crate::feature::non_parametric_base::{
    BsplineCurve2dModel, BsplineCurveModel, BsplinePoint2, BsplinePoint3, BsplineSurfaceModel,
};
use martensite_tkbrep::{
    brep::BRepTool,
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{Edge, Face},
};
use martensite_tkernel::standard::{Failure, Handle};
use martensite_tkg2d::geom2d::{Geom2dBSplineCurve, Geom2dCurve, Geom2dTrimmedCurve};
use martensite_tkg3d::{
    adaptor3d::{Adaptor3dCurve, Adaptor3dSurface},
    geom::{
        GeomBSplineCurve, GeomBSplineSurface, GeomCurve, GeomRectangularTrimmedSurface,
        GeomSurface, GeomTrimmedCurve,
    },
};
use martensite_tkgeombase::{geom_convert, geom2d_convert};
use martensite_tkmath::{
    convert::ParameterisationType,
    geom_abs::{CurveType, SurfaceType},
};

/// Convert a Martensite `GeomBSplineCurve` into an ADR-0044 `BsplineCurveModel` (cm).
pub(crate) fn bspline_curve_to_model(
    curve: &GeomBSplineCurve,
) -> Result<BsplineCurveModel, String> {
    let poles = collect_curve_poles(curve)?;
    let weights = collect_curve_weights(curve)?;
    let knots = expanded_knots(curve.nb_knots(), |i| {
        Ok((curve.knot(i)?, curve.multiplicity(i)?))
    })?;
    Ok(BsplineCurveModel {
        degree: curve.degree(),
        poles,
        weights,
        knots,
        periodic: curve.is_periodic(),
    })
}

fn collect_curve_poles(curve: &GeomBSplineCurve) -> Result<Vec<BsplinePoint3>, String> {
    (1..=curve.nb_poles())
        .map(|i| {
            let p = curve.pole(i).map_err(|c| c.to_string())?;
            Ok(BsplinePoint3 {
                x: p.x(),
                y: p.y(),
                z: p.z(),
            })
        })
        .collect()
}

fn collect_curve_weights(curve: &GeomBSplineCurve) -> Result<Option<Vec<f64>>, String> {
    if !curve.is_rational() {
        return Ok(None);
    }
    (1..=curve.nb_poles())
        .map(|i| curve.weight(i).map_err(|c| c.to_string()))
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

fn pt3(p: martensite_tkmath::gp::Point3) -> BsplinePoint3 {
    BsplinePoint3 {
        x: p.x(),
        y: p.y(),
        z: p.z(),
    }
}

/// Convert a Martensite `Geom2dBSplineCurve` into an ADR-0044 `BsplineCurve2dModel`.
pub(crate) fn bspline_curve2d_to_model(
    curve: &Geom2dBSplineCurve,
) -> Result<BsplineCurve2dModel, String> {
    let poles = collect_curve2d_poles(curve)?;
    let weights = collect_curve2d_weights(curve)?;
    let knots = expanded_knots(curve.nb_knots(), |i| {
        Ok((curve.knot(i)?, curve.multiplicity(i)?))
    })?;
    Ok(BsplineCurve2dModel {
        degree: curve.degree(),
        poles,
        weights,
        knots,
        periodic: curve.is_periodic(),
    })
}

fn collect_curve2d_poles(curve: &Geom2dBSplineCurve) -> Result<Vec<BsplinePoint2>, String> {
    (1..=curve.nb_poles())
        .map(|i| {
            let p = curve.pole(i).map_err(|c| c.to_string())?;
            Ok(BsplinePoint2 { x: p.x(), y: p.y() })
        })
        .collect()
}

fn collect_curve2d_weights(curve: &Geom2dBSplineCurve) -> Result<Option<Vec<f64>>, String> {
    if !curve.is_rational() {
        return Ok(None);
    }
    (1..=curve.nb_poles())
        .map(|i| curve.weight(i).map_err(|c| c.to_string()))
        .collect::<Result<Vec<_>, _>>()
        .map(Some)
}

/// Convert a Martensite `GeomBSplineSurface` into an ADR-0044 `BsplineSurfaceModel` (cm).
pub(crate) fn bspline_surface_to_model(
    surf: &GeomBSplineSurface,
) -> Result<BsplineSurfaceModel, String> {
    let (poles, weights) = collect_surface_poles_and_weights(surf)?;
    let (knots_u, knots_v) = collect_surface_knots(surf)?;
    Ok(BsplineSurfaceModel {
        degree_u: surf.u_degree(),
        degree_v: surf.v_degree(),
        poles_u: surf.nb_u_poles(),
        poles_v: surf.nb_v_poles(),
        poles,
        weights,
        knots_u,
        knots_v,
        periodic_u: surf.is_u_periodic(),
        periodic_v: surf.is_v_periodic(),
    })
}

fn collect_surface_knots(surf: &GeomBSplineSurface) -> Result<(Vec<f64>, Vec<f64>), String> {
    let ku = expanded_knots(surf.nb_u_knots(), |i| {
        Ok((surf.u_knot(i)?, surf.u_multiplicity(i)?))
    })?;
    let kv = expanded_knots(surf.nb_v_knots(), |i| {
        Ok((surf.v_knot(i)?, surf.v_multiplicity(i)?))
    })?;
    Ok((ku, kv))
}

fn collect_surface_poles_and_weights(
    surf: &GeomBSplineSurface,
) -> Result<(Vec<BsplinePoint3>, Option<Vec<f64>>), String> {
    let (pu, pv) = (surf.nb_u_poles(), surf.nb_v_poles());
    let total = (pu.max(0) as usize) * (pv.max(0) as usize);
    let mut poles = Vec::with_capacity(total);
    let mut weights =
        (surf.is_u_rational() || surf.is_v_rational()).then(|| Vec::with_capacity(total));
    for iu in 1..=pu {
        for iv in 1..=pv {
            poles.push(pt3(surf.pole(iu, iv).map_err(|c| c.to_string())?));
            if let Some(ref mut ws) = weights {
                ws.push(surf.weight(iu, iv).map_err(|c| c.to_string())?);
            }
        }
    }
    Ok((poles, weights))
}

/// Promote any bounded B-Rep edge curve into an exact rational `BsplineCurveModel` (cm).
pub(crate) fn edge_to_bspline_model(
    edge: &Edge,
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BsplineCurveModel, String> {
    if matches!(adaptor.get_type(), Ok(CurveType::Line)) {
        return line_edge_to_bspline(adaptor, t0, t1);
    }
    let (geom_curve, f, l) = BRepTool::curve(edge).map_err(|c| c.to_string())?;
    if geom_curve.get().is_none() {
        return Err("edge has no 3D curve representation".into());
    }
    if let Some(model) = try_direct_bspline_curve(&geom_curve, f, l) {
        return model;
    }
    convert_trimmed_curve_to_bspline(&geom_curve, f, l)
}

/// The same as [`edge_to_bspline_model`], but a closed spline without a start gets one, because
/// only a spline with full knots at its ends divides in Bezier pieces.
pub(super) fn clamped_edge_spline(
    edge: &Edge,
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BsplineCurveModel, String> {
    let model = edge_to_bspline_model(edge, adaptor, t0, t1)?;
    if !model.periodic {
        return Ok(model);
    }
    let (geom_curve, f, l) = BRepTool::curve(edge).map_err(|c| c.to_string())?;
    convert_trimmed_curve_to_bspline(&geom_curve, f, l)
}

fn line_edge_to_bspline(
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BsplineCurveModel, String> {
    let p0 = pt3(adaptor.value(t0).map_err(|c| c.to_string())?);
    let p1 = pt3(adaptor.value(t1).map_err(|c| c.to_string())?);
    Ok(BsplineCurveModel {
        degree: 1,
        poles: vec![p0, p1],
        weights: None,
        knots: vec![t0, t0, t1, t1],
        periodic: false,
    })
}

fn try_direct_bspline_curve(
    curve: &Handle<dyn GeomCurve>,
    f: f64,
    l: f64,
) -> Option<Result<BsplineCurveModel, String>> {
    let casted = curve.cast::<GeomBSplineCurve>();
    let bs = casted.get()?;
    let tol = crate::tolerances::CONFUSION_TOL;
    ((f - bs.first_parameter()).abs() <= tol && (l - bs.last_parameter()).abs() <= tol)
        .then(|| bspline_curve_to_model(bs))
}

fn convert_trimmed_curve_to_bspline(
    geom_curve: &Handle<dyn GeomCurve>,
    f: f64,
    l: f64,
) -> Result<BsplineCurveModel, String> {
    let trimmed = GeomTrimmedCurve::new(geom_curve, f, l, true, true)
        .map_err(|c| format!("edge trim to NURBS: {c}"))?;
    let handle: Handle<dyn GeomCurve> = Handle::new(trimmed).cast();
    let bs_handle =
        geom_convert::curve_to_bspline_curve(&handle, ParameterisationType::TgtThetaOver2)
            .map_err(|c| format!("edge convert to NURBS: {c}"))?;
    let bs = bs_handle
        .get()
        .ok_or_else(|| "edge convert to NURBS returned null curve".to_string())?;
    bspline_curve_to_model(bs)
}

/// Promote any bounded B-Rep face surface into an exact rational `BsplineSurfaceModel` (cm).
pub(crate) fn face_to_bspline_model(
    face: &Face,
    adaptor: &BRepAdaptorSurface,
) -> Result<BsplineSurfaceModel, String> {
    let (u0, u1, v0, v1) = surface_uv_bounds(adaptor)?;
    if matches!(adaptor.get_type(), Ok(SurfaceType::Plane)) {
        return plane_to_bilinear_bspline(adaptor, u0, u1, v0, v1);
    }
    let geom_surf = BRepTool::surface(face).map_err(|c| c.to_string())?;
    if geom_surf.is_null() {
        return Err("face has no underlying surface".into());
    }
    if let Some(bs) = geom_surf.cast::<GeomBSplineSurface>().get() {
        return bspline_surface_to_model(bs);
    }
    convert_trimmed_surface_to_bspline(&geom_surf, (u0, u1), (v0, v1))
}

fn surface_uv_bounds(adaptor: &BRepAdaptorSurface) -> Result<(f64, f64, f64, f64), String> {
    Ok((
        adaptor.first_u_parameter().map_err(|c| c.to_string())?,
        adaptor.last_u_parameter().map_err(|c| c.to_string())?,
        adaptor.first_v_parameter().map_err(|c| c.to_string())?,
        adaptor.last_v_parameter().map_err(|c| c.to_string())?,
    ))
}

fn convert_trimmed_surface_to_bspline(
    geom_surf: &Handle<dyn GeomSurface>,
    u_bounds: (f64, f64),
    v_bounds: (f64, f64),
) -> Result<BsplineSurfaceModel, String> {
    let trimmed = GeomRectangularTrimmedSurface::new(geom_surf, u_bounds, v_bounds, (true, true))
        .map_err(|c| format!("face trim to NURBS: {c}"))?;
    let bounded: Handle<dyn GeomSurface> = Handle::new(trimmed).cast();
    let bs_handle = geom_convert::surface_to_bspline_surface(&bounded)
        .map_err(|c| format!("face convert to NURBS: {c}"))?;
    let bs = bs_handle
        .get()
        .ok_or_else(|| "face convert to NURBS returned null surface".to_string())?;
    bspline_surface_to_model(bs)
}

/// Extract an edge's 2D UV pcurve on `face` as a `BsplineCurve2dModel`, if available.
pub(crate) fn extract_edge_pcurve(edge: &Edge, face: &Face) -> Option<BsplineCurve2dModel> {
    let pcurve = BRepTool::curve_on_face(edge, face).ok()?;
    let (f, l) = (pcurve.first, pcurve.last);
    if pcurve.pcurve.is_null()
        || !f.is_finite()
        || !l.is_finite()
        || (l - f).abs() <= crate::tolerances::SINGULARITY_TOL
    {
        return None;
    }
    if let Some(model) = try_direct_bspline_curve2d(&pcurve.pcurve, f, l) {
        return model;
    }
    let trimmed = Geom2dTrimmedCurve::new(&pcurve.pcurve, f, l, true, true).ok()?;
    let handle: Handle<dyn Geom2dCurve> = Handle::new(trimmed).cast();
    let bs_handle =
        geom2d_convert::curve_to_bspline_curve(&handle, ParameterisationType::TgtThetaOver2)
            .ok()?;
    bspline_curve2d_to_model(bs_handle.get()?).ok()
}

fn try_direct_bspline_curve2d(
    curve: &Handle<dyn Geom2dCurve>,
    f: f64,
    l: f64,
) -> Option<Option<BsplineCurve2dModel>> {
    let casted = curve.cast::<Geom2dBSplineCurve>();
    let bs = casted.get()?;
    let tol = crate::tolerances::CONFUSION_TOL;
    ((f - bs.first_parameter()).abs() <= tol && (l - bs.last_parameter()).abs() <= tol)
        .then(|| bspline_curve2d_to_model(bs).ok())
}

fn plane_to_bilinear_bspline(
    adaptor: &BRepAdaptorSurface,
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
) -> Result<BsplineSurfaceModel, String> {
    let poles = [(u0, v0), (u0, v1), (u1, v0), (u1, v1)]
        .into_iter()
        .map(|(u, v)| adaptor.value(u, v).map(pt3).map_err(|c| c.to_string()))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(bilinear_surface(poles, [u0, u1], [v0, v1]))
}

fn bilinear_surface(
    poles: Vec<BsplinePoint3>,
    [u0, u1]: [f64; 2],
    [v0, v1]: [f64; 2],
) -> BsplineSurfaceModel {
    BsplineSurfaceModel {
        degree_u: 1,
        degree_v: 1,
        poles_u: 2,
        poles_v: 2,
        poles,
        weights: None,
        knots_u: vec![u0, u0, u1, u1],
        knots_v: vec![v0, v0, v1, v1],
        periodic_u: false,
        periodic_v: false,
    }
}

/// Repeat each knot by its multiplicity, which is the knot form of the contract. The kernel's own
/// knot sequence adds knots of the next period to a periodic curve, and the builder refuses it.
fn expanded_knots(
    count: i32,
    read: impl Fn(i32) -> Result<(f64, i32), Failure>,
) -> Result<Vec<f64>, String> {
    let mut knots = Vec::new();
    for index in 1..=count {
        let (knot, multiplicity) = read(index).map_err(|cause| cause.to_string())?;
        knots.extend((0..multiplicity).map(|_| knot));
    }
    Ok(knots)
}
