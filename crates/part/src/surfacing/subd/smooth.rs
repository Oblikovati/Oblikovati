// SPDX-License-Identifier: GPL-2.0-only
//! Vertices of a cage that go in the direction of the middle of the vertices beside them (#4405).
use super::{SubdCage, SubdError, chains::refused};
use crate::vec3;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// The direction in which a vertex can move.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CageSmoothing {
    /// To the middle of the vertices beside it, which makes the form flatter.
    Smooth,
    /// Only along the form, which makes the distances between the vertices equal.
    Relax,
}

impl CageSmoothing {
    /// Relax keeps the vertex in the plane that touches the form.
    fn without_height(self, way: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
        match self {
            Self::Smooth => way,
            Self::Relax => vec3::sub(way, vec3::scale(normal, vec3::dot(way, normal))),
        }
    }
}

const ALL_FIXED: &str =
    "all selected vertices are on the border or on a crease, expected one inside";

fn check_strength(strength: f64) -> Result<(), SubdError> {
    match strength > 0.0 && strength <= 1.0 {
        true => Ok(()),
        false => Err(refused(format!(
            "strength {strength}, expected more than 0 and at most 1"
        ))),
    }
}

impl SubdCage {
    /// Move the selected vertices by the part `strength` of their way to the middle of the vertices
    /// beside them. The border and the creased edges stay where they are.
    ///
    /// Example: `let made = cage.smoothed(&[5], CageSmoothing::Smooth, 0.1)?;`
    pub(crate) fn smoothed(
        &self,
        vertices: &[usize],
        mode: CageSmoothing,
        strength: f64,
    ) -> Result<SubdCage, SubdError> {
        check_strength(strength)?;
        let (mut made, fixed) = (self.clone(), self.fixed_vertices());
        let selected: BTreeSet<usize> = vertices.iter().copied().collect();
        if selected.is_subset(&fixed) {
            return Err(refused(ALL_FIXED.into()));
        }
        let (beside, normals) = (self.vertices_beside(), self.vertex_normals()?);
        for vertex in selected.difference(&fixed) {
            let way = self.way_to_middle(*vertex, beside.get(*vertex))?;
            let way = mode.without_height(way, normals[*vertex]);
            made.vertices[*vertex] = vec3::add(self.vertices[*vertex], vec3::scale(way, strength));
        }
        Ok(made)
    }

    /// From a vertex to the middle of the vertices beside it.
    fn way_to_middle(
        &self,
        vertex: usize,
        beside: Option<&BTreeSet<usize>>,
    ) -> Result<[f64; 3], SubdError> {
        let near = beside.filter(|near| !near.is_empty()).ok_or_else(|| {
            let count = self.vertices.len();
            refused(format!("vertex {vertex}, expected less than {count}"))
        })?;
        let sum = near.iter().map(|at| self.vertices[*at]);
        let middle = vec3::scale(sum.fold([0.0; 3], vec3::add), 1.0 / near.len() as f64);
        Ok(vec3::sub(middle, self.vertices[vertex]))
    }

    fn fixed_vertices(&self) -> BTreeSet<usize> {
        let border = self.border().into_iter().flatten();
        let sharp = self.edge_creases.iter().filter(|(_, sharp)| **sharp > 0.0);
        let sharp = sharp.flat_map(|((a, b), _)| [*a, *b]);
        let points = self
            .vertex_creases
            .iter()
            .filter(|(_, sharp)| **sharp > 0.0);
        let points = points.map(|(vertex, _)| *vertex);
        border.chain(sharp).chain(points).collect()
    }

    pub(super) fn vertices_beside(&self) -> Vec<BTreeSet<usize>> {
        let mut beside = vec![BTreeSet::new(); self.vertices.len()];
        for [a, b] in self
            .faces
            .iter()
            .flat_map(|face| super::borders::face_edges(face))
        {
            beside[a].insert(b);
            beside[b].insert(a);
        }
        beside
    }
}

#[cfg(test)]
#[path = "smooth_tests.rs"]
mod tests;
