// SPDX-License-Identifier: GPL-2.0-only
//! Lossless conversion between internal `Brep*Model` structs and canonical
//! `oblikovati_api::types::Brep*Def` wire DTOs (`Oblikovati.API v0.169.0`, ADR-0044).

use oblikovati_api::types::{
    BSplineCurve2dDef, BSplineCurveDef, BSplineSurfaceDef, BrepBodyDefinition, BrepCurveDef,
    BrepEdgeDef, BrepEdgeUseDef, BrepFaceDef, BrepLoopDef, BrepLumpDef, BrepShellDef,
    BrepSurfaceDef, BrepVertexDef, BrepWireDef, Point, Point2d,
};
use oblikovati_model::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel,
    BrepLumpModel, BrepShellModel, BrepSurfaceModel, BrepVertexModel, BrepWireModel,
    BsplineCurve2dModel, BsplineCurveModel, BsplinePoint2, BsplinePoint3, BsplineSurfaceModel,
};

fn bspline_curve_to_wire(src: &BsplineCurveModel) -> BSplineCurveDef {
    BSplineCurveDef {
        degree: i64::from(src.degree),
        poles: Some(
            src.poles
                .iter()
                .map(|p| Point {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                })
                .collect(),
        ),
        weights: src.weights.clone(),
        knots: Some(src.knots.clone()),
        periodic: src.periodic,
    }
}

fn bspline_curve2d_to_wire(src: &BsplineCurve2dModel) -> BSplineCurve2dDef {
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

fn bspline_surface_to_wire(src: &BsplineSurfaceModel) -> BSplineSurfaceDef {
    BSplineSurfaceDef {
        degree_u: i64::from(src.degree_u),
        degree_v: i64::from(src.degree_v),
        poles_u: i64::from(src.poles_u),
        poles_v: i64::from(src.poles_v),
        poles: Some(
            src.poles
                .iter()
                .map(|p| Point {
                    x: p.x,
                    y: p.y,
                    z: p.z,
                })
                .collect(),
        ),
        weights: src.weights.clone(),
        knots_u: Some(src.knots_u.clone()),
        knots_v: Some(src.knots_v.clone()),
        periodic_u: src.periodic_u,
        periodic_v: src.periodic_v,
    }
}

pub(crate) fn brep_curve_to_wire(src: &BrepCurveModel) -> BrepCurveDef {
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

pub(crate) fn brep_surface_to_wire(src: &BrepSurfaceModel) -> BrepSurfaceDef {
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

pub(crate) fn brep_loop_to_wire(src: &BrepLoopModel) -> BrepLoopDef {
    BrepLoopDef {
        uses: Some(
            src.uses
                .iter()
                .map(|u| BrepEdgeUseDef {
                    edge: i64::from(u.edge),
                    opposed: u.opposed,
                    p_curve: u
                        .pcurve
                        .as_ref()
                        .map(|p| Box::new(bspline_curve2d_to_wire(p))),
                })
                .collect(),
        ),
    }
}

pub(crate) fn brep_body_to_wire(src: &BrepBodyModel) -> BrepBodyDefinition {
    let vertices: Vec<BrepVertexDef> = src
        .vertices
        .iter()
        .map(|v| BrepVertexDef {
            position: (!v.position.is_empty()).then(|| v.position.clone()),
            associative_id: i64::from(v.associative_id),
        })
        .collect();
    let edges: Vec<BrepEdgeDef> = src
        .edges
        .iter()
        .map(|e| BrepEdgeDef {
            curve: brep_curve_to_wire(&e.curve),
            start_vertex: i64::from(e.start_vertex),
            end_vertex: i64::from(e.end_vertex),
            associative_id: i64::from(e.associative_id),
        })
        .collect();
    let faces: Vec<BrepFaceDef> = src
        .faces
        .iter()
        .map(|f| {
            let loops: Vec<BrepLoopDef> = f.loops.iter().map(brep_loop_to_wire).collect();
            let cos: Vec<BSplineCurve2dDef> = f
                .curves_on_surface
                .iter()
                .map(bspline_curve2d_to_wire)
                .collect();
            BrepFaceDef {
                surface: brep_surface_to_wire(&f.surface),
                param_reversed: f.param_reversed,
                loops: (!loops.is_empty()).then_some(loops),
                curves_on_surface: (!cos.is_empty()).then_some(cos),
                associative_id: i64::from(f.associative_id),
            }
        })
        .collect();
    let lumps: Vec<BrepLumpDef> = src
        .lumps
        .iter()
        .map(|lump| {
            let shells: Vec<BrepShellDef> = lump
                .shells
                .iter()
                .map(|sh| BrepShellDef {
                    faces: Some(sh.faces.iter().map(|&i| i64::from(i)).collect()),
                })
                .collect();
            let wires: Vec<BrepWireDef> = lump
                .wires
                .iter()
                .map(|w| BrepWireDef {
                    edges: Some(w.edges.iter().map(|&i| i64::from(i)).collect()),
                })
                .collect();
            BrepLumpDef {
                shells: (!shells.is_empty()).then_some(shells),
                wires: (!wires.is_empty()).then_some(wires),
            }
        })
        .collect();
    BrepBodyDefinition {
        solid: src.solid,
        vertices: (!vertices.is_empty()).then_some(vertices),
        edges: (!edges.is_empty()).then_some(edges),
        faces: (!faces.is_empty()).then_some(faces),
        lumps: (!lumps.is_empty()).then_some(lumps),
    }
}

fn bspline_curve_from_wire(src: &BSplineCurveDef) -> BsplineCurveModel {
    BsplineCurveModel {
        degree: src.degree as i32,
        poles: src
            .poles
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|p| BsplinePoint3 {
                x: p.x,
                y: p.y,
                z: p.z,
            })
            .collect(),
        weights: src.weights.clone(),
        knots: src.knots.clone().unwrap_or_default(),
        periodic: src.periodic,
    }
}

fn bspline_curve2d_from_wire(src: &BSplineCurve2dDef) -> BsplineCurve2dModel {
    BsplineCurve2dModel {
        degree: src.degree as i32,
        poles: src
            .poles
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|p| BsplinePoint2 { x: p.x, y: p.y })
            .collect(),
        weights: src.weights.clone(),
        knots: src.knots.clone().unwrap_or_default(),
        periodic: src.periodic,
    }
}

fn bspline_surface_from_wire(src: &BSplineSurfaceDef) -> BsplineSurfaceModel {
    BsplineSurfaceModel {
        degree_u: src.degree_u as i32,
        degree_v: src.degree_v as i32,
        poles_u: src.poles_u as i32,
        poles_v: src.poles_v as i32,
        poles: src
            .poles
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|p| BsplinePoint3 {
                x: p.x,
                y: p.y,
                z: p.z,
            })
            .collect(),
        weights: src.weights.clone(),
        knots_u: src.knots_u.clone().unwrap_or_default(),
        knots_v: src.knots_v.clone().unwrap_or_default(),
        periodic_u: src.periodic_u,
        periodic_v: src.periodic_v,
    }
}

