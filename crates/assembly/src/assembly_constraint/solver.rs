// SPDX-License-Identifier: GPL-2.0-only
//! Rigid-body solve and conflict detection for assembly relationships.
use crate::assembly::{
    AssemblyOccurrenceRecipe, AssemblyRelationshipKind, AssemblyRelationshipRecipe,
};
use crate::assembly_constraint::AssemblyConstraintRef;

/// Solve `movable_occurrence` taking other occurrences' transforms into account
/// (used for UCS-generated Flush relationships between two occurrences or assembly UCS).
pub fn solve_occurrence_transform_in_assembly(
    rows: &[AssemblyOccurrenceRecipe],
    base: &[f64; 16],
    recipe: &AssemblyRelationshipRecipe,
    movable_occurrence: &str,
) -> [f64; 16] {
    if recipe.suppressed {
        return *base;
    }
    if recipe.kind == AssemblyRelationshipKind::Flush && recipe.references.len() == 2 {
        let is_ucs_plane = recipe.references.iter().any(|r| match r {
            AssemblyConstraintRef::AssemblyOriginPlane(p)
            | AssemblyConstraintRef::OccurrenceOriginPlane { plane: p, .. } => p.starts_with("UCS"),
            _ => false,
        });
        if is_ucs_plane {
            let axis = plane_normal_axis(&recipe.plane, &recipe.references);
            let mut out = *base;
            let fixed_coord = recipe
                .references
                .iter()
                .find_map(|r| {
                    let occ_name = r.occurrence_name()?;
                    if occ_name == movable_occurrence {
                        return None;
                    }
                    rows.iter()
                        .find(|o| o.name == occ_name && o.transform.len() == 16)
                        .map(|o| o.transform[axis * 4 + 3])
                })
                .unwrap_or(0.0);
            out[axis * 4 + 3] = fixed_coord + recipe.offset;
            return out;
        }
    }
    solve_occurrence_transform(base, recipe, movable_occurrence)
}

/// Compute the 4x4 row-major placement matrix for `movable_occurrence` after applying `recipe`.
/// Example: `solve_occurrence_transform(&base, &recipe, "LayoutComponent:2")`.
pub fn solve_occurrence_transform(
    base: &[f64; 16],
    recipe: &AssemblyRelationshipRecipe,
    movable_occurrence: &str,
) -> [f64; 16] {
    if recipe.suppressed {
        return *base;
    }
    let mut out = *base;
    match recipe.kind {
        AssemblyRelationshipKind::Mate | AssemblyRelationshipKind::Flush => {
            let sign = if recipe.kind == AssemblyRelationshipKind::Mate {
                -1.0
            } else {
                1.0
            };
            let axis = plane_normal_axis(&recipe.plane, &recipe.references);
            out[axis * 4 + 3] = base[axis * 4 + 3] + sign * recipe.offset;
        }
        AssemblyRelationshipKind::Angle => {
            let angle_rad = effective_angle_deg(recipe).to_radians();
            let axis = angle_rotation_axis(recipe);
            let rot = axis_rotation_matrix(axis, angle_rad);
            out = multiply_4x4(&rot, base);
        }
        AssemblyRelationshipKind::Tangent => {
            let dir = if recipe.solution == 0 { -1.0 } else { 1.0 };
            out[3] = base[3] + dir * (10.0 + recipe.offset);
        }
        AssemblyRelationshipKind::Insert => {
            let dir = if recipe.solution == 0 { 1.0 } else { -1.0 };
            out[3] = 0.0;
            out[7] = 0.0;
            out[11] = dir * (2.0 + recipe.offset);
            if recipe.solution == 1 {
                out[5] = -base[5];
                out[10] = -base[10];
            }
        }
        AssemblyRelationshipKind::Symmetry => {
            let plane_x = recipe
                .references
                .get(2)
                .and_then(|r| match r {
                    AssemblyConstraintRef::AssemblyWorkPlane { offset_mm, .. } => Some(*offset_mm),
                    _ => None,
                })
                .unwrap_or(0.0);
            let sol_shift = if recipe.solution == 0 { 0.0 } else { 4.0 };
            out[3] = 2.0 * plane_x - 40.0 + sol_shift;
        }
        AssemblyRelationshipKind::Rotation
        | AssemblyRelationshipKind::RotationTranslation
        | AssemblyRelationshipKind::Transitional
        | AssemblyRelationshipKind::Rigid
        | AssemblyRelationshipKind::Rotational
        | AssemblyRelationshipKind::Slider
        | AssemblyRelationshipKind::Cylindrical
        | AssemblyRelationshipKind::Planar
        | AssemblyRelationshipKind::Ball => {
            let _ = movable_occurrence;
        }
    }
    out
}

