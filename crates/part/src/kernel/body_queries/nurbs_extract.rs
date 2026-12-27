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
    let degree = curve.degree();
    let nb_poles = curve.nb_poles();
    let mut poles = Vec::with_capacity(nb_poles.max(0) as usize);
    for i in 1..=nb_poles {
        let p = curve.pole(i).map_err(|cause| cause.to_string())?;
        poles.push(BsplinePoint3 {
            x: p.x(),
            y: p.y(),
            z: p.z(),
        });
    }
    let weights = if curve.is_rational() {
        let mut ws = Vec::with_capacity(nb_poles.max(0) as usize);
        for i in 1..=nb_poles {
            ws.push(curve.weight(i).map_err(|cause| cause.to_string())?);
        }
        Some(ws)
    } else {
        None
    };
    let knots = expanded_knots(curve.nb_knots(), |i| {
        Ok((curve.knot(i)?, curve.multiplicity(i)?))
    })?;
    let periodic = curve.is_periodic();
    Ok(BsplineCurveModel {
        degree,
        poles,
        weights,
        knots,
        periodic,
    })
}

/// Convert a Martensite `Geom2dBSplineCurve` into an ADR-0044 `BsplineCurve2dModel`.
pub(crate) fn bspline_curve2d_to_model(
    curve: &Geom2dBSplineCurve,
) -> Result<BsplineCurve2dModel, String> {
    let degree = curve.degree();
    let nb_poles = curve.nb_poles();
    let mut poles = Vec::with_capacity(nb_poles.max(0) as usize);
    for i in 1..=nb_poles {
        let p = curve.pole(i).map_err(|cause| cause.to_string())?;
        poles.push(BsplinePoint2 { x: p.x(), y: p.y() });
    }
    let weights = if curve.is_rational() {
        let mut ws = Vec::with_capacity(nb_poles.max(0) as usize);
        for i in 1..=nb_poles {
            ws.push(curve.weight(i).map_err(|cause| cause.to_string())?);
        }
        Some(ws)
    } else {
        None
    };
    let knots = expanded_knots(curve.nb_knots(), |i| {
        Ok((curve.knot(i)?, curve.multiplicity(i)?))
    })?;
    Ok(BsplineCurve2dModel {
        degree,
        poles,
        weights,
        knots,
        periodic: curve.is_periodic(),
    })
}

/// Convert a Martensite `GeomBSplineSurface` into an ADR-0044 `BsplineSurfaceModel` (cm).
pub(crate) fn bspline_surface_to_model(
    surf: &GeomBSplineSurface,
) -> Result<BsplineSurfaceModel, String> {
    let degree_u = surf.u_degree();
    let degree_v = surf.v_degree();
    let poles_u = surf.nb_u_poles();
    let poles_v = surf.nb_v_poles();
    let total = (poles_u.max(0) as usize) * (poles_v.max(0) as usize);
    let mut poles = Vec::with_capacity(total);
    let rational = surf.is_u_rational() || surf.is_v_rational();
    let mut weights = rational.then(|| Vec::with_capacity(total));
    for iu in 1..=poles_u {
        for iv in 1..=poles_v {
            let p = surf.pole(iu, iv).map_err(|cause| cause.to_string())?;
            poles.push(BsplinePoint3 {
                x: p.x(),
                y: p.y(),
                z: p.z(),
            });
            if let Some(ref mut ws) = weights {
                ws.push(surf.weight(iu, iv).map_err(|cause| cause.to_string())?);
            }
        }
    }
    let knots_u = expanded_knots(surf.nb_u_knots(), |i| {
        Ok((surf.u_knot(i)?, surf.u_multiplicity(i)?))
    })?;
    let knots_v = expanded_knots(surf.nb_v_knots(), |i| {
        Ok((surf.v_knot(i)?, surf.v_multiplicity(i)?))
    })?;
    Ok(BsplineSurfaceModel {
        degree_u,
        degree_v,
        poles_u,
        poles_v,
        poles,
        weights,
        knots_u,
        knots_v,
        periodic_u: surf.is_u_periodic(),
        periodic_v: surf.is_v_periodic(),
    })
}

