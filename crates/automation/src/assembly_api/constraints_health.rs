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

pub(super) fn sync_relationships_to_occurrences(
    snapshot: &mut oblikovati_model::history::DocumentSnapshot,
    state: &super::state::AssemblyApiState,
) {
    let Some(occurrences) = snapshot.assembly.as_mut() else {
        return;
    };
    clear_wire_relationships(occurrences, state);
    for c in &state.constraints {
        let recipe = constraint_recipe(c, occurrences);
        attach_recipe(occurrences, c.a.occurrence, c.b.occurrence, recipe);
    }
    for j in &state.joints {
        attach_recipe(occurrences, j.a.occurrence, j.b.occurrence, joint_recipe(j));
    }
}

fn clear_wire_relationships(
    occurrences: &mut [oblikovati_model::assembly::AssemblyOccurrenceRecipe],
    state: &super::state::AssemblyApiState,
) {
    let wire_ids: Vec<u64> = state
        .constraints
        .iter()
        .map(|c| c.id)
        .chain(state.joints.iter().map(|j| j.id.saturating_add(100_000)))
        .collect();
    for occ in occurrences.iter_mut() {
        occ.relationships.retain(|r| !wire_ids.contains(&r.id));
    }
}

/// Attaches `recipe` to the occurrences whose persistent session id is `occ_a` or
/// `occ_b`. Wire geometry refs carry occurrence ids, never 1-based collection
/// indices (ADR-0046), so a deleted or reordered occurrence cannot redirect the
/// relationship. A ref with no matching occurrence (for example id 0, the
/// assembly's own origin) attaches nothing rather than adopting another occurrence.
fn attach_recipe(
    occurrences: &mut [oblikovati_model::assembly::AssemblyOccurrenceRecipe],
    occ_a: u64,
    occ_b: u64,
    recipe: oblikovati_model::assembly::AssemblyRelationshipRecipe,
) {
    let targets = [occ_a, occ_b];
    for occ in occurrences.iter_mut() {
        if targets.contains(&occ.session_id) {
            occ.relationships.push(recipe.clone());
        }
    }
}

fn constraint_recipe(
    c: &super::state::StoredConstraint,
    occurrences: &[oblikovati_model::assembly::AssemblyOccurrenceRecipe],
) -> oblikovati_model::assembly::AssemblyRelationshipRecipe {
    let kind =
        oblikovati_model::assembly::AssemblyRelationshipKind::from_constraint_type_name(&c.kind);
    oblikovati_model::assembly::AssemblyRelationshipRecipe {
        id: c.id,
        name: c.name.clone(),
        kind,
        offset: c.value,
        solution: kind.solution_index(&c.solution),
        references: build_stored_constraint_refs(c, occurrences),
        suppressed: c.suppressed,
        inconsistent: is_inconsistent_health(&c.health),
        limits: build_stored_constraint_limits(c.limits.as_ref()),
        ..Default::default()
    }
}

fn is_inconsistent_health(health: &str) -> bool {
    matches!(
        health.to_ascii_lowercase().as_str(),
        "inconsistent" | "conflict" | "sick" | "overconstrained"
    )
}

fn build_stored_constraint_limits(
    limits: Option<&super::state::StoredConstraintLimits>,
) -> oblikovati_model::assembly_constraint::AssemblyRelationshipLimits {
    use oblikovati_model::assembly_constraint::AssemblyRelationshipLimits;
    limits.map_or_else(AssemblyRelationshipLimits::default, |l| {
        AssemblyRelationshipLimits {
            use_resting: l.has_resting,
            min_enabled: l.has_min,
            min_value: l.min,
            max_enabled: l.has_max,
            max_value: l.max,
        }
    })
}

/// Resolves an occurrence id to its browser name by persistent session id
/// (ADR-0046), not by collection position.
fn stored_occ_name(
    id: u64,
    occurrences: &[oblikovati_model::assembly::AssemblyOccurrenceRecipe],
) -> String {
    occurrences
        .iter()
        .find(|o| o.session_id == id)
        .map(|o| o.name.clone())
        .unwrap_or_else(|| format!("Component:{id}"))
}

fn build_stored_constraint_refs(
    c: &super::state::StoredConstraint,
    occurrences: &[oblikovati_model::assembly::AssemblyOccurrenceRecipe],
) -> Vec<oblikovati_model::assembly_constraint::AssemblyConstraintRef> {
    use oblikovati_model::assembly_constraint::AssemblyConstraintRef;
    let mut refs = vec![
        AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: stored_occ_name(c.a.occurrence, occurrences),
            plane: "XY Plane".into(),
        },
        AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: stored_occ_name(c.b.occurrence, occurrences),
            plane: "XY Plane".into(),
        },
    ];
    if let Some(extra) = &c.extra {
        refs.push(AssemblyConstraintRef::OccurrenceOriginPlane {
            occurrence: stored_occ_name(extra.occurrence, occurrences),
            plane: "YZ Plane".into(),
        });
    }
    refs
}

