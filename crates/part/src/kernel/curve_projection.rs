// SPDX-License-Identifier: GPL-2.0-only
//! Project a curve on all faces of a shape (#4405).
//!
//! Along a vector, the curve sweeps a sheet, and the section of the sheet with the shape is the
//! result. Thus the result has each hit on a closed surface, it stops at the trims of a face, and
//! it has no part where the curve is beside the shape.

use super::{
    NamedSolid,
    body_queries::{collect_unique_shapes, extract_edge_geometry},
    curve_projection_sides::split_at_outline,
    overlap::shapes_bounds,
    prism::named::work_point_queries::surface_normal_line,
    step_bodies::compound_of,
    transient_brep::build_model_definition_shape,
};
use crate::{
    feature::{
        non_parametric_base::BsplineCurveModel, surfacing_feature::nurbs_from_bspline_curve,
    },
    history::DocumentEditHistory,
    identity::DocumentGuid,
    surfacing::{MAX_DEGREE, NurbsCurve3D},
    vec3,
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPISection;
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorCurve,
    brep_tools::{BRepToolsModification, Modifier, TrsfModification},
    topods::{self, Shape},
};
use martensite_tkernel::standard::{Failure, Handle};
use martensite_tkg3d::{adaptor3d::Adaptor3dCurve, top_abs::ShapeEnum};
use martensite_tkgeombase::geom_convert::ApproxCurve;
use martensite_tkmath::{
    geom_abs::Shape as Continuity,
    gp::{Transform3, Vector3},
};
use martensite_tkoffset::brep_offset_api::BRepOffsetAPINormalProjection;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakePrism;
use martensite_tktopalgo::brep_builder_api::{BRepBuilderAPIMakeEdge, BRepBuilderAPIMakeShape};

/// The degree, the largest number of spans, and the largest error of a curve that replaces a
/// section with a degree that is too high.
const FIT_DEGREE: i32 = 5;
const MAX_SPANS: i32 = 256;
const FIT_CM: f64 = 1e-5; // tol:fit

/// The rule that connects a point of the curve with its points on the shape.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ProjectionRule {
    /// Along a unit vector. The reach is the largest distance from the curve in the direction of
    /// the vector and opposite to it; without it the projection has no end.
    Along {
        direction: [f64; 3],
        reach: Option<[f64; 2]>,
    },
    /// Along the normals of the faces.
    Normal,
}

/// A projection and the face of the target that it is on. A curve on the border of two faces can
/// have no face of its own.
#[derive(Debug)]
pub(crate) struct CurveOnFace {
    pub(crate) curve: NurbsCurve3D,
    pub(crate) face: Option<Shape>,
    /// 1 where the projection leaves through the face, 0 where it comes in. A round face has both.
    pub(crate) side: i64,
}

/// The projections of `curve` on the faces of `target`. A curve that misses the shape is refused.
pub(crate) fn project_on_shape(
    curve: &NurbsCurve3D,
    target: &Shape,
    rule: ProjectionRule,
) -> Result<Vec<CurveOnFace>, String> {
    let source = source_edge(curve)?;
    let ProjectionRule::Along { direction, reach } = rule else {
        return normal_projection(&source, target);
    };
    let reach = reach.map_or_else(|| full_reach(&source, target), Ok)?;
    let found = section_with_sweep(&source, target, (direction, reach))?.into_iter();
    let sides = found.map(|made| one_side_parts(made, direction));
    Ok(sides
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flatten()
        .collect())
}

/// Each part of a projection that is on one side of its face.
fn one_side_parts(
    CurveOnFace { curve, face, .. }: CurveOnFace,
    direction: [f64; 3],
) -> Result<Vec<CurveOnFace>, String> {
    let sides = split_at_outline(curve, direction)?.into_iter();
    let part = |curve| CurveOnFace {
        side: hit_side(&curve, face.as_ref(), direction),
        curve,
        face: face.clone(),
    };
    Ok(sides.map(part).collect())
}

/// The side of the face that a part of the projection hits. `split_at_outline` gives parts on one
/// side only, thus the middle tells the side of the full part.
fn hit_side(curve: &NurbsCurve3D, face: Option<&Shape>, direction: [f64; 3]) -> i64 {
    let (start, end) = curve.domain();
    let middle = curve.eval(0.5 * (start + end));
    let normal = face.and_then(|face| surface_normal_line(face, middle).ok());
    i64::from(normal.is_some_and(|line| vec3::dot(line.direction(), direction) > 0.0))
}

fn curves_on_faces(
    found: &Shape,
    face_of: impl Fn(&Shape) -> Result<Option<Shape>, Failure>,
) -> Result<Vec<CurveOnFace>, String> {
    let edges = collect_unique_shapes(found, ShapeEnum::Edge, ShapeEnum::Shape)?;
    if edges.is_empty() {
        return Err("projection missed all surfaces".into());
    }
    let read = |edge: &Shape| {
        let face = face_of(edge).map_err(text)?;
        Ok(CurveOnFace {
            curve: space_curve(edge)?,
            face,
            side: 0,
        })
    };
    edges.iter().map(read).collect()
}

