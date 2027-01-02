// SPDX-License-Identifier: GPL-2.0-only
//! The mesh of a NURBS surface or of a trimmed sheet at the display tolerance (#4405).

use super::{patch_to_triangle_mesh, sample_patch_grid};
use crate::{
    feature::non_parametric_base::BrepBodyModel,
    kernel::{
        TransientBrepRegistry,
        prism::mesh::{DISPLAY_RELATIVE_CHORD_RATIO, effective_chord_error},
    },
    surfacing::{
        mesh::{TriangleMesh, canonical_edge, weld_duplicate_vertices},
        primary_surfaces::{NurbsSurfacePatch, vec_dist},
    },
    tolerances::{DEFAULT_DISPLAY_CHORDAL_TOL_CM, GEOMETRIC_COINCIDENCE_TOL},
};
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Face, Shape},
};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkmath::poly::{Triangulation, mesh_purpose};
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use std::collections::BTreeMap;

/// Largest angle in radians between the normals of two triangles side by side.
const ANGULAR_ERROR: f64 = 0.25;
/// A flat face needs two triangles only, but a smooth step or a fit of a surface needs points inside.
const FEWEST_POINTS: usize = 64;

/// Lines of a grid in each direction, at least and at most.
const LINES: [usize; 2] = [8, 512];

/// A grid of triangles on an untrimmed surface. The lines go along the parameters, and there are as
/// many as the chordal tolerance of the display needs.
///
/// # Example
/// `let mesh = mesh_of_patch(&patch);`
pub(super) fn mesh_of_patch(patch: &NurbsSurfacePatch) -> TriangleMesh {
    let coarse = patch_to_triangle_mesh(patch, LINES[0], LINES[0]);
    let axes = 0..3;
    let sizes = axes.map(|axis| {
        let places = coarse.vertices.iter().map(|point| point[axis]);
        let (low, high) = places.fold((f64::MAX, f64::MIN), |(low, high), at| {
            (low.min(at), high.max(at))
        });
        high - low
    });
    let diagonal = sizes.fold(0.0, f64::hypot);
    let chord = DEFAULT_DISPLAY_CHORDAL_TOL_CM.max(diagonal * DISPLAY_RELATIVE_CHORD_RATIO);
    let [across_u, across_v] = lines_for_chord(patch, chord);
    patch_to_triangle_mesh(patch, across_u, across_v)
}

/// The number of lines in each direction at which no chord is farther than `chord` from the surface.
fn lines_for_chord(patch: &NurbsSurfacePatch, chord: f64) -> [usize; 2] {
    let mut lines = [LINES[0]; 2];
    loop {
        let gaps = largest_gaps(patch, lines);
        let is_rough = |axis: usize| gaps[axis] > chord / 2.0 && lines[axis] < LINES[1];
        let rough = [is_rough(0), is_rough(1)];
        if rough == [false; 2] {
            return lines;
        }
        lines = [0, 1].map(|axis| lines[axis] << usize::from(rough[axis]));
    }
}

/// Largest distance from the middle of a chord to the surface, for chords along U and along V.
fn largest_gaps(patch: &NurbsSurfacePatch, [nu, nv]: [usize; 2]) -> [f64; 2] {
    // The odd lines of this grid are the middles of the cells.
    let (rows, columns) = (2 * nu - 1, 2 * nv - 1);
    let points = sample_patch_grid(patch, rows, columns);
    let at = |i: usize, j: usize| points[i * columns + j];
    let mut gaps = [0.0_f64; 2];
    for i in 0..rows {
        for j in 0..columns {
            if i % 2 == 1 {
                gaps[0] = gaps[0].max(chord_gap([at(i - 1, j), at(i + 1, j)], at(i, j)));
            }
            if j % 2 == 1 {
                gaps[1] = gaps[1].max(chord_gap([at(i, j - 1), at(i, j + 1)], at(i, j)));
            }
        }
    }
    gaps
}

/// Distance from `middle` to the middle of the chord between `ends`.
fn chord_gap(ends: [[f64; 3]; 2], middle: [f64; 3]) -> f64 {
    let half = std::array::from_fn(|axis| (ends[0][axis] + ends[1][axis]) / 2.0);
    vec_dist(half, middle)
}

/// Triangles that follow the faces of `body` inside their trims. No triangle is farther from the
/// surface than the chordal tolerance of the display, and faces that touch have common vertices.
///
/// # Example
/// `let mesh = mesh_of_sheet(&trimmed)?;`
pub(super) fn mesh_of_sheet(body: &BrepBodyModel) -> Result<TriangleMesh, String> {
    let mut registry = TransientBrepRegistry::new();
    let made = registry.create_from_model_definition(body)?;
    if let Some(issue) = made.issues.iter().flatten().next() {
        return Err(format!(
            "sheet to mesh at {}: {}",
            issue.path, issue.problem
        ));
    }
    let shape = registry.shape(made.handle)?;
    mesh_faces(shape)?;
    let mesh = triangles_of_faces(shape)?;
    weld_duplicate_vertices(&mesh, GEOMETRIC_COINCIDENCE_TOL).map_err(|cause| cause.to_string())
}

