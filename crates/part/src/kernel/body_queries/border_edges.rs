// SPDX-License-Identifier: GPL-2.0-only
//! The free borders of a set of faces, and the side on which their face is (#4405).

use super::{
    edge_stations::EdgeStation, evaluate_helpers::face_normal_near, joined_faces::EdgeSpan,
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
    without_seams(free.map(|(edge, _)| edge).collect())
}

/// The edges of a face as its wires have them. An edge without a length has no border.
pub(super) fn edges_of(face: &Shape) -> Result<Vec<Shape>, String> {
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

/// Two bodies have their own edge at a common border, thus such a border is inside the set.
fn without_seams(borders: Vec<BorderEdge>) -> Result<Vec<BorderEdge>, String> {
    let spans = borders.iter().map(|it| EdgeSpan::new(it.edge.clone()));
    let spans = spans.collect::<Result<Vec<_>, _>>()?;
    let mut found = Vec::new();
    for (index, border) in borders.into_iter().enumerate() {
        let mut others = spans
            .iter()
            .enumerate()
            .filter(|(other, _)| *other != index);
        let is_seam = others.try_fold(false, |is_seam, (_, other)| {
            Ok::<_, String>(is_seam || spans[index].is_at(other)?)
        });
        if !is_seam? {
            found.push(border);
        }
    }
    Ok(found)
}
