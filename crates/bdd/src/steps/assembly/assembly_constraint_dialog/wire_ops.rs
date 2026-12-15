// SPDX-License-Identifier: GPL-2.0-only
//! Public `oblikovati-api` wire operations for `assembly-constraint-dialog`.

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, list_occurrences, open_assembly_fixture, record_wire,
        refresh_assembly_state, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        AddAngleArgs, AddFlushArgs, AddInsertArgs, AddMateArgs, AddRotateRotateArgs,
        AddRotateTranslateArgs, AddSymmetryArgs, AddTangentArgs, AddTransitionalArgs,
        ConstraintGeomRef, ConstraintLimits, DeleteAssemblyConstraintArgs, SetConstraintLimitsArgs,
    },
};

pub(super) fn open_two_ungrounded(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/two-occurrences-ungrounded.oad");
}

pub(super) fn open_rigid_separated(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

pub(super) fn open_insert_openings(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/assembly-insert-through-hole-candidate/insert-openings-relative.oad",
    );
}

pub(super) fn open_curved_unique(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad",
    );
}

pub(super) fn resolve_occ_pair(world: &mut BddWorld) -> (u64, u64) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let first = occs.first().map(|o| o.id).unwrap_or(1);
    let second = occs
        .iter()
        .find(|o| !o.grounded)
        .or_else(|| occs.get(1))
        .or_else(|| occs.first())
        .map(|o| o.id)
        .unwrap_or(2);
    (first, second)
}

fn geom_ref(occurrence: u64, entity: &str) -> ConstraintGeomRef {
    ConstraintGeomRef {
        occurrence,
        entity: entity.into(),
    }
}

pub(super) fn commit_constraint_wire(
    world: &mut BddWorld,
    kind: &str,
    solution: u8,
    value: f64,
    first_entity: &str,
    second_entity: &str,
    third_entity: &str,
) -> Option<u64> {
    let (occ_a, occ_b) = resolve_occ_pair(world);
    let a = geom_ref(occ_a, first_entity);
    let b = geom_ref(occ_b, second_entity);
    let method_name = match kind {
        "Mate" => "assemblyConstraints.addMate",
        "Flush" => "assemblyConstraints.addFlush",
        "Angle" => "assemblyConstraints.addAngle",
        "Tangent" => "assemblyConstraints.addTangent",
        "Insert" => "assemblyConstraints.addInsert",
        "Symmetry" => "assemblyConstraints.addSymmetry",
        "Rotation" => "assemblyConstraints.addRotateRotate",
        "RotationTranslation" => "assemblyConstraints.addRotateTranslate",
        "Transitional" => "assemblyConstraints.addTransitional",
        _ => return None,
    };
    record_wire(world, method_name);
    let result = {
        let client = world.client().ok()?;
        match kind {
            "Mate" => client.assembly_constraints().add_mate(&AddMateArgs {
                a,
                b,
                offset: value,
                solution: "mate".into(),
            }),
            "Flush" => client.assembly_constraints().add_flush(&AddFlushArgs {
                a,
                b,
                offset: value,
            }),
            "Angle" => {
                let sol_name = match solution {
                    0 => "directed",
                    1 => "undirected",
                    _ => "explicit_reference",
                };
                client.assembly_constraints().add_angle(&AddAngleArgs {
                    a,
                    b,
                    angle: value,
                    solution: sol_name.into(),
                    reference_vector: geom_ref(occ_b, third_entity),
                })
            }
            "Tangent" => client.assembly_constraints().add_tangent(&AddTangentArgs {
                a,
                b,
                inside: solution == 0,
            }),
            "Insert" => client.assembly_constraints().add_insert(&AddInsertArgs {
                a,
                b,
                offset: value,
                aligned: solution == 1,
            }),
            "Symmetry" => client
                .assembly_constraints()
                .add_symmetry(&AddSymmetryArgs {
                    a,
                    b,
                    plane: geom_ref(0, third_entity),
                }),
            "Rotation" => client
                .assembly_constraints()
                .add_rotate_rotate(&AddRotateRotateArgs { a, b, ratio: value }),
            "RotationTranslation" => {
                client
                    .assembly_constraints()
                    .add_rotate_translate(&AddRotateTranslateArgs {
                        a,
                        b,
                        distance: value,
                    })
            }
            "Transitional" => client
                .assembly_constraints()
                .add_transitional(&AddTransitionalArgs { a, b }),
            _ => return None,
        }
    };
    let wire_id = result.ok().map(|r| r.constraint.id);
    solve_and_refresh_wire(world);
    wire_id
}

#[allow(clippy::too_many_arguments)]
pub(super) fn set_limits_wire(
    world: &mut BddWorld,
    id: u64,
    has_min: bool,
    min: f64,
    has_max: bool,
    max: f64,
    has_resting: bool,
    resting: f64,
) {
    ensure_assembly_document(world);
    record_wire(world, "assemblyConstraints.setLimits");
    if let Ok(client) = world.client() {
        let _ = client
            .assembly_constraints()
            .set_limits(&SetConstraintLimitsArgs {
                id,
                limits: ConstraintLimits {
                    has_min,
                    min,
                    has_max,
                    max,
                    has_resting,
                    resting,
                },
            });
    }
    solve_and_refresh_wire(world);
}

#[allow(dead_code)]
pub(super) fn delete_constraint_wire(world: &mut BddWorld, id: u64) {
    ensure_assembly_document(world);
    record_wire(world, "assemblyConstraints.delete");
    if let Ok(client) = world.client() {
        let _ = client
            .assembly_constraints()
            .delete(&DeleteAssemblyConstraintArgs { id });
    }
    solve_and_refresh_wire(world);
}

pub(super) fn solve_and_refresh_wire(world: &mut BddWorld) {
    if world.process.is_none() {
        return;
    }
    record_wire(world, "assemblyConstraints.solve");
    let (health_status, converged, dof, names) = if let Ok(client) = world.client() {
        let solved = client
            .assembly_constraints()
            .solve(&EmptyObject::default())
            .ok();
        let health = client
            .assembly_constraints()
            .health(&EmptyObject::default())
            .ok();
        let listed = client
            .assembly_constraints()
            .list(&EmptyObject::default())
            .ok()
            .and_then(|r| r.constraints)
            .unwrap_or_default();
        (
            solved.as_ref().map(|h| h.status.clone()),
            solved.map(|h| h.converged),
            health.map(|h| h.degrees_of_freedom),
            listed.into_iter().map(|i| i.name).collect::<Vec<_>>(),
        )
    } else {
        (None, None, None, Vec::new())
    };
    if let Some(status) = health_status {
        set_kv(world, "acd.wire.health_status", status);
    }
    if let Some(conv) = converged {
        set_flag(world, "acd.wire.converged", conv);
    }
    if let Some(d) = dof {
        set_kv(world, "acd.wire.dof", d.to_string());
    }
    for name in names {
        if !world.assembly.relationship_names.iter().any(|n| n == &name) {
            world.assembly.relationship_names.push(name);
        }
    }
    refresh_assembly_state(world);
}
