// SPDX-License-Identifier: GPL-2.0-only
//! The mesh that a smooth, reduce, hole-fill, or offset operation makes (#4258, #4395).
use super::{
    BOTH_PIECES, MeshToolInputs, SurfacingMeshKind,
    last_mesh_edit::{LastMeshEdit, MeasuredMesh, MeshEditKey},
};
use crate::{
    surfacing::{
        mesh::{
            HoleFillReport, MeshBridge, PatchShape, Rays, SmoothLimits, TriangleMesh, aligned_mesh,
            bridged_mesh, curve_path, cut_mesh, decimate_mesh_shortest_edge, divided_mesh,
            fill_boundary_holes, joined_meshes, mended_mesh, mesh_deviation, mesh_offset,
            mesh_offset_shell, patched_holes, projected_along, reduced_within, reversed_shells,
            smoothed_mesh, stitch_borders, taubin_smooth_mesh, vertices_at_places,
            weld_duplicate_vertices,
        },
        primary_surfaces::PrimarySurfaceError,
    },
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use std::{fmt::Display, sync::Arc};

/// The `iterations` of an offset that makes a closed mesh. A file from before has 0, and keeps the
/// offset surface only.
pub(crate) const OFFSET_SHELL: u32 = 1;

/// The `factor` of a hole fill with triangles between the points of the border only. The values 1
/// and 2 in old files are a smoothing after the fill.
pub(crate) const FLAT_PATCH: f64 = 3.0;

type EditedMesh = Result<TriangleMesh, PrimarySurfaceError>;

fn refused(cause: impl Display) -> PrimarySurfaceError {
    PrimarySurfaceError::InvalidInput(cause.to_string())
}

/// The mesh that the tool `kind` makes from `mesh`.
///
/// Example: `let smooth = edited_mesh(SurfacingMeshKind::MeshSmooth, &mesh, (4, 0.5), &inputs)?;`
pub(crate) fn edited_mesh(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    (iterations, factor): (u32, f64),
    inputs: &MeshToolInputs,
) -> EditedMesh {
    let made = measured_edit(kind, mesh, (iterations, factor), inputs)?;
    Ok(match Arc::try_unwrap(made) {
        Ok(only) => only.mesh,
        Err(kept) => kept.mesh.clone(),
    })
}

/// [`edited_mesh`] with the deviation that the tool measured. The panel asks for the result of the
/// preview again, and then it is the kept one.
///
/// Example: `let made = measured_edit(kind, &mesh, (0, 0.005), &inputs)?;`
pub(crate) fn measured_edit(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    numbers: (u32, f64),
    inputs: &MeshToolInputs,
) -> Result<Arc<MeasuredMesh>, PrimarySurfaceError> {
    static LAST_EDIT: LastMeshEdit = LastMeshEdit::new();
    let key = MeshEditKey {
        kind,
        mesh,
        numbers,
        inputs,
    };
    LAST_EDIT.get_or_make(key, || make_edit(&key))
}

fn make_edit(key: &MeshEditKey<'_>) -> Result<MeasuredMesh, PrimarySurfaceError> {
    if key.kind != SurfacingMeshKind::MeshReduce {
        let mesh = new_edit(key.kind, key.mesh, key.numbers, key.inputs)?;
        let deviation = None;
        return Ok(MeasuredMesh { mesh, deviation });
    }
    let welded = weld_duplicate_vertices(key.mesh, GEOMETRIC_COINCIDENCE_TOL).map_err(refused)?;
    let (mesh, deviation) = reduced_mesh(&welded, key.numbers, key.inputs.percent)?;
    Ok(MeasuredMesh { mesh, deviation })
}

fn new_edit(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    (iterations, factor): (u32, f64),
    inputs: &MeshToolInputs,
) -> EditedMesh {
    use SurfacingMeshKind as K;
    let welded = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL).map_err(refused)?;
    match kind {
        K::MeshSmooth => smooth(&welded, (iterations, factor), &inputs.smooth),
        K::MeshHoleFill => fill_holes(&welded, iterations, factor),
        K::MeshOffset => offset(&welded, iterations, factor),
        K::MeshWeld => weld(&welded, factor),
        K::MeshStitch => stitch_borders(&welded, factor).map_err(refused),
        K::MeshMerge => Ok(welded),
        K::MeshRepair if inputs.only_check => Ok(mesh.clone()),
        K::MeshBridge | K::MeshPosition => from_source(mesh, &welded, inputs),
        _ => edited_by_inputs(kind, &welded, factor, inputs),
    }
}

