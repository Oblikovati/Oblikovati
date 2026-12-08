// SPDX-License-Identifier: GPL-2.0-only
//! Coordinate-system Constraint Set expansion (three Flush relationships) and 3D frame solver.
use super::reference::{AssemblyConstraintRef, UcsFrame};
use crate::assembly::{
    AssemblyOccurrenceRecipe, AssemblyRelationshipKind, AssemblyRelationshipRecipe,
};

const STANDARD_PLANES: [&str; 3] = ["YZ Plane", "XZ Plane", "XY Plane"];
const MIXED_SUPPRESS_PLANES: [&str; 3] = ["XZ Plane", "XY Plane", "YZ Plane"];

/// Expand a Constraint Set between two UCS references into three individual Flush recipes.
///
/// When `suppress` is checked between two occurrence coordinate systems and the movable
/// occurrence already carries Flush relationships, the first two generated Flush entries
/// are active and the third is suppressed, matching the observed mixed-suppression state.
pub fn expand_constraint_set(
    first: &AssemblyConstraintRef,
    second: &AssemblyConstraintRef,
    custom_name: &str,
    suppress: bool,
    existing: &[AssemblyRelationshipRecipe],
    alloc_id: &mut impl FnMut() -> u64,
) -> Vec<AssemblyRelationshipRecipe> {
    let both_occurrences = first.occurrence_name().is_some() && second.occurrence_name().is_some();
    let has_prior_flush = existing
        .iter()
        .any(|rel| rel.kind == AssemblyRelationshipKind::Flush);
    let mixed_suppress = suppress && both_occurrences && has_prior_flush;
    let planes = if mixed_suppress {
        MIXED_SUPPRESS_PLANES
    } else {
        STANDARD_PLANES
    };
    let suppressed_flags = if mixed_suppress {
        [false, false, true]
    } else {
        [suppress, suppress, suppress]
    };
    let existing_flush_count = existing
        .iter()
        .filter(|r| r.kind == AssemblyRelationshipKind::Flush)
        .count();
    let mut out = Vec::with_capacity(3);
    for (idx, (&plane_name, &is_suppressed)) in
        planes.iter().zip(suppressed_flags.iter()).enumerate()
    {
        let id = alloc_id();
        let name = if !custom_name.is_empty() {
            format!("{custom_name}:{}", idx + 1)
        } else {
            format!("Flush:{}", existing_flush_count + idx + 1)
        };
        let first_plane = ucs_plane_ref(first, plane_name);
        let second_plane = ucs_plane_ref(second, plane_name);
        let plane = format!(
            "{} <-> {}",
            first_plane.summary_label(),
            second_plane.summary_label()
        );
        out.push(AssemblyRelationshipRecipe {
            id,
            name,
            kind: AssemblyRelationshipKind::Flush,
            plane,
            offset: 0.0,
            solution: 1,
            references: vec![first_plane, second_plane],
            suppressed: is_suppressed,
            ..Default::default()
        });
    }
    out
}

fn ucs_plane_ref(ucs_ref: &AssemblyConstraintRef, plane_name: &str) -> AssemblyConstraintRef {
    match ucs_ref {
        AssemblyConstraintRef::AssemblyUcs { name, .. } => {
            AssemblyConstraintRef::AssemblyOriginPlane(format!("{name} {plane_name}"))
        }
        AssemblyConstraintRef::OccurrenceUcs {
            occurrence, name, ..
        } => AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: occurrence.clone(),
            plane: format!("{name} {plane_name}"),
        },
        other => other.clone(),
    }
}