pub(crate) fn brep_body_from_wire(src: &BrepBodyDefinition) -> BrepBodyModel {
    BrepBodyModel {
        solid: src.solid,
        vertices: src
            .vertices
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|v| BrepVertexModel {
                position: v.position.clone().unwrap_or_default(),
                associative_id: v.associative_id as i32,
            })
            .collect(),
        edges: src
            .edges
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|e| BrepEdgeModel {
                curve: BrepCurveModel {
                    kind: e.curve.kind.clone(),
                    points: e.curve.points.clone(),
                    center: e.curve.center.clone(),
                    normal: e.curve.normal.clone(),
                    ref_dir: e.curve.ref_dir.clone(),
                    radius: e.curve.radius,
                    start_angle: e.curve.start_angle,
                    sweep_angle: e.curve.sweep_angle,
                    bspline: e.curve.b_spline.as_deref().map(bspline_curve_from_wire),
                },
                start_vertex: e.start_vertex as i32,
                end_vertex: e.end_vertex as i32,
                associative_id: e.associative_id as i32,
            })
            .collect(),
        faces: src
            .faces
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|f| BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: f.surface.kind.clone(),
                    origin: f.surface.origin.clone(),
                    normal: f.surface.normal.clone(),
                    axis: f.surface.axis.clone(),
                    radius: f.surface.radius,
                    half_angle: f.surface.half_angle,
                    major_radius: f.surface.major_radius,
                    minor_radius: f.surface.minor_radius,
                    bspline: f.surface.b_spline.as_deref().map(bspline_surface_from_wire),
                },
                param_reversed: f.param_reversed,
                loops: f
                    .loops
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .map(|lp| BrepLoopModel {
                        uses: lp
                            .uses
                            .as_deref()
                            .unwrap_or_default()
                            .iter()
                            .map(|u| BrepEdgeUseModel {
                                edge: u.edge as i32,
                                opposed: u.opposed,
                                pcurve: u.p_curve.as_deref().map(bspline_curve2d_from_wire),
                            })
                            .collect(),
                    })
                    .collect(),
                curves_on_surface: f
                    .curves_on_surface
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .map(bspline_curve2d_from_wire)
                    .collect(),
                associative_id: f.associative_id as i32,
            })
            .collect(),
        lumps: src
            .lumps
            .as_deref()
            .unwrap_or_default()
            .iter()
            .map(|lump| BrepLumpModel {
                shells: lump
                    .shells
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .map(|sh| BrepShellModel {
                        faces: sh
                            .faces
                            .as_deref()
                            .unwrap_or_default()
                            .iter()
                            .map(|&i| i as i32)
                            .collect(),
                    })
                    .collect(),
                wires: lump
                    .wires
                    .as_deref()
                    .unwrap_or_default()
                    .iter()
                    .map(|w| BrepWireModel {
                        edges: w
                            .edges
                            .as_deref()
                            .unwrap_or_default()
                            .iter()
                            .map(|&i| i as i32)
                            .collect(),
                    })
                    .collect(),
            })
            .collect(),
    }
}