fn edited_by_inputs(
    kind: SurfacingMeshKind,
    welded: &TriangleMesh,
    factor: f64,
    inputs: &MeshToolInputs,
) -> EditedMesh {
    use SurfacingMeshKind as K;
    match kind {
        K::MeshReverse => reversed_shells(welded, inputs.shell).map_err(refused),
        K::MeshRepair => Ok(mended_mesh(welded, inputs.unfolds)),
        K::MeshPatch => patch(welded, factor, inputs),
        K::MeshCut => cut_piece(welded, inputs),
        K::MeshSubset => subset_piece(welded, inputs),
        _ => Err(refused(format!("{kind:?}: expected a mesh edit"))),
    }
}

fn patch(mesh: &TriangleMesh, longest: f64, inputs: &MeshToolInputs) -> EditedMesh {
    patched_holes(mesh, (longest, inputs.tolerance), &inputs.borders).map_err(refused)
}

/// The tools that use the vertices of the source. A position changes only their places.
fn from_source(
    source: &TriangleMesh,
    welded: &TriangleMesh,
    inputs: &MeshToolInputs,
) -> EditedMesh {
    match &inputs.position {
        Some(position) => aligned_mesh(source, position).map_err(refused),
        None => bridge(source, welded, inputs),
    }
}

/// The runs have the numbers of the source, and its welded copy can have fewer vertices.
fn bridge(source: &TriangleMesh, welded: &TriangleMesh, inputs: &MeshToolInputs) -> EditedMesh {
    let bridge = inputs.bridge.as_ref();
    let bridge =
        bridge.ok_or_else(|| refused("mesh bridge: expected two runs or a target, got none"))?;
    let own = |run: &[usize]| vertices_at_places(source, run, welded).map_err(refused);
    let bridge = MeshBridge {
        first: own(&bridge.first)?,
        second: own(&bridge.second)?,
        spans: bridge.spans,
    };
    bridged_mesh(welded, &bridge).map_err(refused)
}

/// The region of the mesh that a cut keeps.
fn cut_piece(mesh: &TriangleMesh, inputs: &MeshToolInputs) -> EditedMesh {
    let curve = inputs.curve.as_ref();
    let curve = curve.ok_or_else(|| refused("mesh cut: expected a curve, got none"))?;
    let on_mesh = match inputs.direction {
        Some(way) => projected_along(mesh, &curve_path(curve), Rays::Along(way)),
        None if curve.degree == 1 => vec![curve.control_points.clone()],
        None => {
            let expected = "expected a curve of degree 1, or a direction";
            let cause = format!("mesh cut: {expected}, got degree {}", curve.degree);
            return Err(refused(cause));
        }
    };
    chosen_piece(cut_mesh(mesh, &on_mesh).map_err(refused)?, inputs.piece)
}

/// The selected triangles, or the other ones.
fn subset_piece(mesh: &TriangleMesh, inputs: &MeshToolInputs) -> EditedMesh {
    let region = inputs.region.as_ref();
    let region = region.ok_or_else(|| refused("mesh subset: expected a region, got none"))?;
    chosen_piece(divided_mesh(mesh, region).map_err(refused)?, inputs.piece)
}

fn chosen_piece([first, rest]: [TriangleMesh; 2], piece: usize) -> EditedMesh {
    match piece {
        0 => Ok(first),
        1 => Ok(rest),
        BOTH_PIECES => Ok(joined_meshes(&[first, rest])),
        other => Err(refused(format!(
            "mesh part: expected piece 0 or 1, or no piece, got {other}"
        ))),
    }
}

/// A weld that changes nothing is refused, because the user would think that it closed a seam.
fn weld(mesh: &TriangleMesh, tolerance: f64) -> EditedMesh {
    let welded = weld_duplicate_vertices(mesh, tolerance).map_err(refused)?;
    match welded.vertices.len() < mesh.vertices.len() {
        true => Ok(welded),
        false => Err(refused(format!(
            "mesh weld: no vertices were welded, expected vertices at most {tolerance} cm apart"
        ))),
    }
}

