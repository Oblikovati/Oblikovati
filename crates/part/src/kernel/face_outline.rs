// SPDX-License-Identifier: GPL-2.0-only
//! The exact outline of a face that is seen along a direction (#4397).

use super::body_queries::collect_unique_shapes;
use martensite_tkbrep::{
    brep::BRepTool,
    topexp,
    topods::{self, Face, Shape},
    toptools::IndexedDataMapOfShapeListOfShape,
};
use martensite_tkernel::{ncollection::List, standard::Failure};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkhlr::{
    contap::ContapContour,
    hlr_topo_brep::{DSFiller, Data, MapOfShapeTool},
};
use martensite_tkmath::gp::{Direction3, Vector3};

/// The curves on a face where its normal is at right angles to the view direction.
pub(crate) struct FaceOutline {
    /// The runs in the interior of the face.
    pub interior: Vec<Shape>,
    /// The edges of the face that are a part of the outline.
    pub on_edges: Vec<Shape>,
}

/// Compute the outline of `face` along `direction` for each type of surface.
pub(crate) fn face_outline(face: &Shape, direction: [f64; 3]) -> Result<FaceOutline, String> {
    let data = turning_curves(face, direction)?;
    let key = record_key(face)?;
    Ok(FaceOutline {
        interior: interior_curves(&data, face)?,
        on_edges: listed(data.face_has_out_l(&key), data.face_out_l(&key))?,
    })
}

/// The curves where the faces of `shape` turn away from the view, and the edges that they cut.
pub(super) fn turning_curves(shape: &Shape, direction: [f64; 3]) -> Result<Data, String> {
    let fail = |cause: &dyn std::fmt::Display| {
        format!(
            "outline along {direction:?}: {cause}; expected a finite nonzero view direction and valid faces"
        )
    };
    let mut contour = contour_along(direction).map_err(|cause| fail(&cause))?;
    let mut data = Data::new();
    let mut tools = MapOfShapeTool::default();
    DSFiller::insert(shape, &mut contour, &mut data, &mut tools, 0)
        .map_err(|cause| fail(&cause))?;
    Ok(data)
}

/// The curves of `turns` in the interior of `face`.
pub(super) fn interior_curves(turns: &Data, face: &Shape) -> Result<Vec<Shape>, String> {
    let key = record_key(face)?;
    listed(turns.face_has_int_l(&key), turns.face_int_l(&key))
}

/// The filler keeps its records below the face in the forward orientation.
fn record_key(face: &Shape) -> Result<Face, String> {
    let mut key = topods::face(face).map_err(|cause| cause.to_string())?;
    key.set_orientation(Orientation::Forward);
    Ok(key)
}

fn listed(is_held: bool, list: Result<&List<Shape>, Failure>) -> Result<Vec<Shape>, String> {
    if !is_held {
        return Ok(Vec::new());
    }
    let edges = list.map_err(|cause| cause.to_string())?;
    Ok(edges.iter().cloned().collect())
}

fn contour_along([x, y, z]: [f64; 3]) -> Result<ContapContour, String> {
    let toward = Direction3::new(x, y, z).map_err(|cause| cause.to_string())?;
    let mut contour = ContapContour::new();
    let ready = contour.init_direction(Vector3::from(toward));
    ready.map_err(|cause| cause.to_string())?;
    Ok(contour)
}

/// The border edges of `face`, also at a free side of a surface. A seam and an edge without length
/// are not a border (#4405).
pub(crate) fn border_edges(face: &Shape) -> Result<Vec<Shape>, String> {
    let on_face = topods::face(face).map_err(|cause| cause.to_string())?;
    let mut edges = Vec::new();
    for edge in collect_unique_shapes(face, ShapeEnum::Edge, ShapeEnum::Shape)? {
        let view = topods::edge(&edge).map_err(|cause| cause.to_string())?;
        let is_point = BRepTool::degenerated(&view).map_err(|cause| cause.to_string())?;
        let is_seam = !is_point
            && BRepTool::is_closed_on_face(&view, &on_face).map_err(|cause| cause.to_string())?;
        if !is_point && !is_seam {
            edges.push(edge);
        }
    }
    Ok(edges)
}

/// The edges of `shape` that belong to one face only; a seam belongs two times to its face.
pub(crate) fn free_edges(shape: &Shape) -> Result<Vec<Shape>, String> {
    let mut faces = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(shape, ShapeEnum::Edge, ShapeEnum::Face, &mut faces)
        .map_err(|cause| cause.to_string())?;
    let mut edges = Vec::new();
    for edge in collect_unique_shapes(shape, ShapeEnum::Edge, ShapeEnum::Shape)? {
        let view = topods::edge(&edge).map_err(|cause| cause.to_string())?;
        let uses = faces.seek(&edge).map_or(0, |list| list.iter().count());
        let is_point = BRepTool::degenerated(&view).map_err(|cause| cause.to_string())?;
        if uses == 1 && !is_point {
            edges.push(edge);
        }
    }
    Ok(edges)
}
