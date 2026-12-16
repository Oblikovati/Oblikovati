// SPDX-License-Identifier: GPL-2.0-only
//! Wire-contract conversion from kernel [`BodyFaceGeometryOutput`] to [`BodyFaceGeometryResult`].

use crate::feature::non_parametric_base::{
    BrepCurveModel, BrepEdgeUseModel, BrepLoopModel, BrepSurfaceModel, BsplineCurve2dModel,
    BsplineCurveModel, BsplineSurfaceModel,
};
use crate::kernel::body_queries::{BodyEdgeGeometryOutput, BodyFaceGeometryOutput};
use oblikovati_api::{
    types::{
        BSplineCurve2dDef, BSplineCurveDef, BSplineSurfaceDef, BrepCurveDef, BrepEdgeUseDef,
        BrepLoopDef, BrepSurfaceDef, Point, Point2d,
    },
    wire::{BodyEdgeGeometryResult, BodyFaceGeometryResult},
};

pub(crate) fn to_wire_edge_geometry(src: &BodyEdgeGeometryOutput) -> BodyEdgeGeometryResult {
    BodyEdgeGeometryResult {
        curve: curve_to_wire(&src.curve),
        param_range: src.param_range,
        reversed: src.reversed,
        form: src.form.clone().unwrap_or_default(),
    }
}

fn curve_to_wire(src: &BrepCurveModel) -> BrepCurveDef {
    BrepCurveDef {
        kind: src.kind.clone(),
        points: src.points.clone(),
        center: src.center.clone(),
        normal: src.normal.clone(),
        ref_dir: src.ref_dir.clone(),
        radius: src.radius,
        start_angle: src.start_angle,
        sweep_angle: src.sweep_angle,
        b_spline: src
            .bspline
            .as_ref()
            .map(|b| Box::new(bspline_curve_to_wire(b))),
    }
}

fn bspline_curve_to_wire(src: &BsplineCurveModel) -> BSplineCurveDef {
    let poles = src
        .poles
        .iter()
        .map(|p| Point {
            x: p.x,
            y: p.y,
            z: p.z,
        })
        .collect();
    BSplineCurveDef {
        degree: i64::from(src.degree),
        poles: Some(poles),
        weights: src.weights.clone(),
        knots: Some(src.knots.clone()),
        periodic: src.periodic,
    }
}

pub(super) fn to_wire_face_geometry(src: &BodyFaceGeometryOutput) -> BodyFaceGeometryResult {
    let loops = src
        .loops
        .as_ref()
        .and_then(|list| (!list.is_empty()).then(|| list.iter().map(loop_to_wire).collect()));
    BodyFaceGeometryResult {
        surface: surface_to_wire(&src.surface),
        trimmed: src.trimmed,
        loops,
    }
}

fn surface_to_wire(src: &BrepSurfaceModel) -> BrepSurfaceDef {
    BrepSurfaceDef {
        kind: src.kind.clone(),
        origin: src.origin.clone(),
        normal: src.normal.clone(),
        axis: src.axis.clone(),
        radius: src.radius,
        half_angle: src.half_angle,
        major_radius: src.major_radius,
        minor_radius: src.minor_radius,
        b_spline: src
            .bspline
            .as_ref()
            .map(|b| Box::new(bspline_surface_to_wire(b))),
    }
}

fn loop_to_wire(src: &BrepLoopModel) -> BrepLoopDef {
    BrepLoopDef {
        uses: Some(src.uses.iter().map(edge_use_to_wire).collect()),
    }
}

fn edge_use_to_wire(u: &BrepEdgeUseModel) -> BrepEdgeUseDef {
    BrepEdgeUseDef {
        edge: i64::from(u.edge),
        opposed: u.opposed,
        p_curve: u.pcurve.as_ref().map(|p| Box::new(bspline_2d_to_wire(p))),
    }
}

fn bspline_surface_to_wire(src: &BsplineSurfaceModel) -> BSplineSurfaceDef {
    let poles = src
        .poles
        .iter()
        .map(|p| Point {
            x: p.x,
            y: p.y,
            z: p.z,
        })
        .collect();
    BSplineSurfaceDef {
        degree_u: i64::from(src.degree_u),
        degree_v: i64::from(src.degree_v),
        poles_u: i64::from(src.poles_u),
        poles_v: i64::from(src.poles_v),
        poles: Some(poles),
        weights: src.weights.clone(),
        knots_u: Some(src.knots_u.clone()),
        knots_v: Some(src.knots_v.clone()),
        periodic_u: src.periodic_u,
        periodic_v: src.periodic_v,
    }
}

fn bspline_2d_to_wire(src: &BsplineCurve2dModel) -> BSplineCurve2dDef {
    BSplineCurve2dDef {
        degree: i64::from(src.degree),
        poles: Some(
            src.poles
                .iter()
                .map(|p| Point2d { x: p.x, y: p.y })
                .collect(),
        ),
        weights: src.weights.clone(),
        knots: Some(src.knots.clone()),
        periodic: src.periodic,
    }
}
