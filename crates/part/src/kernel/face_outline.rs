// SPDX-License-Identifier: GPL-2.0-only
//! The exact outline of a face that is seen along a direction (#4397).

use super::body_queries::collect_unique_shapes;
use martensite_tkbrep::{
    brep::BRepTool,
    topexp,
    topods::{self, Shape},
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
    let fail = |cause: &dyn std::fmt::Display| {
        format!(
            "outline of a face along {direction:?}: {cause}; expected a finite nonzero view direction and a valid face"
        )
    };
    let mut contour = contour_along(direction).map_err(|cause| fail(&cause))?;
    let mut data = Data::new();
    let mut tools = MapOfShapeTool::default();
    DSFiller::insert(face, &mut contour, &mut data, &mut tools, 0).map_err(|cause| fail(&cause))?;
    let mut key = topods::face(face).map_err(|cause| fail(&cause))?.clone();
    // The filler keeps its records below the face in the forward orientation.
    key.set_orientation(Orientation::Forward);
    let listed = |held: bool, list: Result<&List<Shape>, Failure>| match held {
        true => list
            .map(|edges| edges.iter().cloned().collect())
            .map_err(|cause| fail(&cause)),
        false => Ok(Vec::new()),
    };
    Ok(FaceOutline {
        interior: listed(data.face_has_int_l(&key), data.face_int_l(&key))?,
        on_edges: listed(data.face_has_out_l(&key), data.face_out_l(&key))?,
    })
}

fn contour_along([x, y, z]: [f64; 3]) -> Result<ContapContour, String> {
    let toward = Direction3::new(x, y, z).map_err(|cause| cause.to_string())?;
    let mut contour = ContapContour::new();
    let ready = contour.init_direction(Vector3::from(toward));
    ready.map_err(|cause| cause.to_string())?;
    Ok(contour)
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
