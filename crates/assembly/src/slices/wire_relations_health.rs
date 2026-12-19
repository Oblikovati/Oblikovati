// SPDX-License-Identifier: GPL-2.0-only
//! Degree-of-freedom and constraint-health computation for assembly wire relations (#4302).

use crate::{
    assembly::{AssemblyOccurrenceRecipe, AssemblyRelationshipKind, AssemblyRelationshipRecipe},
    assembly_constraint::{
        AssemblyConstraintRef,
        solver::{detect_relationship_conflict, solve_occurrence_transform_in_assembly},
    },
    document::AssemblyDocument,
    slices::wire::{encode_json, wire_err},
};
use oblikovati_api::{
    types::{Point, Vector},
    wire::{
        AssemblyConstraintInfo, AssemblyHealthResult, ConstraintGeomRef, JointInfo,
        METHOD_ASSEMBLY_CONSTRAINTS_SOLVE, OccurrenceDOFInfo,
    },
};
use oblikovati_foundation::DomainError;

/// Compute assembly constraint health and per-occurrence remaining degrees of freedom.
pub(super) fn compute_health(doc: &AssemblyDocument) -> AssemblyHealthResult {
    let st = doc.wire_state();
    let active_c = st.constraints.iter().filter(|c| !c.suppressed).count() as i64;
    let inconsistent = count_inconsistent_constraints(&st.constraints);
    let occ_dofs = collect_occurrence_dofs(doc, &st.constraints, &st.joints);
    let total_dof: i64 = occ_dofs.iter().map(|d| d.degrees_of_freedom).sum();
    AssemblyHealthResult {
        status: health_status_label(inconsistent, total_dof).into(),
        constraints: active_c,
        redundant: inconsistent,
        degrees_of_freedom: total_dof,
        occurrences: (!occ_dofs.is_empty()).then_some(occ_dofs),
        converged: inconsistent == 0,
    }
}

fn count_inconsistent_constraints(constraints: &[AssemblyConstraintInfo]) -> i64 {
    constraints
        .iter()
        .filter(|c| !c.suppressed && c.health == "inconsistent")
        .count() as i64
}

fn health_status_label(inconsistent: i64, total_dof: i64) -> &'static str {
    if inconsistent > 0 {
        "over-constrained"
    } else if total_dof > 0 {
        "under-constrained"
    } else {
        "well-constrained"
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
    let axes = [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)];
    let n = usize::try_from(count.clamp(0, 3)).unwrap_or(0);
    (n > 0).then(|| {
        axes[..n]
            .iter()
            .map(|&(x, y, z)| Vector { x, y, z })
            .collect()
    })
}

/// Solve active wire constraints against assembly occurrences and return updated health.
pub(super) fn handle_constraints_solve(doc: &mut AssemblyDocument) -> Result<String, DomainError> {
    let constraints = doc.wire_state().constraints.clone();
    let mut applied = Vec::new();
    let mut healths = Vec::with_capacity(constraints.len());
    for c in &constraints {
        let recipe = wire_constraint_to_recipe(doc, c);
        let conflict = !c.suppressed && detect_relationship_conflict(&applied, &recipe).is_some();
        healths.push((c.id, if conflict { "inconsistent" } else { "healthy" }));
        if !c.suppressed && !conflict {
            apply_solved_constraint(doc, c, &recipe)?;
            applied.push(recipe);
        }
    }
    doc.mutate_wire_state(|st| apply_constraint_healths(&mut st.constraints, &healths));
    encode_json(&compute_health(doc))
}

fn apply_solved_constraint(
    doc: &mut AssemblyDocument,
    c: &AssemblyConstraintInfo,
    recipe: &AssemblyRelationshipRecipe,
) -> Result<(), DomainError> {
    let Some((occ_id, occ_name, base)) = pick_movable_occurrence(doc, c)? else {
        return Ok(());
    };
    let solved =
        solve_occurrence_transform_in_assembly(doc.occurrences(), &base, recipe, &occ_name);
    doc.set_occurrence_transform(occ_id, solved.to_vec())
}

fn pick_movable_occurrence(
    doc: &AssemblyDocument,
    c: &AssemblyConstraintInfo,
) -> Result<Option<(u64, String, [f64; 16])>, DomainError> {
    for occ_id in [c.b.occurrence, c.a.occurrence] {
        if occ_id == 0 {
            continue;
        }
        let Ok(occ) = doc.find_occurrence(occ_id) else {
            continue;
        };
        if !occ.grounded && !occ.suppressed {
            let base = occ
                .placement()
                .map_err(|e| wire_err(METHOD_ASSEMBLY_CONSTRAINTS_SOLVE, e))?
                .cells;
            return Ok(Some((occ_id, occ.name.clone(), base)));
        }
    }
    Ok(None)
}

