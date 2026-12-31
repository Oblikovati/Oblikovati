// SPDX-License-Identifier: GPL-2.0-only
//! The free borders of a set of faces, and the side on which their face is (#4405).

use super::{
    collect_unique_shapes, edge_stations::EdgeStation, evaluate_helpers::face_normal_near,
};
use crate::{
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::{cross, dot, normalize, scale, sub},
};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};

/// An edge that only one face of the set has.
pub(crate) struct BorderEdge {
    pub(crate) edge: Shape,
    face: Shape,
}

impl BorderEdge {
    /// Whether `foot` is on the side of the border where the face is.
    pub(crate) fn is_behind(&self, station: &EdgeStation, foot: [f64; 3]) -> Result<bool, String> {
        Ok(dot(sub(foot, station.at), self.outward(station)?) < -CONFUSION_TOL)
    }

    /// The unit direction in the surface that leaves the face at `station`. The face is on the left
    /// of its edge, seen from the side of its normal.
    fn outward(&self, station: &EdgeStation) -> Result<[f64; 3], String> {
        let normal = face_normal_near(&self.face, station.at)?;
        let turn = match self.edge.orientation() {
            Orientation::Reversed => -1.0,
            _ => 1.0,
        };
        let outward = normalize(cross(scale(station.along, turn), normal), SINGULARITY_TOL);
        outward.ok_or_else(|| format!("border at {:?}: expected a tangent plane", station.at))
    }
}

/// The edges that only one of the `faces` has. A seam is two times in its face, thus it is no border.
pub(crate) fn border_edges(faces: &[Shape]) -> Result<Vec<BorderEdge>, String> {
    let mut uses: Vec<(BorderEdge, usize)> = Vec::new();
    for face in faces {
        for edge in edges_of(face)? {
            match uses.iter_mut().find(|(it, _)| it.edge.is_same(&edge)) {
                Some((_, count)) => *count += 1,
                None => uses.push((
                    BorderEdge {
                        edge,
                        face: face.clone(),
                    },
                    1,
                )),
            }
        }
    }
    let free = uses.into_iter().filter(|(_, count)| *count == 1);
    Ok(free.map(|(edge, _)| edge).collect())
}

/// The edges of a face as its wires have them. An edge without a length has no border.
fn edges_of(face: &Shape) -> Result<Vec<Shape>, String> {
    let edges = Explorer::new(face, ShapeEnum::Edge, ShapeEnum::Shape);
    let mut found = Vec::new();
    for shape in edges.map_err(|cause| cause.to_string())? {
        let edge = topods::edge(&shape).map_err(|cause| cause.to_string())?;
        if !BRepTool::degenerated(&edge).map_err(|cause| cause.to_string())? {
            found.push(shape);
        }
    }
    Ok(found)
}

/// The faces of `body` that shared edges connect with `face`, and `face` itself.
pub(crate) fn connected_faces(body: &Shape, face: &Shape) -> Result<Vec<Shape>, String> {
    let mut rest = collect_unique_shapes(body, ShapeEnum::Face, ShapeEnum::Shape)?;
    rest.retain(|it| !it.is_same(face));
    let mut found = vec![face.clone()];
    let mut next = 0;
    while next < found.len() {
        let edges = edges_of(&found[next])?;
        let (joined, left) = split_by_edges(rest, &edges)?;
        rest = left;
        found.extend(joined);
        next += 1;
    }
    Ok(found)
}

/// The faces with one of the `edges`, and the other faces.
fn split_by_edges(faces: Vec<Shape>, edges: &[Shape]) -> Result<(Vec<Shape>, Vec<Shape>), String> {
    let (mut joined, mut left) = (Vec::new(), Vec::new());
    for face in faces {
        let own = edges_of(&face)?;
        let is_joined = own.iter().any(|a| edges.iter().any(|b| a.is_same(b)));
        if is_joined { &mut joined } else { &mut left }.push(face);
    }
    Ok((joined, left))
}