/// Promote any bounded B-Rep edge curve into an exact rational `BsplineCurveModel` (cm).
pub(crate) fn edge_to_bspline_model(
    edge: &Edge,
    adaptor: &BRepAdaptorCurve,
    t0: f64,
    t1: f64,
) -> Result<BsplineCurveModel, String> {
    if matches!(adaptor.get_type(), Ok(CurveType::Line)) {
        let p0 = adaptor.value(t0).map_err(|cause| cause.to_string())?;
        let p1 = adaptor.value(t1).map_err(|cause| cause.to_string())?;
        return Ok(BsplineCurveModel {
            degree: 1,
            poles: vec![
                BsplinePoint3 {
                    x: p0.x(),
                    y: p0.y(),
                    z: p0.z(),
                },
                BsplinePoint3 {
                    x: p1.x(),
                    y: p1.y(),
                    z: p1.z(),
                },
            ],
            weights: None,
            knots: vec![t0, t0, t1, t1],
            periodic: false,
        });
    }
    let (geom_curve, f, l) = BRepTool::curve(edge).map_err(|cause| cause.to_string())?;
    let Some(curve_ref) = geom_curve.get() else {
        return Err("edge has no 3D curve representation".into());
    };
    if let Some(bs) = geom_curve.cast::<GeomBSplineCurve>().get()
        && (f - bs.first_parameter()).abs() <= crate::tolerances::CONFUSION_TOL
        && (l - bs.last_parameter()).abs() <= crate::tolerances::CONFUSION_TOL
    {
        return bspline_curve_to_model(bs);
    }
    let _ = curve_ref;
    let trimmed = GeomTrimmedCurve::new(&geom_curve, f, l, true, true)
        .map_err(|cause| format!("edge trim to NURBS: {cause}"))?;
    let trimmed_handle: Handle<dyn GeomCurve> = Handle::new(trimmed).cast();
    let bs_handle =
        geom_convert::curve_to_bspline_curve(&trimmed_handle, ParameterisationType::TgtThetaOver2)
            .map_err(|cause| format!("edge convert to NURBS: {cause}"))?;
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
    let u0 = adaptor
        .first_u_parameter()
        .map_err(|cause| cause.to_string())?;
    let u1 = adaptor
        .last_u_parameter()
        .map_err(|cause| cause.to_string())?;
    let v0 = adaptor
        .first_v_parameter()
        .map_err(|cause| cause.to_string())?;
    let v1 = adaptor
        .last_v_parameter()
        .map_err(|cause| cause.to_string())?;

    if matches!(adaptor.get_type(), Ok(SurfaceType::Plane)) {
        return plane_to_bilinear_bspline(adaptor, u0, u1, v0, v1);
    }
    let geom_surf = BRepTool::surface(face).map_err(|cause| cause.to_string())?;
    if geom_surf.is_null() {
        return Err("face has no underlying surface".into());
    }
    if let Some(bs) = geom_surf.cast::<GeomBSplineSurface>().get() {
        return bspline_surface_to_model(bs);
    }
    let bounded: Handle<dyn GeomSurface> = {
        let trimmed =
            GeomRectangularTrimmedSurface::new(&geom_surf, (u0, u1), (v0, v1), (true, true))
                .map_err(|cause| format!("face trim to NURBS: {cause}"))?;
        Handle::new(trimmed).cast()
    };
    let bs_handle = geom_convert::surface_to_bspline_surface(&bounded)
        .map_err(|cause| format!("face convert to NURBS: {cause}"))?;
    let bs = bs_handle
        .get()
        .ok_or_else(|| "face convert to NURBS returned null surface".to_string())?;
    bspline_surface_to_model(bs)
}

/// Extract an edge's 2D UV pcurve on `face` as a `BsplineCurve2dModel`, if available.
pub(crate) fn extract_edge_pcurve(edge: &Edge, face: &Face) -> Option<BsplineCurve2dModel> {
    let pcurve = BRepTool::curve_on_face(edge, face).ok()?;
    if pcurve.pcurve.is_null() {
        return None;
    }
    let (f, l) = (pcurve.first, pcurve.last);
    if !f.is_finite() || !l.is_finite() || (l - f).abs() <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    if let Some(bs) = pcurve.pcurve.cast::<Geom2dBSplineCurve>().get()
        && (f - bs.first_parameter()).abs() <= crate::tolerances::CONFUSION_TOL
        && (l - bs.last_parameter()).abs() <= crate::tolerances::CONFUSION_TOL
    {
        return bspline_curve2d_to_model(bs).ok();
    }
    let trimmed = Geom2dTrimmedCurve::new(&pcurve.pcurve, f, l, true, true).ok()?;
    let trimmed_handle: Handle<dyn Geom2dCurve> = Handle::new(trimmed).cast();
    let bs_handle = geom2d_convert::curve_to_bspline_curve(
        &trimmed_handle,
        ParameterisationType::TgtThetaOver2,
    )
    .ok()?;
    let bs = bs_handle.get()?;
    bspline_curve2d_to_model(bs).ok()
}

fn plane_to_bilinear_bspline(
    adaptor: &BRepAdaptorSurface,
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
) -> Result<BsplineSurfaceModel, String> {
    let p00 = adaptor.value(u0, v0).map_err(|cause| cause.to_string())?;
    let p01 = adaptor.value(u0, v1).map_err(|cause| cause.to_string())?;
    let p10 = adaptor.value(u1, v0).map_err(|cause| cause.to_string())?;
    let p11 = adaptor.value(u1, v1).map_err(|cause| cause.to_string())?;
    Ok(BsplineSurfaceModel {
        degree_u: 1,
        degree_v: 1,
        poles_u: 2,
        poles_v: 2,
        poles: vec![
            BsplinePoint3 {
                x: p00.x(),
                y: p00.y(),
                z: p00.z(),
            },
            BsplinePoint3 {
                x: p01.x(),
                y: p01.y(),
                z: p01.z(),
            },
            BsplinePoint3 {
                x: p10.x(),
                y: p10.y(),
                z: p10.z(),
            },
            BsplinePoint3 {
                x: p11.x(),
                y: p11.y(),
                z: p11.z(),
            },
        ],
        weights: None,
        knots_u: vec![u0, u0, u1, u1],
        knots_v: vec![v0, v0, v1, v1],
        periodic_u: false,
        periodic_v: false,
    })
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