fn wire_constraint_to_recipe(
    doc: &AssemblyDocument,
    c: &AssemblyConstraintInfo,
) -> AssemblyRelationshipRecipe {
    let kind = AssemblyRelationshipKind::from_constraint_type_name(&c.type_);
    let solution = kind.solution_index(&c.solution);
    let plane = resolve_plane_label(&c.a.entity);
    let references = vec![wire_geom_ref(doc, &c.a), wire_geom_ref(doc, &c.b)];
    AssemblyRelationshipRecipe {
        id: c.id,
        name: c.name.clone(),
        kind,
        plane,
        offset: c.value,
        solution,
        references,
        suppressed: c.suppressed,
        ..Default::default()
    }
}

fn wire_geom_ref(doc: &AssemblyDocument, r: &ConstraintGeomRef) -> AssemblyConstraintRef {
    if r.occurrence == 0 {
        return map_assembly_entity(&r.entity);
    }
    let occ = doc
        .find_occurrence(r.occurrence)
        .map(|o| o.name.clone())
        .unwrap_or_else(|_| format!("Occurrence:{}", r.occurrence));
    map_occurrence_entity(occ, &r.entity)
}

fn resolve_plane_label(raw: &str) -> String {
    match raw.trim().to_ascii_lowercase().as_str() {
        "xz" | "xz plane" => "XZ Plane".into(),
        "yz" | "yz plane" => "YZ Plane".into(),
        "xy" | "xy plane" | "" => "XY Plane".into(),
        _ => raw.trim().to_owned(),
    }
}

fn map_assembly_entity(raw: &str) -> AssemblyConstraintRef {
    let lower = raw.trim().to_ascii_lowercase();
    if let Some(axis) = origin_axis_label(&lower) {
        return AssemblyConstraintRef::AssemblyOriginAxis(axis);
    }
    match lower.as_str() {
        "center point" | "origin" => AssemblyConstraintRef::AssemblyOriginCenterPoint,
        _ => AssemblyConstraintRef::AssemblyOriginPlane(resolve_plane_label(raw)),
    }
}

fn map_occurrence_entity(occurrence: String, raw: &str) -> AssemblyConstraintRef {
    let trimmed = raw.trim();
    let lower = trimmed.to_ascii_lowercase();
    if let Some(axis) = origin_axis_label(&lower) {
        return AssemblyConstraintRef::OccurrenceOriginAxis { occurrence, axis };
    }
    if matches!(lower.as_str(), "center point" | "origin") {
        return AssemblyConstraintRef::OccurrenceOriginCenterPoint { occurrence };
    }
    if lower.starts_with("face") {
        return map_occurrence_face(occurrence, trimmed, &lower);
    }
    AssemblyConstraintRef::OccurrenceOriginPlane {
        occurrence,
        plane: resolve_plane_label(trimmed),
    }
}

/// Origin axis label (`"X Axis"`) for a lower-case axis entity name, if it is one.
fn origin_axis_label(lower: &str) -> Option<String> {
    match lower {
        "x" | "x axis" => Some("X Axis".into()),
        "y" | "y axis" => Some("Y Axis".into()),
        "z" | "z axis" => Some("Z Axis".into()),
        _ => None,
    }
}

fn map_occurrence_face(occurrence: String, face_id: &str, lower: &str) -> AssemblyConstraintRef {
    let normal = if lower.contains("-x") {
        [-1.0, 0.0, 0.0]
    } else if lower.contains("+x") {
        [1.0, 0.0, 0.0]
    } else if lower.contains("-y") {
        [0.0, -1.0, 0.0]
    } else if lower.contains("+y") {
        [0.0, 1.0, 0.0]
    } else if lower.contains("-z") {
        [0.0, 0.0, -1.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    AssemblyConstraintRef::OccurrencePlanarFace {
        occurrence,
        face_id: face_id.to_owned(),
        normal,
        origin: [0.0, 0.0, 0.0],
    }
}

fn apply_constraint_healths(constraints: &mut [AssemblyConstraintInfo], healths: &[(u64, &str)]) {
    for &(id, status) in healths {
        if let Some(c) = constraints.iter_mut().find(|c| c.id == id) {
            c.health = status.into();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{map_assembly_entity, map_occurrence_entity, origin_axis_label};
    use crate::assembly_constraint::AssemblyConstraintRef;

    #[test]
    fn origin_axis_labels_cover_short_and_long_names_only() {
        assert_eq!(origin_axis_label("x"), Some("X Axis".into()));
        assert_eq!(origin_axis_label("y axis"), Some("Y Axis".into()));
        assert_eq!(origin_axis_label("z"), Some("Z Axis".into()));
        assert_eq!(origin_axis_label("xy plane"), None);
    }

    #[test]
    fn assembly_and_occurrence_entities_share_the_axis_mapping() {
        assert_eq!(
            map_assembly_entity(" Y Axis "),
            AssemblyConstraintRef::AssemblyOriginAxis("Y Axis".into())
        );
        assert_eq!(
            map_assembly_entity("origin"),
            AssemblyConstraintRef::AssemblyOriginCenterPoint
        );
        assert_eq!(
            map_occurrence_entity("Bolt:1".into(), "z"),
            AssemblyConstraintRef::OccurrenceOriginAxis {
                occurrence: "Bolt:1".into(),
                axis: "Z Axis".into(),
            }
        );
    }
}