fn mesh_faces(shape: &Shape) -> Result<(), String> {
    let chord = effective_chord_error(shape, DEFAULT_DISPLAY_CHORDAL_TOL_CM);
    let mesher = BRepMeshIncrementalMesh::with_shape(shape, chord, false, ANGULAR_ERROR, false)
        .map_err(|cause| format!("sheet to mesh with a chord of {chord} cm: {cause}"))?;
    if mesher.is_done() {
        return Ok(());
    }
    Err(format!(
        "sheet to mesh with a chord of {chord} cm: no triangles"
    ))
}

/// The triangles of one face in the parameters of its surface.
struct FaceMesh {
    face: Face,
    parameters: Vec<[f64; 2]>,
    triangles: Vec<[usize; 3]>,
}

impl FaceMesh {
    fn read(shape: &Shape) -> Result<Self, String> {
        let face = topods::face(shape).map_err(|cause| cause.to_string())?;
        let found = BRepTool::triangulation(&face, mesh_purpose::NONE);
        let (facets, _) = found.map_err(|cause| cause.to_string())?;
        let facets = facets
            .get()
            .ok_or("sheet to mesh: a face has no triangles")?;
        let nodes = 1..=facets.nb_nodes();
        let parameters = nodes.map(|index| facets.uv_node(index).map(|uv| [uv.x(), uv.y()]));
        let parameters = parameters.collect::<Result<_, _>>();
        Ok(Self {
            face: face.to_face(),
            parameters: parameters.map_err(|cause| cause.to_string())?,
            triangles: corners_of(facets, shape.orientation() == Orientation::Reversed)?,
        })
    }

    /// Divide each triangle into four. The new corners are at the middles of the sides.
    fn divide(&mut self) {
        let mut middles = BTreeMap::new();
        let old = std::mem::take(&mut self.triangles);
        for [a, b, c] in old {
            let [ab, bc, ca] =
                [(a, b), (b, c), (c, a)].map(|(from, to)| self.middle(&mut middles, from, to));
            self.triangles
                .extend([[a, ab, ca], [ab, b, bc], [ca, bc, c], [ab, bc, ca]]);
        }
    }

    fn middle(&mut self, middles: &mut Middles, from: usize, to: usize) -> usize {
        let [a, b] = [from, to].map(|index| self.parameters[index]);
        *middles.entry(canonical_edge(from, to)).or_insert_with(|| {
            self.parameters
                .push([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]);
            self.parameters.len() - 1
        })
    }

    /// Put the corners on the surface, and add the triangles to `mesh`.
    fn append_to(&self, mesh: &mut TriangleMesh) -> Result<(), String> {
        let surface = BRepTool::surface(&self.face).map_err(|cause| cause.to_string())?;
        let surface = surface
            .get()
            .ok_or("sheet to mesh: a face has no surface")?;
        let first = mesh.vertices.len();
        for [u, v] in &self.parameters {
            let point = surface.value(*u, *v).map_err(|cause| cause.to_string())?;
            mesh.vertices.push([point.x(), point.y(), point.z()]);
        }
        let shifted = self.triangles.iter();
        mesh.triangles
            .extend(shifted.map(|corners| corners.map(|index| first + index)));
        Ok(())
    }
}

/// Index of the corner at the middle of each side.
type Middles = BTreeMap<(usize, usize), usize>;

fn corners_of(facets: &Triangulation, is_reversed: bool) -> Result<Vec<[usize; 3]>, String> {
    let corners = (1..=facets.nb_triangles()).map(|index| {
        let triangle = facets.triangle(index).map_err(|cause| cause.to_string())?;
        let (a, b, c) = triangle.get();
        let ordered = if is_reversed { [a, c, b] } else { [a, b, c] };
        // The kernel counts nodes from 1.
        Ok(ordered.map(|node| node as usize - 1))
    });
    corners.collect()
}

fn triangles_of_faces(shape: &Shape) -> Result<TriangleMesh, String> {
    let faces = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape);
    let faces = faces.map_err(|cause| cause.to_string())?;
    let parts = faces.map(|face| FaceMesh::read(&face));
    let mut parts = parts.collect::<Result<Vec<_>, _>>()?;
    // The middles of a common side of two faces can be apart, thus only one face is divided.
    if let [only] = parts.as_mut_slice() {
        while only.parameters.len() < FEWEST_POINTS {
            only.divide();
        }
    }
    join(&parts)
}

fn join(parts: &[FaceMesh]) -> Result<TriangleMesh, String> {
    let mut mesh = TriangleMesh {
        vertices: Vec::new(),
        triangles: Vec::new(),
    };
    for part in parts {
        part.append_to(&mut mesh)?;
    }
    Ok(mesh)
}

#[cfg(test)]
#[path = "surface_mesh_tests.rs"]
mod tests;
