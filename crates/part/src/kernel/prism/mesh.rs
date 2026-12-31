// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbrep::{brep::BRepTool, topexp, topods::Shape, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::{Orientation, ShapeEnum};
use martensite_tkmath::{
    bnd::BoundingBox3,
    poly::{Triangulation, mesh_purpose},
};
use martensite_tkmesh::brep_mesh::{BRepMeshDiscretRoot, BRepMeshIncrementalMesh};
use martensite_tktopalgo::{brep_bnd_lib::BRepBndLib, brep_lib::BRepLibToolTriangulatedShape};
/// Relative chord-error floor as a fraction of bounding-box diagonal for large-scale display models.
/// Preserves `DISPLAY_MESH.chord_error` (0.002) for small parts (diagonal <= 4 units) while preventing
/// multi-million-triangle blowups on multi-metre surfacing models.
pub(crate) const DISPLAY_RELATIVE_CHORD_RATIO: f64 = 5e-4;
/// Above this bounding-box diagonal, relax angular deflection from 0.1 rad to 0.35 rad so
/// multi-span NURBS tensor-product grids (e.g. Rail/Skin panels) stay smooth and bounded.
const DISPLAY_LARGE_MODEL_DIAGONAL: f64 = 50.0;
const DISPLAY_LARGE_MODEL_ANGULAR_ERROR: f64 = 0.35;
/// Absolute display approximation limits in working units and radians; these are not modeling tolerances.
#[derive(Clone, Copy, Debug)]
pub struct PrismMeshOptions {
    pub chord_error: f64,
    pub angular_error: f64,
}
/// One oriented display triangle with optional analytical per-vertex unit normals.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DisplayTriangle {
    pub positions: [[f64; 3]; 3],
    pub normals: Option<[[f64; 3]; 3]>,
}
/// The lines of a cosmetic thread or of a mark on one face, by the reference key of the face.
/// Two triangles that follow each other are one quad of a line.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FaceLines {
    pub(crate) face: Vec<u8>,
    pub(crate) triangles: Vec<DisplayTriangle>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct PrismFaceMesh {
    pub role: PrismFaceRole,
    pub triangles: Vec<[[f64; 3]; 3]>,
    pub normals: Vec<[[f64; 3]; 3]>,
}
impl PrismFaceMesh {
    /// The face's outline, for display: facet sides only one of this face's facets uses.
    /// Example: `face.boundary_segments()` gives a square's four sides for its two triangles.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "an entry point of the kernel tests against the OCCT oracle"
        )
    )]
    pub fn boundary_segments(&self) -> Vec<[[f64; 3]; 2]> {
        boundary_segments(&self.triangles)
    }
}
pub(crate) fn boundary_segments(triangles: &[[[f64; 3]; 3]]) -> Vec<[[f64; 3]; 2]> {
    let key = |point: [f64; 3]| point.map(f64::to_bits);
    let mut uses = std::collections::HashMap::with_capacity(triangles.len().saturating_mul(3) / 2);
    for [a, b, c] in triangles {
        for (from, to) in [(a, b), (b, c), (c, a)] {
            let (low, high) = (key(*from).min(key(*to)), key(*from).max(key(*to)));
            uses.entry((low, high)).or_insert(([*from, *to], 0u32)).1 += 1;
        }
    }
    uses.into_values()
        .filter(|(_, count)| *count == 1)
        .map(|(segment, _)| segment)
        .collect()
}
/// Derived display geometry. Construction roles are not persistent pick references.
#[derive(Clone, Debug, PartialEq)]
pub struct PrismPresentation {
    pub faces: Vec<PrismFaceMesh>,
}
pub(super) fn derive_presentation(
    snapshot: &PrismProbeSnapshot,
    options: PrismMeshOptions,
) -> Result<PrismPresentation, String> {
    validate_options(options)?;
    let (shape, faces) = snapshot::copied_prism(&snapshot.shape, &snapshot.faces)
        .map_err(|cause| cause.to_string())?;
    mesh_shape(&shape, options)?;
    let body_faces = snapshot::BodyFaceIndex::new(&shape)?;
    let faces = faces
        .iter()
        .map(|(role, lineage)| {
            let body_face = body_faces
                .resolve(lineage)
                .map_err(|cause| format!("prism {role:?} face: {cause}"))?;
            face_mesh(*role, &body_face)
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(PrismPresentation { faces })
}
pub(crate) fn derive_shape_presentation(
    shape: &Shape,
    options: PrismMeshOptions,
) -> Result<PrismPresentation, String> {
    validate_options(options)?;
    mesh_shape(shape, options)?;
    let mut explorer = topexp::Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape)
        .map_err(|cause| format!("shape mesh explorer: {cause}"))?;
    let mut faces = Vec::new();
    while explorer.more() {
        let role = PrismFaceRole::ProfileEdge(faces.len() as u64);
        faces.push(face_mesh(role, explorer.current())?);
        explorer
            .next()
            .map_err(|cause| format!("shape mesh next face: {cause}"))?;
    }
    Ok(PrismPresentation { faces })
}
fn shape_diagonal(shape: &Shape) -> Option<f64> {
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add(shape, &mut bounds, false).ok()?;
    let sq = bounds.square_extent();
    if !sq.is_finite() || sq <= 0.0 {
        return None;
    }
    let diag = sq.sqrt();
    (diag.is_finite() && diag > 0.0).then_some(diag)
}
pub(crate) fn effective_chord_error(shape: &Shape, chord_error: f64) -> f64 {
    shape_diagonal(shape).map_or(chord_error, |diag| {
        chord_error.max(diag * DISPLAY_RELATIVE_CHORD_RATIO)
    })
}
fn effective_mesh_options(shape: &Shape, options: PrismMeshOptions) -> PrismMeshOptions {
    let Some(diag) = shape_diagonal(shape) else {
        return options;
    };
    let chord_error = options.chord_error.max(diag * DISPLAY_RELATIVE_CHORD_RATIO);
    let angular_error = if diag > DISPLAY_LARGE_MODEL_DIAGONAL
        || crate::kernel::checked_shape::has_high_span_bspline(shape)
    {
        options.angular_error.max(DISPLAY_LARGE_MODEL_ANGULAR_ERROR)
    } else {
        options.angular_error
    };
    PrismMeshOptions {
        chord_error,
        angular_error,
    }
}
/// The length of a body only permits more deviation, thus the mesh of plane facets needs no bounds.
/// They take 4 s for a million triangles (#4405).
fn has_display_mesh(body: &Shape, options: PrismMeshOptions) -> bool {
    let chord_error = options.chord_error;
    has_compatible_triangulation(body, chord_error)
        || has_compatible_triangulation(body, effective_chord_error(body, chord_error))
}
fn has_compatible_triangulation(shape: &Shape, max_deflection: f64) -> bool {
    let Ok(mut explorer) = topexp::Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape) else {
        return false;
    };
    let (mut any_face, limit) = (false, max_deflection * 1.05);
    while explorer.more() {
        any_face = true;
        if !face_has_compatible_mesh(explorer.current(), limit) || explorer.next().is_err() {
            return false;
        }
    }
    any_face
}