impl NamedSolid {
    /// The faces with these keys as one shape. An empty list is the complete body.
    pub(crate) fn faces_or_body(
        &self,
        (history, document): (&DocumentEditHistory, DocumentGuid),
        faces: &[Vec<u8>],
    ) -> Result<Shape, String> {
        if faces.is_empty() {
            return self.native_shape(history, document).cloned();
        }
        let face = |key: &Vec<u8>| self.native_face(history, document, key).cloned();
        let faces = faces.iter().map(face).collect::<Result<Vec<_>, _>>()?;
        compound_of(&faces)
    }
}

/// An edge with the geometry of `curve`.
pub(crate) fn source_edge(curve: &NurbsCurve3D) -> Result<Shape, String> {
    let (shape, _, _) = build_model_definition_shape(&curve.to_brep_body_model())?;
    let edges = collect_unique_shapes(&shape, ShapeEnum::Edge, ShapeEnum::Shape)?;
    let first = edges.into_iter().next();
    first.ok_or_else(|| "projection: expected a curve with a length".into())
}

/// A length that goes through the shape from each point of the curve, in both directions.
fn full_reach(source: &Shape, target: &Shape) -> Result<[f64; 2], String> {
    let bounds = shapes_bounds(&[source, target]);
    let [low, high] = bounds.ok_or("projection: expected a shape with a limited size")?;
    // The factor keeps the ends of the sweep away from the shape.
    Ok([2.0 * vec3::dist(low, high); 2])
}

fn section_with_sweep(
    source: &Shape,
    target: &Shape,
    (direction, [ahead, behind]): ([f64; 3], [f64; 2]),
) -> Result<Vec<CurveOnFace>, String> {
    let start = moved(source, scaled(direction, -behind))?;
    let sweep = BRepPrimAPIMakePrism::new(&start, scaled(direction, ahead + behind), false, true);
    let mut sweep = sweep.map_err(text)?;
    let sheet = sweep.shape().map_err(text)?;
    let mut section = BRepAlgoAPISection::from_shapes(target, sheet, None, false).map_err(text)?;
    section.approximation(true);
    section.build().map_err(text)?;
    if !section.is_done() {
        return Err("projection: the section of the sweep and the shape did not complete".into());
    }
    let found = section.shape().to_shape();
    curves_on_faces(&found, |edge| section.has_ancestor_face_on1(edge))
}

fn scaled(direction: [f64; 3], length: f64) -> Vector3 {
    let [x, y, z] = direction.map(|part| part * length);
    Vector3::new(x, y, z)
}

fn moved(source: &Shape, by: Vector3) -> Result<Shape, String> {
    let mut place = Transform3::default();
    place.set_translation(by);
    let change: Handle<dyn BRepToolsModification> =
        Handle::new(TrsfModification::new(place)).into_upcast();
    let modifier = Modifier::with_modification(source, &change).map_err(text)?;
    modifier.modified_shape(source).map_err(text)
}

fn normal_projection(source: &Shape, target: &Shape) -> Result<Vec<CurveOnFace>, String> {
    let mut projection = BRepOffsetAPINormalProjection::with_shape(target);
    projection.add(source).map_err(text)?;
    projection.set_limit(true);
    projection.build(&Default::default()).map_err(text)?;
    curves_on_faces(projection.projection(), |edge| {
        let face = projection.couple(&topods::edge(edge)?)?;
        Ok(Some(face.clone()))
    })
}

/// The curve of an edge that the kernel approximates, with a degree that this application can use.
pub(crate) fn space_curve(edge: &Shape) -> Result<NurbsCurve3D, String> {
    let spline = edge_spline(edge)?;
    if usize::try_from(spline.degree).is_ok_and(|degree| degree <= MAX_DEGREE) {
        return nurbs_from_bspline_curve(&spline);
    }
    nurbs_from_bspline_curve(&edge_spline(&with_lower_degree(edge)?)?)
}

fn edge_spline(edge: &Shape) -> Result<BsplineCurveModel, String> {
    let spline = extract_edge_geometry(edge, true)?.curve.bspline;
    spline.ok_or_else(|| "projection: expected a spline curve".into())
}

/// The section and the normal projection give a degree of 8 on a curved face, and a curve of this
/// application has at most `MAX_DEGREE`.
fn with_lower_degree(edge: &Shape) -> Result<Shape, String> {
    let edge = topods::edge(edge).map_err(text)?;
    let adaptor = BRepAdaptorCurve::with_edge(&edge).map_err(text)?;
    let adaptor = Handle::new(adaptor).into_upcast::<dyn Adaptor3dCurve>();
    let fit = ApproxCurve::from_adaptor(&adaptor, FIT_CM, Continuity::C2, MAX_SPANS, FIT_DEGREE);
    let fit = fit.map_err(text)?;
    if !fit.is_done() {
        let error = fit.max_error();
        return Err(format!(
            "projection: a curve of degree {FIT_DEGREE} is {error} cm from the section, \
             expected at most {FIT_CM} cm"
        ));
    }
    let made = BRepBuilderAPIMakeEdge::from_curve(&fit.curve().into_upcast()).map_err(text)?;
    Ok(made.edge().map_err(text)?.into())
}

fn text(cause: Failure) -> String {
    format!("projection: {cause}")
}

#[cfg(test)]
#[path = "curve_projection_tests.rs"]
mod tests;
