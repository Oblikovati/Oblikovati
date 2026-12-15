// SPDX-License-Identifier: GPL-2.0-only
//! Wire-contract conversion from kernel [`BodyFaceGeometryOutput`] to [`BodyFaceGeometryResult`].

use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepCurveModel, BrepEdgeModel, BrepEdgeUseModel, BrepFaceModel, BrepLoopModel,
    BrepLumpModel, BrepShellModel, BrepSurfaceModel, BrepVertexModel, BrepWireModel,
    BsplineCurve2dModel, BsplineCurveModel, BsplineSurfaceModel,
};
use crate::kernel::body_queries::BodyFaceGeometryOutput;
use oblikovati_api::{
    types::{
        BSplineCurve2dDef, BSplineCurveDef, BSplineSurfaceDef, BrepBodyDefinition, BrepCurveDef,
        BrepEdgeDef, BrepEdgeUseDef, BrepFaceDef, BrepLoopDef, BrepLumpDef, BrepShellDef,
        BrepSurfaceDef, BrepVertexDef, BrepWireDef, Point, Point2d,
    },
    wire::BodyFaceGeometryResult,
};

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

pub(crate) fn curve_to_wire(src: &BrepCurveModel) -> BrepCurveDef {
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
            .map(|b| Box::new(bspline_3d_to_wire(b))),
    }
}

pub(crate) fn body_to_wire(src: &BrepBodyModel) -> BrepBodyDefinition {
    BrepBodyDefinition {
        solid: src.solid,
        vertices: (!src.vertices.is_empty())
            .then(|| src.vertices.iter().map(vertex_to_wire).collect()),
        edges: (!src.edges.is_empty()).then(|| src.edges.iter().map(edge_to_wire).collect()),
        faces: (!src.faces.is_empty()).then(|| src.faces.iter().map(face_to_wire).collect()),
        lumps: (!src.lumps.is_empty()).then(|| src.lumps.iter().map(lump_to_wire).collect()),
    }
}

fn vertex_to_wire(v: &BrepVertexModel) -> BrepVertexDef {
    BrepVertexDef {
        position: Some(v.position.to_vec()),
        associative_id: i64::from(v.associative_id),
    }
}

fn edge_to_wire(e: &BrepEdgeModel) -> BrepEdgeDef {
    BrepEdgeDef {
        curve: curve_to_wire(&e.curve),
        start_vertex: i64::from(e.start_vertex),
        end_vertex: i64::from(e.end_vertex),
        associative_id: i64::from(e.associative_id),
    }
}

fn face_to_wire(f: &BrepFaceModel) -> BrepFaceDef {
    BrepFaceDef {
        surface: surface_to_wire(&f.surface),
        param_reversed: f.param_reversed,
        loops: (!f.loops.is_empty()).then(|| f.loops.iter().map(loop_to_wire).collect()),
        curves_on_surface: (!f.curves_on_surface.is_empty())
            .then(|| f.curves_on_surface.iter().map(bspline_2d_to_wire).collect()),
        associative_id: i64::from(f.associative_id),
    }
}

fn lump_to_wire(l: &BrepLumpModel) -> BrepLumpDef {
    BrepLumpDef {
        shells: (!l.shells.is_empty()).then(|| l.shells.iter().map(shell_to_wire).collect()),
        wires: (!l.wires.is_empty()).then(|| l.wires.iter().map(wire_to_wire).collect()),
    }
}

fn shell_to_wire(s: &BrepShellModel) -> BrepShellDef {
    BrepShellDef {
        faces: Some(s.faces.iter().copied().map(i64::from).collect()),
    }
}

fn wire_to_wire(w: &BrepWireModel) -> BrepWireDef {
    BrepWireDef {
        edges: Some(w.edges.iter().copied().map(i64::from).collect()),
    }
}

fn bspline_3d_to_wire(src: &BsplineCurveModel) -> BSplineCurveDef {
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