fn face_has_compatible_mesh(shape: &Shape, limit: f64) -> bool {
    let Ok(face) = martensite_tkbrep::topods::face(shape) else {
        return false;
    };
    let Ok((mesh_handle, _)) = BRepTool::triangulation(&face, mesh_purpose::NONE) else {
        return false;
    };
    mesh_handle.get().is_some_and(|m| {
        m.nb_triangles() > 0
            && m.deflection().is_finite()
            && (0.0..=limit).contains(&m.deflection())
    })
}

fn mesh_shape(shape: &Shape, options: PrismMeshOptions) -> Result<(), String> {
    let eff = effective_mesh_options(shape, options);
    let par = crate::kernel::checked_shape::kernel_parallel_enabled();
    let mesher =
        BRepMeshIncrementalMesh::with_shape(shape, eff.chord_error, false, eff.angular_error, par)
            .map_err(|e| {
                format!("prism mesh {options:?}: expected completed kernel meshing: {e}")
            })?;
    if !mesher.is_done() || mesher.get_status_flags() != 0 {
        let (done, flags) = (mesher.is_done(), mesher.get_status_flags());
        return Err(format!(
            "prism mesh done={done}, flags={flags}: expected completed meshing without defects"
        ));
    }
    Ok(())
}
fn validate_options(options: PrismMeshOptions) -> Result<(), String> {
    if !options.chord_error.is_finite()
        || options.chord_error <= 0.
        || !options.angular_error.is_finite()
        || options.angular_error <= 0.
    {
        return Err(format!(
            "prism mesh {options:?}: expected finite positive chord and angular errors"
        ));
    }
    Ok(())
}
fn face_mesh(role: PrismFaceRole, shape: &Shape) -> Result<PrismFaceMesh, String> {
    let shaded = face_display_triangles(shape, &format!("prism {role:?}"))?;
    let triangles = shaded.iter().map(|tri| tri.positions).collect();
    let normals = shaded
        .iter()
        .map(|tri| {
            tri.normals
                .unwrap_or_else(|| [flat_unit_normal(tri.positions); 3])
        })
        .collect();
    Ok(PrismFaceMesh {
        role,
        triangles,
        normals,
    })
}
fn face_display_triangles(shape: &Shape, context: &str) -> Result<Vec<DisplayTriangle>, String> {
    let face = martensite_tkbrep::topods::face(shape)
        .map_err(|e| format!("{context}: expected a face: {e}"))?;
    let (handle, loc) =
        BRepTool::triangulation(&face, mesh_purpose::NONE).map_err(|e| e.to_string())?;
    let missing = || format!("{context}: expected a kernel face triangulation");
    if handle.get().is_none() {
        return Err(missing());
    }
    BRepLibToolTriangulatedShape::compute_normals(&face, &handle)
        .map_err(|e| format!("{context}: expected face triangulation normals: {e}"))?;
    let mesh = handle.get().ok_or_else(missing)?;
    require_face_mesh(mesh, context)?;
    let (trsf, orient) = (loc.transformation(), shape.orientation());
    (1..=mesh.nb_triangles())
        .map(|i| triangle_with_normals(mesh, i, orient, trsf))
        .collect()
}
fn require_face_mesh(mesh: &Triangulation, context: &str) -> Result<(), String> {
    if mesh.nb_triangles() <= 0 {
        return Err(format!(
            "{context} triangles={}: expected nonempty face mesh",
            mesh.nb_triangles()
        ));
    }
    Ok(())
}