fn parse_stored_joint_kind(raw: &str) -> oblikovati_model::assembly::AssemblyRelationshipKind {
    use oblikovati_model::assembly::AssemblyRelationshipKind;
    match raw.to_ascii_lowercase().as_str() {
        "rotational" => AssemblyRelationshipKind::Rotational,
        "slider" => AssemblyRelationshipKind::Slider,
        "cylindrical" => AssemblyRelationshipKind::Cylindrical,
        "planar" => AssemblyRelationshipKind::Planar,
        "ball" => AssemblyRelationshipKind::Ball,
        _ => AssemblyRelationshipKind::Rigid,
    }
}

fn joint_recipe(
    j: &super::state::StoredJoint,
) -> oblikovati_model::assembly::AssemblyRelationshipRecipe {
    oblikovati_model::assembly::AssemblyRelationshipRecipe {
        id: j.id.saturating_add(100_000),
        name: j.name.clone(),
        kind: parse_stored_joint_kind(&j.kind),
        offset: j.gap,
        suppressed: j.suppressed,
        joint: Some(oblikovati_model::assembly_joint::AssemblyJointRecipe {
            connect_flip: j.flip,
            locked: j.locked,
            protected: j.protected,
            limits: joint_limits_from_stored(j),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn joint_limits_from_stored(
    j: &super::state::StoredJoint,
) -> oblikovati_model::assembly_joint::AssemblyJointLimits {
    let mut limits = oblikovati_model::assembly_joint::AssemblyJointLimits {
        angular_current_deg: j.angular_position,
        linear_current_mm: j.linear_position,
        ..Default::default()
    };
    if let Some(l) = &j.limits {
        limits.angular_start_enabled = l.has_angular_min;
        limits.angular_start_deg = l.angular_min;
        limits.angular_end_enabled = l.has_angular_max;
        limits.angular_end_deg = l.angular_max;
        limits.linear_start_enabled = l.has_linear_min;
        limits.linear_start_mm = l.linear_min;
        limits.linear_end_enabled = l.has_linear_max;
        limits.linear_end_mm = l.linear_max;
    }
    limits
}

#[cfg(test)]
mod tests {
    use super::{attach_recipe, stored_occ_name};
    use oblikovati_model::assembly::{AssemblyOccurrenceRecipe, AssemblyRelationshipRecipe};

    fn occurrence(session_id: u64, name: &str) -> AssemblyOccurrenceRecipe {
        AssemblyOccurrenceRecipe {
            session_id,
            name: name.into(),
            ..Default::default()
        }
    }

    /// Ids 7 and 3 sit at positions 1 and 2: a 1-based index lookup would pick
    /// the wrong rows, an id lookup must not.
    fn reordered_occurrences() -> Vec<AssemblyOccurrenceRecipe> {
        vec![
            occurrence(3, "Bolt:1"),
            occurrence(7, "Plate:1"),
            occurrence(1, "Nut:1"),
        ]
    }

    #[test]
    fn relationships_attach_by_occurrence_id_not_position() {
        let mut occurrences = reordered_occurrences();
        let recipe = AssemblyRelationshipRecipe {
            name: "Mate:1".into(),
            ..Default::default()
        };
        attach_recipe(&mut occurrences, 7, 1, recipe);
        let counts: Vec<usize> = occurrences.iter().map(|o| o.relationships.len()).collect();
        assert_eq!(counts, vec![0, 1, 1]);
    }

    #[test]
    fn unmatched_occurrence_ids_attach_nothing() {
        let mut occurrences = reordered_occurrences();
        attach_recipe(
            &mut occurrences,
            0,
            42,
            AssemblyRelationshipRecipe::default(),
        );
        assert!(occurrences.iter().all(|o| o.relationships.is_empty()));
    }

    #[test]
    fn occurrence_names_resolve_by_id_with_explicit_fallback() {
        let occurrences = reordered_occurrences();
        assert_eq!(stored_occ_name(7, &occurrences), "Plate:1");
        assert_eq!(stored_occ_name(1, &occurrences), "Nut:1");
        assert_eq!(stored_occ_name(9, &occurrences), "Component:9");
    }
}
