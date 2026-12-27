// SPDX-License-Identifier: GPL-2.0-only
//! Meshes a body for display when the mesher refuses one of its faces (#4467).
use super::*;

/// The parts of the chord error for a face without triangles, from the first attempt to the last.
const FINER: [f64; 2] = [0.2, 0.04];

/// Meshes `shape`. A face that gets no triangles is meshed again alone, with a smaller chord error.
/// The result is an error only if no face has triangles.
/// Example: `mesh_for_display(&body, options)?`.
pub(super) fn mesh_for_display(shape: &Shape, options: PrismMeshOptions) -> Result<(), String> {
    let whole = mesh_shape(shape, options);
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shape, ShapeEnum::Face, &mut faces)
        .map_err(|cause| cause.to_string())?;
    let options = effective_mesh_options(shape, options);
    let mut is_any_shown = false;
    for index in 1..=faces.extent() {
        let face = faces.find_key(index).map_err(|cause| cause.to_string())?;
        is_any_shown |= has_triangles(face) || mesh_face_again(face, options);
    }
    // The mesher can also give no triangles and no status flag.
    let refused = || {
        let cause = whole.err();
        cause.unwrap_or_else(|| format!("prism mesh {options:?}: expected a face with triangles"))
    };
    is_any_shown.then_some(()).ok_or_else(refused)
}

fn mesh_face_again(face: &Shape, options: PrismMeshOptions) -> bool {
    FINER.iter().any(|part| {
        let chord_error = options.chord_error * part;
        let finer = PrismMeshOptions {
            chord_error,
            ..options
        };
        // The triangles show if the attempt was sufficient, thus the status has no use here.
        let _ = run_mesher(face, finer);
        has_triangles(face)
    })
}

/// True if the mesher gave triangles to `face`.
/// Example: `faces.iter().filter(|face| has_triangles(face))`.
pub(super) fn has_triangles(face: &Shape) -> bool {
    let Ok(face) = martensite_tkbrep::topods::face(face) else {
        return false;
    };
    BRepTool::triangulation(&face, mesh_purpose::NONE)
        .is_ok_and(|(mesh, _)| mesh.get().is_some_and(|mesh| mesh.nb_triangles() > 0))
}

#[cfg(test)]
#[path = "retry_tests.rs"]
mod tests;