pub(super) fn body_face_triangles(
    source: &Shape,
    options: PrismMeshOptions,
) -> Result<Vec<Vec<[[f64; 3]; 3]>>, String> {
    Ok(body_face_display_triangles(source, options)?
        .into_iter()
        .map(|face| face.into_iter().map(|tri| tri.positions).collect())
        .collect())
}

pub(crate) fn body_face_display_triangles(
    source: &Shape,
    options: PrismMeshOptions,
) -> Result<Vec<Vec<DisplayTriangle>>, String> {
    validate_options(options)?;
    let owned_copy;
    let shape =
        if has_display_mesh(source, options) {
            source
        } else {
            owned_copy = copy_and_mesh_shape(source, options, "display body")?;
            &owned_copy
        };
    collect_body_face_triangles(shape)
}

fn copy_and_mesh_shape(
    source: &Shape,
    options: PrismMeshOptions,
    label: &str,
) -> Result<Shape, String> {
    let mut copier =
        crate::kernel::checked_shape::copy_shape(source, label).map_err(|c| c.to_string())?;
    let copy = copier.shape().map_err(|c| c.to_string())?.clone();
    mesh_shape(&copy, options)?;
    Ok(copy)
}

fn collect_body_face_triangles(shape: &Shape) -> Result<Vec<Vec<DisplayTriangle>>, String> {
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Face, &mut faces).map_err(|c| c.to_string())?;
    let mut triangles = Vec::with_capacity(faces.extent());
    for i in 1..=faces.extent() {
        let face = faces.find_key(i).map_err(|c| c.to_string())?;
        triangles.push(face_display_triangles(face, "display body face")?);
    }
    if triangles.is_empty() {
        return Err("display body triangles 0: expected a nonempty solid mesh".into());
    }
    Ok(triangles)
}

pub(super) fn named_face_boundaries(
    body: &Shape,
    faces: &[Shape],
    options: PrismMeshOptions,
) -> Result<Vec<[[f64; 3]; 2]>, String> {
    Ok(named_face_display_triangles(body, faces, options, false)?
        .iter()
        .flat_map(|triangles| {
            let positions: Vec<[[f64; 3]; 3]> = triangles.iter().map(|t| t.positions).collect();
            boundary_segments(&positions)
        })
        .collect())
}

pub(super) fn named_face_display_triangles(
    body: &Shape,
    faces: &[Shape],
    options: PrismMeshOptions,
    complete: bool,
) -> Result<Vec<Vec<DisplayTriangle>>, String> {
    validate_options(options)?;
    let owned_copy;
    let (shape, target_faces) =
        if has_display_mesh(body, options) {
            (body, faces.to_vec())
        } else {
            let (copy, copied) = copy_and_mesh_named_faces(body, faces, options)?;
            owned_copy = copy;
            (&owned_copy, copied)
        };
    collect_named_face_triangles(shape, &target_faces, complete)
}

fn copy_and_mesh_named_faces(
    body: &Shape,
    faces: &[Shape],
    options: PrismMeshOptions,
) -> Result<(Shape, Vec<Shape>), String> {
    let mut copier = crate::kernel::checked_shape::copy_shape(body, "named face display")
        .map_err(|c| c.to_string())?;
    let copied = faces
        .iter()
        .map(|f| copied_unique_face(&mut copier, f))
        .collect::<Result<Vec<_>, _>>()?;
    let copy = copier.shape().map_err(|c| c.to_string())?.clone();
    mesh_shape(&copy, options)?;
    Ok((copy, copied))
}

