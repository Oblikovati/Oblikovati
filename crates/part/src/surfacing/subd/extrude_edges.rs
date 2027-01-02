// SPDX-License-Identifier: GPL-2.0-only
//! Border edges of a cage that move away from it and leave new faces (#4405).
use super::{
    CageExtrusion, SubdCage, SubdError,
    cage::polygon_area_vector,
    canonical_edge,
    chains::{Edge, chains_of, refused},
};
use crate::{
    surfacing::curve_tools::GEOM_EPS,
    tolerances::{DIRECTION_TOL, SQUARED_LENGTH_TOL},
    vec3,
};
use std::collections::BTreeMap;

impl SubdCage {
    /// Make a face from each border edge. `is_new_body` gives only these faces.
    ///
    /// Example: `let made = cage.extruded_edges(&[[0, 1]], extrusion, false)?;`
    pub(crate) fn extruded_edges(
        &self,
        edges: &[Edge],
        extrusion: CageExtrusion,
        is_new_body: bool,
    ) -> Result<SubdCage, SubdError> {
        let mut made = self.clone();
        let mut strips = Vec::new();
        for group in self.edge_groups(edges, extrusion.together)? {
            let step = extrusion.step(self.edge_normal(&group)?)?;
            let base = is_new_body.then(|| made.copied_ends(&group, [0.0; 3]));
            let moved = made.copied_ends(&group, step);
            let start = |vertex: &usize| base.as_ref().map_or(*vertex, |base| base[vertex]);
            let sides = group.iter();
            strips.extend(sides.map(|[a, b]| vec![start(b), start(a), moved[a], moved[b]]));
        }
        let old = if is_new_body { &[][..] } else { &self.faces };
        let made = made.with_faces([old, &strips].concat())?;
        made.check_fans().map(|()| made)
    }

    /// The edges in the direction of their faces, in connected groups or each alone.
    fn edge_groups(&self, edges: &[Edge], together: bool) -> Result<Vec<Vec<Edge>>, SubdError> {
        let directed = self.border_edges(edges)?;
        if !together {
            return Ok(directed.into_iter().map(|edge| vec![edge]).collect());
        }
        let chains = chains_of(&directed)?.into_iter();
        let own = |vertices: Vec<usize>| {
            let edges = directed.iter().copied();
            edges.filter(|[a, _]| vertices.contains(a)).collect()
        };
        Ok(chains.map(|chain| own(chain.vertices)).collect())
    }

    /// A third face cannot start at an edge between two faces.
    fn border_edges(&self, edges: &[Edge]) -> Result<Vec<Edge>, SubdError> {
        if edges.is_empty() {
            return Err(refused("0 edges, expected 1 or more".into()));
        }
        let border = self.border();
        let directed = edges.iter().map(|[a, b]| {
            let found = [[*a, *b], [*b, *a]]
                .into_iter()
                .find(|edge| border.contains(edge));
            let reason =
                || format!("edge {a}-{b} is between two faces, expected one of the border");
            found.ok_or_else(|| refused(reason()))
        });
        directed.collect()
    }

    /// The normal of the plane of the edges, on the side to which their faces look. Edges on one
    /// line have the normal of their faces.
    fn edge_normal(&self, edges: &[Edge]) -> Result<[f64; 3], SubdError> {
        let faces = edges.iter().filter_map(|edge| self.face_along(*edge));
        let faces = faces.map(|face| polygon_area_vector(&self.faces[face], &self.vertices));
        let side = faces.fold([0.0; 3], vec3::add);
        let normal = match self.area_in(edges) {
            None => side,
            Some(area) if vec3::dot(area, side) < 0.0 => vec3::scale(area, -1.0),
            Some(area) => area,
        };
        vec3::normalize(normal, SQUARED_LENGTH_TOL).ok_or_else(|| {
            refused(format!(
                "the edges {edges:?} have no common normal, expected a direction"
            ))
        })
    }

    /// Two times the area that the edges go around, or nothing for edges on one line.
    fn area_in(&self, edges: &[Edge]) -> Option<[f64; 3]> {
        let origin = self.vertices[edges[0][0]];
        let arm = |vertex: usize| vec3::sub(self.vertices[vertex], origin);
        let areas = edges.iter().map(|[a, b]| vec3::cross(arm(*a), arm(*b)));
        let area = areas.fold([0.0; 3], vec3::add);
        let sizes = edges.iter().map(|[a, _]| vec3::norm_sq(arm(*a)));
        let smallest = GEOM_EPS.max(DIRECTION_TOL * sizes.fold(0.0, f64::max));
        (vec3::norm(area) > smallest).then_some(area)
    }

    /// New vertices at `step` from the ends of the edges; each old number with its new one.
    fn copied_ends(&mut self, edges: &[Edge], step: [f64; 3]) -> BTreeMap<usize, usize> {
        let mut made = BTreeMap::new();
        for vertex in edges.iter().flatten() {
            made.entry(*vertex).or_insert_with(|| {
                self.vertices.push(vec3::add(self.vertices[*vertex], step));
                self.vertices.len() - 1
            });
        }
        self.copy_edge_creases(edges, &made);
        made
    }

    fn copy_edge_creases(&mut self, edges: &[Edge], made: &BTreeMap<usize, usize>) {
        for [a, b] in edges {
            if let Some(sharp) = self.edge_creases.get(&canonical_edge(*a, *b)) {
                let copy = canonical_edge(made[a], made[b]);
                self.edge_creases.insert(copy, *sharp);
            }
        }
    }
}

#[cfg(test)]
#[path = "extrude_edges_tests.rs"]
mod tests;
