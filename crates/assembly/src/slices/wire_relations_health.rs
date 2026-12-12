// SPDX-License-Identifier: GPL-2.0-only
//! Degree-of-freedom and constraint-health computation for assembly wire relations (#4302).

use crate::{assembly::AssemblyOccurrenceRecipe, document::AssemblyDocument};
use oblikovati_api::{
    types::{Point, Vector},
    wire::{AssemblyConstraintInfo, AssemblyHealthResult, JointInfo, OccurrenceDOFInfo},
};

/// Compute assembly constraint health and per-occurrence remaining degrees of freedom.
pub(super) fn compute_health(doc: &AssemblyDocument) -> AssemblyHealthResult {
    let st = doc.wire_state();
    let active_c = st.constraints.iter().filter(|c| !c.suppressed).count() as i64;
    let occ_dofs = collect_occurrence_dofs(doc, &st.constraints, &st.joints);
    let total_dof: i64 = occ_dofs.iter().map(|d| d.degrees_of_freedom).sum();
    let status = if total_dof > 0 {
        "under-constrained"
    } else {
        "well-constrained"
    };
    AssemblyHealthResult {
        status: status.into(),
        constraints: active_c,
        redundant: 0,
        degrees_of_freedom: total_dof,
        occurrences: (!occ_dofs.is_empty()).then_some(occ_dofs),
        converged: true,
    }
}

fn collect_occurrence_dofs(
    doc: &AssemblyDocument,
    constraints: &[AssemblyConstraintInfo],
    joints: &[JointInfo],
) -> Vec<OccurrenceDOFInfo> {
    doc.occurrences()
        .iter()
        .filter(|row| !row.suppressed)
        .map(|row| occurrence_dof_info(row, constraints, joints))
        .collect()
}

fn occurrence_dof_info(
    row: &AssemblyOccurrenceRecipe,
    constraints: &[AssemblyConstraintInfo],
    joints: &[JointInfo],
) -> OccurrenceDOFInfo {
    let center = occurrence_center(row);
    let (free_t, free_r) = remaining_dof(row, constraints, joints);
    OccurrenceDOFInfo {
        occurrence: row.session_id,
        degrees_of_freedom: free_t + free_r,
        translation_count: free_t,
        rotation_count: free_r,
        center,
        translation_axes: basis_axes(free_t),
        rotation_axes: basis_axes(free_r),
    }
}

fn occurrence_center(row: &AssemblyOccurrenceRecipe) -> Point {
    row.placement()
        .map(|m| Point {
            x: m.cells[3],
            y: m.cells[7],
            z: m.cells[11],
        })
        .unwrap_or_default()
}

fn remaining_dof(
    row: &AssemblyOccurrenceRecipe,
    constraints: &[AssemblyConstraintInfo],
    joints: &[JointInfo],
) -> (i64, i64) {
    if row.grounded {
        return (0, 0);
    }
    let (ct, cr) = constraint_removed_dof(row.session_id, constraints);
    let (jt, jr) = joint_removed_dof(row.session_id, joints);
    ((3 - ct - jt).max(0), (3 - cr - jr).max(0))
}

fn constraint_removed_dof(occ_id: u64, constraints: &[AssemblyConstraintInfo]) -> (i64, i64) {
    let mut removed = (0_i64, 0_i64);
    for c in constraints.iter().filter(|c| !c.suppressed) {
        if c.a.occurrence != occ_id && c.b.occurrence != occ_id {
            continue;
        }
        let (dt, dr) = constraint_kind_removed_dof(&c.type_);
        removed.0 += dt;
        removed.1 += dr;
    }
    removed
}

fn constraint_kind_removed_dof(kind: &str) -> (i64, i64) {
    match kind {
        "mate" | "flush" | "tangent" | "symmetry" => (1, 2),
        "angle" => (0, 1),
        "insert" => (3, 2),
        _ => (0, 0),
    }
}

fn joint_removed_dof(occ_id: u64, joints: &[JointInfo]) -> (i64, i64) {
    let mut removed = (0_i64, 0_i64);
    for j in joints.iter().filter(|j| !j.suppressed) {
        if j.a.occurrence != occ_id && j.b.occurrence != occ_id {
            continue;
        }
        let (dt, dr) = joint_kind_removed_dof(&j.type_, j.locked);
        removed.0 += dt;
        removed.1 += dr;
    }
    removed
}

fn joint_kind_removed_dof(kind: &str, locked: bool) -> (i64, i64) {
    if locked {
        return (3, 3);
    }
    match kind {
        "rigid" => (3, 3),
        "rotational" => (3, 2),
        "slider" => (2, 3),
        "cylindrical" => (2, 2),
        "planar" => (1, 2),
        "ball" => (3, 0),
        _ => (0, 0),
    }
}

fn basis_axes(count: i64) -> Option<Vec<Vector>> {
    let basis = [
        Vector {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Vector {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    ];
    let n = usize::try_from(count.clamp(0, 3)).unwrap_or(0);
    (n > 0).then(|| basis[..n].to_vec())
}