fn copied_unique_face(
    copier: &mut martensite_tktopalgo::brep_builder_api::BRepBuilderAPICopy,
    face: &Shape,
) -> Result<Shape, String> {
    let mapped = copier.modified(face).map_err(|c| c.to_string())?;
    if mapped.len() != 1 {
        return Err(format!(
            "named face copies {}: expected one face",
            mapped.len()
        ));
    }
    Ok(mapped.first().expect("one verified face").clone())
}

fn collect_named_face_triangles(
    shape: &Shape,
    target_faces: &[Shape],
    complete: bool,
) -> Result<Vec<Vec<DisplayTriangle>>, String> {
    let body_faces = snapshot::BodyFaceIndex::new(shape)?;
    if complete && target_faces.len() != body_faces.count() {
        let (n, m) = (target_faces.len(), body_faces.count());
        return Err(format!(
            "named display faces {n}, body faces {m}: expected one name per face"
        ));
    }
    let mut used = vec![false; body_faces.count() + 1];
    target_faces
        .iter()
        .map(|f| resolve_unique_face_triangles(&body_faces, f, &mut used))
        .collect()
}

fn resolve_unique_face_triangles(
    body_faces: &snapshot::BodyFaceIndex,
    face: &Shape,
    used: &mut [bool],
) -> Result<Vec<DisplayTriangle>, String> {
    let face = body_faces.resolve(face)?;
    let index = body_faces.index(&face);
    if std::mem::replace(&mut used[index], true) {
        return Err(format!(
            "named display face {index}: expected a unique face identity"
        ));
    }
    face_display_triangles(&face, "named display face")
}

fn triangle_with_normals(
    mesh: &Triangulation,
    index: i32,
    orientation: Orientation,
    transform: martensite_tkmath::gp::Transform3,
) -> Result<DisplayTriangle, String> {
    let (a, b, c) = mesh.triangle(index).map_err(|e| e.to_string())?.get();
    let indices = oriented_indices([a, b, c], orientation)?;
    let mut positions = [[0.; 3]; 3];
    for (v, node) in positions.iter_mut().zip(indices) {
        *v = transformed_node(mesh, node, transform)?;
    }
    let reversed = orientation == Orientation::Reversed;
    let normals = Some(triangle_normals(
        mesh, indices, reversed, transform, positions,
    ));
    Ok(DisplayTriangle { positions, normals })
}
fn triangle_normals(
    mesh: &Triangulation,
    indices: [i32; 3],
    reversed: bool,
    transform: martensite_tkmath::gp::Transform3,
    positions: [[f64; 3]; 3],
) -> [[f64; 3]; 3] {
    let fallback = flat_unit_normal(positions);
    indices.map(|node| transformed_normal(mesh, node, reversed, transform).unwrap_or(fallback))
}
fn transformed_normal(
    mesh: &Triangulation,
    index: i32,
    reversed: bool,
    transform: martensite_tkmath::gp::Transform3,
) -> Option<[f64; 3]> {
    let mut direction = mesh.normal(index).ok()?;
    if reversed {
        direction.reverse();
    }
    let direction = direction.transformed(transform);
    let normal = [direction.x(), direction.y(), direction.z()];
    let length = (normal[0] * normal[0] + normal[1] * normal[1] + normal[2] * normal[2]).sqrt();
    (length.is_finite() && length > crate::tolerances::SINGULARITY_TOL)
        .then(|| normal.map(|v| v / length))
}
fn flat_unit_normal([a, b, c]: [[f64; 3]; 3]) -> [f64; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let length = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if length.is_finite() && length > crate::tolerances::SINGULARITY_TOL {
        n.map(|value| value / length)
    } else {
        [0., 0., 1.]
    }
}

pub(super) fn oriented_indices(
    [a, b, c]: [i32; 3],
    orientation: Orientation,
) -> Result<[i32; 3], String> {
    let indices = match orientation {
        Orientation::Forward => [a, b, c],
        Orientation::Reversed => [a, c, b],
        other => {
            return Err(format!(
                "prism face orientation {other:?}: expected forward or reversed presentation"
            ));
        }
    };
    Ok(indices)
}
fn transformed_node(
    mesh: &Triangulation,
    index: i32,
    transform: martensite_tkmath::gp::Transform3,
) -> Result<[f64; 3], String> {
    let point = mesh
        .node(index)
        .map_err(|error| error.to_string())?
        .transformed(transform);
    let vertex = [point.x(), point.y(), point.z()];
    if vertex.iter().any(|value| !value.is_finite()) {
        return Err(format!(
            "prism mesh node {index} {vertex:?}: expected finite transformed coordinates"
        ));
    }
    Ok(vertex)
}

#[cfg(test)]
#[path = "mesh_boundary_tests_tests.rs"]
mod boundary_tests;
