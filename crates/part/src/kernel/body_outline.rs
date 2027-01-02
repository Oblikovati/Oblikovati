// SPDX-License-Identifier: GPL-2.0-only
//! The exact outline of a body that is seen along a direction (#4397).
//!
//! An outline has two sources: the curves in a face where the face turns away, and the edges
//! between a face that is seen and a face that is not seen. Display facets have no part in it.

use super::{
    body_queries::collect_unique_shapes,
    face_outline::{interior_curves, turning_curves},
};
use crate::tolerances::{PART_POLICY_ANGULAR_TOL, SINGULARITY_TOL};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp,
    topods::{self, Shape},
    toptools::{IndexedDataMapOfShapeListOfShape, IndexedMapOfShape},
};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkhlr::hlr_topo_brep::Data;
use martensite_tkmath::gp::Vector3;

type Vec3 = [f64; 3];

/// The side of a face that shows along the view direction.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Facing {
    Front,
    Back,
    /// The view is along the face, or the face turns and thus has the two sides.
    Neither,
}

/// A body with the curves that divide its faces and edges for one view direction.
struct ViewedBody {
    direction: Vec3,
    turns: Data,
    faces: IndexedMapOfShape,
    /// The side of each full face, in the order of `faces`.
    facings: Vec<Facing>,
}

/// The outline edges of `body`, which shows its front to the unit vector `direction`.
pub(crate) fn body_outline(body: &Shape, direction: Vec3) -> Result<Vec<Shape>, String> {
    let view = ViewedBody::new(body, direction)?;
    let mut outline = Vec::new();
    for face in collect_unique_shapes(body, ShapeEnum::Face, ShapeEnum::Shape)? {
        outline.extend(interior_curves(&view.turns, &face)?);
    }
    let mut neighbours = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(body, ShapeEnum::Edge, ShapeEnum::Face, &mut neighbours)
        .map_err(text)?;
    for edge in collect_unique_shapes(body, ShapeEnum::Edge, ShapeEnum::Shape)? {
        let faces = neighbours.seek(&edge).into_iter();
        let faces: Vec<Shape> = faces.flat_map(|list| list.iter().cloned()).collect();
        outline.extend(view.outline_parts(&edge, &faces)?);
    }
    Ok(outline)
}

impl ViewedBody {
    fn new(body: &Shape, direction: Vec3) -> Result<Self, String> {
        let mut view = Self {
            direction,
            turns: turning_curves(body, direction)?,
            faces: IndexedMapOfShape::default(),
            facings: Vec::new(),
        };
        for face in collect_unique_shapes(body, ShapeEnum::Face, ShapeEnum::Shape)? {
            let facing = view.facing_of_face(&face)?;
            view.facings.push(facing);
            view.faces.add(face);
        }
        Ok(view)
    }

    /// The parts of an edge that are a part of the outline. The filler cuts an edge where the
    /// outline of a face meets it.
    fn outline_parts(&self, edge: &Shape, faces: &[Shape]) -> Result<Vec<Shape>, String> {
        let native = topods::edge(edge).map_err(text)?;
        if BRepTool::degenerated(&native).map_err(text)? {
            return Ok(Vec::new());
        }
        if !self.turns.edge_has_spl_e(&native) {
            let is_outline = self.divides(edge, faces, true)?;
            return Ok(is_outline.then(|| edge.clone()).into_iter().collect());
        }
        let mut found = Vec::new();
        for part in self.turns.edge_spl_e(&native).map_err(text)?.iter() {
            if self.divides(part, faces, false)? {
                found.push(part.clone());
            }
        }
        Ok(found)
    }

