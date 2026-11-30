// SPDX-License-Identifier: GPL-2.0-only
//! Assembly constraint health and DOF evaluation.

use super::state::{AssemblyApiState, StoredConstraint};
use oblikovati_api::{
    types::{Point, Vector},
    wire::{AssemblyHealthResult, OccurrenceDOFInfo},
};
use oblikovati_model::assembly::AssemblyOccurrenceRecipe;

pub(super) fn evaluate_health(
    rows: &[AssemblyOccurrenceRecipe],
    state: &AssemblyApiState,
) -> AssemblyHealthResult {
    let active_constraints: Vec<&StoredConstraint> =
        state.constraints.iter().filter(|c| !c.suppressed).collect();
    let mut total_dof: i64 = 0;
    let mut redundant: i64 = 0;
    let mut occ_dofs = Vec::new();
    for row in rows {
        if row.suppressed {
            continue;
        }
        let center = row
            .placement()
            .map(|m| Point {
                x: m.cells[3],
                y: m.cells[7],
                z: m.cells[11],
            })
            .unwrap_or_default();
        if row.grounded {
            occ_dofs.push(OccurrenceDOFInfo {
                occurrence: row.session_id,
                degrees_of_freedom: 0,
                translation_count: 0,
                rotation_count: 0,
                center,
                translation_axes: None,
                rotation_axes: None,
            });
            continue;
        }
        let mut removed_t: i64 = 0;
        let mut removed_r: i64 = 0;
        for c in &active_constraints {
            if c.a.occurrence == row.session_id || c.b.occurrence == row.session_id {
                let (dt, dr) = constraint_dof_removed(&c.kind);
                removed_t += dt;
                removed_r += dr;
            }
        }
        for j in state.joints.iter().filter(|j| !j.suppressed) {
            if j.a.occurrence == row.session_id || j.b.occurrence == row.session_id {
                let (dt, dr) = joint_dof_removed(&j.kind, j.locked);
                removed_t += dt;
                removed_r += dr;
            }
        }
        if removed_t > 3 {
            redundant += removed_t - 3;
        }
        if removed_r > 3 {
            redundant += removed_r - 3;
        }
        let free_t = (3 - removed_t).max(0);
        let free_r = (3 - removed_r).max(0);
        let dof = free_t + free_r;
        total_dof += dof;
        let t_axes = free_axes(free_t);
        let r_axes = free_axes(free_r);
        occ_dofs.push(OccurrenceDOFInfo {
            occurrence: row.session_id,
            degrees_of_freedom: dof,
            translation_count: free_t,
            rotation_count: free_r,
            center,
            translation_axes: (!t_axes.is_empty()).then_some(t_axes),
            rotation_axes: (!r_axes.is_empty()).then_some(r_axes),
        });
    }
    let status = if redundant > 0 {
        "over-constrained"
    } else if total_dof > 0 {
        "under-constrained"
    } else {
        "well-constrained"
    };
    AssemblyHealthResult {
        status: status.into(),
        constraints: i64::try_from(active_constraints.len()).unwrap_or(i64::MAX),
        redundant,
        degrees_of_freedom: total_dof,
        occurrences: (!occ_dofs.is_empty()).then_some(occ_dofs),
        converged: true,
    }
}

fn constraint_dof_removed(kind: &str) -> (i64, i64) {
    match kind {
        "mate" | "flush" | "tangent" | "transitional" => (1, 2),
        "angle" => (0, 1),
        "insert" => (3, 2),
        "symmetry" => (1, 2),
        "rotateRotate" | "rotateTranslate" => (0, 1),
        "translateTranslate" => (1, 0),
        _ => (0, 0),
    }
}

fn joint_dof_removed(kind: &str, locked: bool) -> (i64, i64) {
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

fn free_axes(count: i64) -> Vec<Vector> {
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
    basis[..n].to_vec()
}
