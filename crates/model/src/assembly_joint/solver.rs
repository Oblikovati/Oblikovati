// SPDX-License-Identifier: GPL-2.0-only
//! Rigid-body joint transform solver and relationship conflict detection.
use crate::assembly::{AssemblyRelationshipKind, AssemblyRelationshipRecipe};
use crate::assembly_joint::AssemblyJointRecipe;

/// Compute the 4x4 row-major transform for the movable occurrence under `recipe`.
/// When `target_is_first` is true, moves the first occurrence relative to the second;
/// otherwise moves the second occurrence relative to the first.
pub fn solve_joint_transform(
    recipe: &AssemblyRelationshipRecipe,
    stationary_transform: [f64; 16],
    movable_base: [f64; 16],
    target_is_first: bool,
) -> [f64; 16] {
    let Some(joint) = recipe.joint.as_ref() else {
        return movable_base;
    };
    let (Some(first), Some(second)) = (joint.first_origin.as_ref(), joint.second_origin.as_ref())
    else {
        return movable_base;
    };
    let (mov_local, stat_local) = if target_is_first {
        (first.local_point, second.local_point)
    } else {
        (second.local_point, first.local_point)
    };
    let stat_world = transform_point(stationary_transform, stat_local);
    let angle_rad = joint.limits.angular_current_deg.to_radians()
        + if joint.align_flip {
            std::f64::consts::FRAC_PI_2
        } else {
            0.0
        };
    let cos_a = angle_rad.cos();
    let sin_a = angle_rad.sin();
    let flip_z = if joint.connect_flip { -1.0 } else { 1.0 };
    let z_shift = recipe.offset + joint.limits.linear_current_mm;

    let rx = cos_a * mov_local[0] - sin_a * mov_local[1];
    let ry = sin_a * mov_local[0] + cos_a * mov_local[1];
    let rz = flip_z * mov_local[2];

    let tx = stat_world[0] - rx;
    let ty = stat_world[1] - ry;
    let tz = stat_world[2] + z_shift - rz;

    [
        cos_a, -sin_a, 0.0, tx, sin_a, cos_a, 0.0, ty, 0.0, 0.0, flip_z, tz, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn transform_point(m: [f64; 16], p: [f64; 3]) -> [f64; 3] {
    [
        m[0] * p[0] + m[1] * p[1] + m[2] * p[2] + m[3],
        m[4] * p[0] + m[5] * p[1] + m[6] * p[2] + m[7],
        m[8] * p[0] + m[9] * p[1] + m[10] * p[2] + m[11],
    ]
}

/// Extract the two occurrence names connected by a joint recipe.
pub fn joint_occurrences(recipe: &AssemblyRelationshipRecipe) -> Option<(&str, &str)> {
    let joint = recipe.joint.as_ref()?;
    let first = joint.first_origin.as_ref()?.occurrence.as_str();
    let second = joint.second_origin.as_ref()?.occurrence.as_str();
    Some((first, second))
}

/// Return true if two joints connect the same unordered pair of occurrences.
pub fn same_occurrence_pair(
    a: &AssemblyRelationshipRecipe,
    b: &AssemblyRelationshipRecipe,
) -> bool {
    let (Some((a1, a2)), Some((b1, b2))) = (joint_occurrences(a), joint_occurrences(b)) else {
        return false;
    };
    (a1 == b1 && a2 == b2) || (a1 == b2 && a2 == b1)
}

/// Return true if an existing unsuppressed joint already connects `(occ_a, occ_b)`.
pub fn has_existing_joint_between(
    existing: &[AssemblyRelationshipRecipe],
    occ_a: &str,
    occ_b: &str,
    ignore_id: Option<u64>,
) -> bool {
    existing.iter().any(|rel| {
        rel.kind.is_joint()
            && !rel.suppressed
            && Some(rel.id) != ignore_id
            && joint_occurrences(rel)
                .is_some_and(|(a, b)| (a == occ_a && b == occ_b) || (a == occ_b && b == occ_a))
    })
}

/// Detect whether adding/editing `candidate` conflicts with `existing` active relationships.
pub fn detect_joint_conflict(
    existing: &[AssemblyRelationshipRecipe],
    candidate: &AssemblyRelationshipRecipe,
) -> Option<String> {
    if candidate.suppressed {
        return None;
    }
    let cand_joint = candidate.joint.as_ref()?;
    for other in existing {
        if other.id == candidate.id || other.suppressed || !other.kind.is_joint() {
            continue;
        }
        if !same_occurrence_pair(other, candidate) {
            continue;
        }
        let Some(other_joint) = other.joint.as_ref() else {
            continue;
        };
        if origins_disagree(other_joint, cand_joint)
            || other.kind == AssemblyRelationshipKind::Rigid
            || candidate.kind == AssemblyRelationshipKind::Rigid
        {
            return Some(
                "The assembly cannot be solved because the new relationship conflicts with existing assembly relationships."
                    .into(),
            );
        }
    }
    None
}

fn origins_disagree(a: &AssemblyJointRecipe, b: &AssemblyJointRecipe) -> bool {
    let (Some(a1), Some(a2), Some(b1), Some(b2)) = (
        a.first_origin.as_ref(),
        a.second_origin.as_ref(),
        b.first_origin.as_ref(),
        b.second_origin.as_ref(),
    ) else {
        return false;
    };
    let dist = |p: [f64; 3], q: [f64; 3]| -> f64 {
        ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
    };
    if a1.occurrence == b1.occurrence {
        dist(a1.local_point, b1.local_point) > 1e-3 || dist(a2.local_point, b2.local_point) > 1e-3
    } else {
        dist(a1.local_point, b2.local_point) > 1e-3 || dist(a2.local_point, b1.local_point) > 1e-3
    }
}
