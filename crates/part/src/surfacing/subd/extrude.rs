// SPDX-License-Identifier: GPL-2.0-only
//! Faces of a cage that move away from it and get sides (#4405).
use super::{
    SubdCage, SubdError,
    borders::{border_edges, face_edges},
    cage::polygon_area_vector,
    canonical_edge,
    chains::refused,
};
use crate::{surfacing::curve_tools::GEOM_EPS, vec3};
use std::collections::{BTreeMap, BTreeSet};

impl SubdCage {
    /// Move faces by `distance` along their mean normal, and connect them to the cage with new
    /// faces. Faces with a common edge move together.
    ///
    /// Example: `let made = cage.extruded_faces(&[4], 1.0)?;`
    pub(crate) fn extruded_faces(
        &self,
        faces: &[usize],
        distance: f64,
    ) -> Result<SubdCage, SubdError> {
        if !distance.is_finite() || distance.abs() <= GEOM_EPS {
            return Err(refused(format!(
                "distance {distance} cm, expected a length other than 0"
            )));
        }
        let mut made = self.clone();
        for group in self.face_groups(&self.checked_faces(faces)?) {
            made.raise(&group, distance)?;
        }
        let faces = made.faces.clone();
        let made = made.with_faces(faces)?;
        made.check_fans().map(|()| made)
    }

    fn raise(&mut self, group: &[usize], distance: f64) -> Result<(), SubdError> {
        let border = border_edges(group.iter().map(|face| &self.faces[*face]));
        if border.is_empty() {
            let reason = "the selected faces have no border, expected a part of the body";
            return Err(refused(reason.into()));
        }
        let step = vec3::scale(self.mean_normal(group)?, distance);
        let moved = self.copied_vertices(group, step);
        self.copy_creases(group, &moved);
        for face in group {
            for vertex in &mut self.faces[*face] {
                *vertex = moved[vertex];
            }
        }
        let sides = border.iter().map(|[a, b]| vec![*a, *b, moved[b], moved[a]]);
        self.faces.extend(sides);
        Ok(())
    }

    fn mean_normal(&self, group: &[usize]) -> Result<[f64; 3], SubdError> {
        let areas = group
            .iter()
            .map(|face| polygon_area_vector(&self.faces[*face], &self.vertices));
        let sum = areas.fold([0.0; 3], vec3::add);
        let reason = || refused(format!("faces {group:?} have no common side"));
        vec3::normalize(sum, GEOM_EPS).ok_or_else(reason)
    }

    /// New vertices at `step` from the vertices of the faces; each old number with its new one.
    fn copied_vertices(&mut self, group: &[usize], step: [f64; 3]) -> BTreeMap<usize, usize> {
        let old = group.iter().flat_map(|face| self.faces[*face].clone());
        let old: BTreeSet<usize> = old.collect();
        let moved: BTreeMap<_, _> = old.iter().copied().zip(self.vertices.len()..).collect();
        for vertex in old {
            self.vertices.push(vec3::add(self.vertices[vertex], step));
        }
        moved
    }

    /// The moved faces keep their creases, and the sides get those of the border.
    fn copy_creases(&mut self, group: &[usize], moved: &BTreeMap<usize, usize>) {
        let edges = group.iter().flat_map(|face| face_edges(&self.faces[*face]));
        let copies = edges.filter_map(|[a, b]| {
            let sharp = self.edge_creases.get(&canonical_edge(a, b))?;
            Some((canonical_edge(moved[&a], moved[&b]), *sharp))
        });
        let copies: Vec<_> = copies.collect();
        self.edge_creases.extend(copies);
        let points = moved.iter();
        let points = points.filter_map(|(old, new)| Some((*new, *self.vertex_creases.get(old)?)));
        let points: Vec<_> = points.collect();
        self.vertex_creases.extend(points);
    }
}

#[cfg(test)]
#[path = "extrude_tests.rs"]
mod tests;