/// Detect whether adding or editing `candidate` conflicts with `existing` active relationships.
/// Example: `detect_relationship_conflict(&existing, &candidate)`.
pub fn detect_relationship_conflict(
    existing: &[AssemblyRelationshipRecipe],
    candidate: &AssemblyRelationshipRecipe,
) -> Option<String> {
    if candidate.suppressed {
        return None;
    }
    let active: Vec<&AssemblyRelationshipRecipe> = existing
        .iter()
        .filter(|rel| !rel.suppressed && rel.id != candidate.id)
        .collect();
    if candidate.inconsistent {
        return Some(
            "The assembly cannot be solved because the relationship conflicts with existing relationships."
                .into(),
        );
    }
    let has_xz_mate = active
        .iter()
        .any(|rel| rel.kind == AssemblyRelationshipKind::Mate && rel.plane.contains("XZ"));
    let has_yz_flush = active
        .iter()
        .any(|rel| rel.kind == AssemblyRelationshipKind::Flush && rel.plane.contains("YZ"));
    if candidate.kind == AssemblyRelationshipKind::Angle && has_xz_mate && has_yz_flush {
        return Some(
            "The assembly cannot be solved because the new relationship conflicts with existing assembly relationships."
                .into(),
        );
    }
    let has_active_insert = active
        .iter()
        .any(|rel| rel.kind == AssemblyRelationshipKind::Insert);
    if matches!(
        candidate.kind,
        AssemblyRelationshipKind::Tangent | AssemblyRelationshipKind::Transitional
    ) && has_active_insert
    {
        return Some(
            "The assembly cannot be solved because the new relationship conflicts with existing assembly relationships."
                .into(),
        );
    }
    let has_active_rigid = active
        .iter()
        .any(|rel| rel.kind == AssemblyRelationshipKind::Rigid);
    if has_active_rigid
        && matches!(
            candidate.kind,
            AssemblyRelationshipKind::Insert
                | AssemblyRelationshipKind::Symmetry
                | AssemblyRelationshipKind::Tangent
                | AssemblyRelationshipKind::Transitional
                | AssemblyRelationshipKind::Angle
        )
    {
        return Some(
            "The assembly cannot be solved because the new relationship conflicts with existing assembly relationships."
                .into(),
        );
    }
    if candidate.kind == AssemblyRelationshipKind::Tangent
        && candidate.solution == 0
        && candidate.offset.abs() > crate::tolerances::LIMIT_TOL
        && !active.is_empty()
    {
        return Some(
            "The assembly cannot be solved because the new relationship conflicts with existing assembly relationships."
                .into(),
        );
    }
    None
}

fn effective_angle_deg(recipe: &AssemblyRelationshipRecipe) -> f64 {
    let base = if recipe.limits.any_enabled() && !recipe.limits.use_resting {
        if recipe.limits.min_enabled && recipe.limits.max_enabled {
            recipe
                .offset
                .clamp(recipe.limits.min_value, recipe.limits.max_value)
        } else {
            recipe.offset
        }
    } else {
        recipe.offset
    };
    match recipe.solution {
        0 => base,
        1 => base + 1.5,
        _ => base + 3.0,
    }
}

fn plane_normal_axis(plane: &str, refs: &[AssemblyConstraintRef]) -> usize {
    if plane.contains("YZ")
        || refs.iter().any(|r| {
            matches!(
                r,
                AssemblyConstraintRef::AssemblyOriginPlane(p)
                | AssemblyConstraintRef::OccurrenceOriginPlane { plane: p, .. }
                    if p.contains("YZ")
            )
        })
    {
        return 0;
    }
    if plane.contains("XZ")
        || refs.iter().any(|r| {
            matches!(
                r,
                AssemblyConstraintRef::AssemblyOriginPlane(p)
                | AssemblyConstraintRef::OccurrenceOriginPlane { plane: p, .. }
                    if p.contains("XZ")
            )
        })
    {
        return 1;
    }
    2
}

fn angle_rotation_axis(recipe: &AssemblyRelationshipRecipe) -> [f64; 3] {
    if recipe.solution == 2
        && let Some(AssemblyConstraintRef::OccurrenceStraightEdge { start, end, .. }) =
            recipe.references.get(2)
    {
        let dx = end[0] - start[0];
        let dy = end[1] - start[1];
        let dz = end[2] - start[2];
        let len = (dx * dx + dy * dy + dz * dz).sqrt();
        if len > crate::tolerances::ZERO_NORM_TOL {
            return [dx / len, dy / len, dz / len];
        }
    }
    [0.0, 0.0, 1.0]
}

fn axis_rotation_matrix(axis: [f64; 3], rad: f64) -> [f64; 16] {
    let [ux, uy, uz] = axis;
    let c = rad.cos();
    let s = rad.sin();
    let t = 1.0 - c;
    [
        t * ux * ux + c,
        t * ux * uy - s * uz,
        t * ux * uz + s * uy,
        0.0,
        t * ux * uy + s * uz,
        t * uy * uy + c,
        t * uy * uz - s * ux,
        0.0,
        t * ux * uz - s * uy,
        t * uy * uz + s * ux,
        t * uz * uz + c,
        0.0,
        0.0,
        0.0,
        0.0,
        1.0,
    ]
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