    /// True when one side of the edge is seen and the other side is not. A face along the view,
    /// such as the side of a box from above, is not seen. But when only a part of the edge has a
    /// seen face, that edge is a line on the other lines of the outline, not a border: the end of
    /// a cylinder from the side.
    fn divides(&self, edge: &Shape, faces: &[Shape], is_full_edge: bool) -> Result<bool, String> {
        let sides = faces.iter().map(|face| self.facing_at(face, edge));
        let sides = sides.collect::<Result<Vec<_>, _>>()?;
        let hidden = |side: &Facing| match side {
            Facing::Front => false,
            Facing::Back => true,
            Facing::Neither => is_full_edge,
        };
        Ok(sides.contains(&Facing::Front) && sides.iter().any(hidden))
    }

    fn facing_at(&self, face: &Shape, edge: &Shape) -> Result<Facing, String> {
        let facing = facing(self.slope(face, edge)?);
        if facing != Facing::Neither {
            return Ok(facing);
        }
        // The face can touch the view direction at this edge only, as a fillet does.
        let at = self.faces.find_index(face);
        let of_face = at.checked_sub(1).and_then(|at| self.facings.get(at));
        Ok(of_face.copied().unwrap_or(Facing::Neither))
    }

    /// A face without an outline in its interior has one side in all its points, thus no edge can
    /// show the other side.
    fn facing_of_face(&self, face: &Shape) -> Result<Facing, String> {
        if !interior_curves(&self.turns, face)?.is_empty() {
            return Ok(Facing::Neither);
        }
        let mut steepest = 0.0_f64;
        for edge in collect_unique_shapes(face, ShapeEnum::Edge, ShapeEnum::Shape)? {
            let slope = self.slope(face, &edge)?;
            if slope.abs() > steepest.abs() {
                steepest = slope;
            }
        }
        Ok(facing(steepest))
    }

    /// The outward normal of `face` at the middle of `edge`, measured along the view direction.
    fn slope(&self, face: &Shape, edge: &Shape) -> Result<f64, String> {
        let normal = outward_normal_at_edge(face, edge, 0.5)?;
        Ok(normal.map_or(0.0, |normal| dot(normal, self.direction)))
    }
}

/// The unit normal of a face, out of its body, at a share (0 to 1) of the length of its edge;
/// `None` where the face has no normal, such as the end of a cone.
///
/// # Example
/// `outward_normal_at_edge(&face, &edge, 0.5)?`
pub(crate) fn outward_normal_at_edge(
    face: &Shape,
    edge: &Shape,
    share: f64,
) -> Result<Option<Vec3>, String> {
    let native = topods::face(face).map_err(text)?;
    let edge = topods::edge(edge).map_err(text)?;
    let normal = face_normal_at_edge(&native, &edge, share)?;
    let length = dot(normal, normal).sqrt();
    let is_reversed = face.orientation() == Orientation::Reversed;
    let signed = if is_reversed { -length } else { length };
    Ok((length > SINGULARITY_TOL).then(|| normal.map(|part| part / signed)))
}

fn face_normal_at_edge(
    face: &martensite_tkbrep::topods::Face,
    edge: &martensite_tkbrep::topods::Edge,
    share: f64,
) -> Result<Vec3, String> {
    let trace = BRepTool::curve_on_face(edge, face).map_err(text)?;
    let curve = trace
        .pcurve
        .get()
        .ok_or("edge of an outline: expected a curve on its face")?;
    let at = curve
        .value((1.0 - share) * trace.first + share * trace.last)
        .map_err(text)?;
    let frame = BRepTool::surface(face)
        .map_err(text)?
        .d1(at.x(), at.y())
        .map_err(text)?;
    let along = |w: Vector3| [w.x(), w.y(), w.z()];
    Ok(cross(along(frame.d1u), along(frame.d1v)))
}

fn facing(slope: f64) -> Facing {
    if slope > PART_POLICY_ANGULAR_TOL {
        Facing::Front
    } else if slope < -PART_POLICY_ANGULAR_TOL {
        Facing::Back
    } else {
        Facing::Neither
    }
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        a[j].mul_add(b[k], -(a[k] * b[j]))
    })
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

fn text(cause: Failure) -> String {
    cause.to_string()
}