/// Compute the 4x4 row-major placement matrix for the movable occurrence in a Constraint Set.
///
/// `active_axes` selects which world translation axes (`[x, y, z]`) are aligned to the
/// target frame; suppressed axes preserve the movable occurrence's current coordinate.
pub fn solve_constraint_set_transform(
    rows: &[AssemblyOccurrenceRecipe],
    first: &AssemblyConstraintRef,
    second: &AssemblyConstraintRef,
    active_axes: [bool; 3],
) -> Option<(String, [f64; 16])> {
    if !active_axes.iter().any(|&a| a) {
        return None;
    }
    let (movable_ref, fixed_ref) = resolve_movable_and_fixed(rows, first, second)?;
    let movable_name = movable_ref.occurrence_name()?.to_owned();
    let movable_occ = rows.iter().find(|o| o.name == movable_name)?;
    let current = matrix_from_slice(&movable_occ.transform);
    let (_, movable_local) = movable_ref.ucs_info()?;
    let (_, fixed_local) = fixed_ref.ucs_info()?;
    let fixed_world_frame = match fixed_ref.occurrence_name() {
        Some(fixed_occ_name) => {
            let fixed_occ = rows.iter().find(|o| o.name == fixed_occ_name)?;
            let fixed_mat = matrix_from_slice(&fixed_occ.transform);
            multiply_4x4(&fixed_mat, &frame_to_matrix(fixed_local))
        }
        None => frame_to_matrix(fixed_local),
    };
    let movable_local_inv = invert_rigid_4x4(&frame_to_matrix(movable_local));
    let mut solved = multiply_4x4(&fixed_world_frame, &movable_local_inv);
    for (axis, &active) in active_axes.iter().enumerate() {
        if !active {
            solved[axis * 4 + 3] = current[axis * 4 + 3];
        }
    }
    Some((movable_name, solved))
}

fn resolve_movable_and_fixed<'a>(
    rows: &[AssemblyOccurrenceRecipe],
    first: &'a AssemblyConstraintRef,
    second: &'a AssemblyConstraintRef,
) -> Option<(&'a AssemblyConstraintRef, &'a AssemblyConstraintRef)> {
    let first_movable = first
        .occurrence_name()
        .is_some_and(|n| rows.iter().any(|o| o.name == n && !o.grounded));
    let second_movable = second
        .occurrence_name()
        .is_some_and(|n| rows.iter().any(|o| o.name == n && !o.grounded));
    if first_movable && !second_movable {
        Some((first, second))
    } else if second_movable {
        Some((second, first))
    } else if first_movable {
        Some((first, second))
    } else {
        None
    }
}

/// Convert an orthonormal `UcsFrame` into a 4x4 row-major rigid transform matrix.
pub fn frame_to_matrix(frame: UcsFrame) -> [f64; 16] {
    [
        frame.x_dir[0],
        frame.y_dir[0],
        frame.z_dir[0],
        frame.origin[0],
        frame.x_dir[1],
        frame.y_dir[1],
        frame.z_dir[1],
        frame.origin[1],
        frame.x_dir[2],
        frame.y_dir[2],
        frame.z_dir[2],
        frame.origin[2],
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

fn invert_rigid_4x4(m: &[f64; 16]) -> [f64; 16] {
    let r00 = m[0];
    let r01 = m[1];
    let r02 = m[2];
    let tx = m[3];
    let r10 = m[4];
    let r11 = m[5];
    let r12 = m[6];
    let ty = m[7];
    let r20 = m[8];
    let r21 = m[9];
    let r22 = m[10];
    let tz = m[11];
    [
        r00,
        r10,
        r20,
        -(r00 * tx + r10 * ty + r20 * tz),
        r01,
        r11,
        r21,
        -(r01 * tx + r11 * ty + r21 * tz),
        r02,
        r12,
        r22,
        -(r02 * tx + r12 * ty + r22 * tz),
        0.0,
        0.0,
        0.0,
        1.0,
    ]
}

fn matrix_from_slice(cells: &[f64]) -> [f64; 16] {
    let mut out = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    if cells.len() == 16 {
        out.copy_from_slice(cells);
    }
    out
}

fn multiply_4x4(a: &[f64; 16], b: &[f64; 16]) -> [f64; 16] {
    let mut out = [0.0; 16];
    for row in 0..4 {
        for col in 0..4 {
            out[row * 4 + col] = (0..4).map(|k| a[row * 4 + k] * b[k * 4 + col]).sum();
        }
    }
    out
}