/// Reduce to a number of triangles, to a part of them, or as far as the deviation in cm permits. The
/// deviation is a limit for the part too.
///
/// The second value is the measured deviation, when the limit needed it. For a million triangles it
/// takes more time than the reduction, thus the report of the panel uses it again.
///
/// Example: `let (light, deviation) = reduced_mesh(&mesh, (0, 0.005), 10)?;`
fn reduced_mesh(
    mesh: &TriangleMesh,
    (triangles, deviation): (u32, f64),
    percent: u32,
) -> Result<(TriangleMesh, Option<f64>), PrimarySurfaceError> {
    let to_count = |count: usize| decimate_mesh_shortest_edge(mesh, count.max(4)).map_err(refused);
    if deviation <= 0.0 {
        return to_count(triangles as usize).map(|reduced| (reduced, None));
    }
    if percent > 0 {
        let reduced = to_count((mesh.triangles.len() * percent as usize).div_ceil(100))?;
        let measured = mesh_deviation(mesh, &reduced);
        if measured <= deviation {
            return Ok((reduced, Some(measured)));
        }
    }
    let (reduced, measured) = reduced_within(mesh, deviation).map_err(refused)?;
    Ok((reduced, Some(measured)))
}

fn offset(mesh: &TriangleMesh, output: u32, distance: f64) -> EditedMesh {
    let made = match output {
        OFFSET_SHELL => mesh_offset_shell(mesh, distance),
        _ => mesh_offset(mesh, distance),
    };
    made.map_err(refused)
}

fn smooth(
    mesh: &TriangleMesh,
    (iterations, factor): (u32, f64),
    limits: &SmoothLimits,
) -> EditedMesh {
    let lambda = match factor > 0.0 && factor < 1.0 {
        true => factor,
        false => 0.5,
    };
    let steps = (iterations as usize).max(1);
    let passes = ([lambda, -(lambda + 0.03)], steps);
    smoothed_mesh(mesh, passes, limits).map_err(refused)
}

/// Why each hole stays open; a mesh without a hole in the limit has no reasons.
fn no_hole_filled(reasons: &[String], max_edges: u32) -> String {
    match (reasons, max_edges) {
        ([], 0) => "mesh hole fill: expected an open hole, got a mesh without one".into(),
        ([], limit) => format!("mesh hole fill: expected a hole with at most {limit} edges"),
        _ => format!("mesh hole fill: no hole is filled: {}", reasons.join("; ")),
    }
}

/// Fill the holes. A mesh in which each hole stays open is refused with the reasons.
fn fill_holes(mesh: &TriangleMesh, iterations: u32, factor: f64) -> EditedMesh {
    let filled = filled_holes(mesh, iterations, factor)?;
    if filled.holes_filled == 0 {
        return Err(refused(no_hole_filled(&filled.holes_refused, iterations)));
    }
    smooth_patches(filled.mesh, factor)
}

/// The result of an edit in a file of an older version. Such a file can have a hole fill that fills
/// nothing, and it must open as before.
pub(super) fn edited_mesh_of_old_file(
    kind: SurfacingMeshKind,
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> EditedMesh {
    if kind != SurfacingMeshKind::MeshHoleFill {
        let none = MeshToolInputs::default();
        return edited_mesh(kind, mesh, (iterations, factor), &none);
    }
    let welded = weld_duplicate_vertices(mesh, GEOMETRIC_COINCIDENCE_TOL).map_err(refused)?;
    smooth_patches(filled_holes(&welded, iterations, factor)?.mesh, factor)
}

fn filled_holes(
    mesh: &TriangleMesh,
    iterations: u32,
    factor: f64,
) -> Result<HoleFillReport, PrimarySurfaceError> {
    let shape = match factor == FLAT_PATCH {
        true => PatchShape::Flat,
        false => PatchShape::Faired,
    };
    let max_edges = match iterations {
        0 => usize::MAX,
        count => count as usize,
    };
    fill_boundary_holes(mesh, max_edges, shape).map_err(refused)
}

fn smooth_patches(mesh: TriangleMesh, factor: f64) -> EditedMesh {
    match factor.round() as i32 {
        1 => taubin_smooth_mesh(&mesh, 0.35, -0.38, 2, true).map_err(refused),
        2 => taubin_smooth_mesh(&mesh, 0.5, -0.53, 5, true).map_err(refused),
        _ => Ok(mesh),
    }
}

#[cfg(test)]
#[path = "eval_mesh_edit_tests.rs"]
mod tests;
