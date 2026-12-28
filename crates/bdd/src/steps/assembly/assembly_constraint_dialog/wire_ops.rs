// SPDX-License-Identifier: GPL-2.0-only
//! Public `oblikovati-api` wire operations for `assembly-constraint-dialog`.

use crate::{
    driver::WireCaller,
    steps::assembly::geometry_refs::geometry_ref,
    steps::assembly::helpers::{
        click_widget_live, ensure_assembly_document, list_occurrences, open_assembly_fixture,
        record_wire, refresh_assembly_state, right_click_widget_live,
    },
    world::BddWorld,
};
use oblikovati_api::{
    client::Client,
    json::EmptyObject,
    wire::{
        AddAngleArgs, AddFlushArgs, AddInsertArgs, AddJointArgs, AddMateArgs, AddRotateRotateArgs,
        AddRotateTranslateArgs, AddSymmetryArgs, AddTangentArgs, AddTransitionalArgs,
        AssemblyConstraintInfo, AssemblyHealthResult, ConstraintGeomRef, ConstraintLimits,
        ConstraintResult, DeleteAssemblyConstraintArgs, SetConstraintLimitsArgs,
    },
};

/// The scenarios give millimetres, and the API reads centimetres.
const MM_TO_CM: f64 = 0.1;

pub(super) struct ConstraintInput {
    pub(super) solution: u8,
    pub(super) value: f64,
    pub(super) a: ConstraintGeomRef,
    pub(super) b: ConstraintGeomRef,
    pub(super) third: ConstraintGeomRef,
}

type DispatchFn =
    fn(&Client<&WireCaller>, &ConstraintInput) -> Result<ConstraintResult, oblikovati_api::Error>;

struct ConstraintKindSpec {
    kind: &'static str,
    wire_type: &'static str,
    method: &'static str,
    dispatch: DispatchFn,
}

const CONSTRAINT_SPECS: &[ConstraintKindSpec] = &[
    ConstraintKindSpec {
        kind: "Mate",
        wire_type: "mate",
        method: "assemblyConstraints.addMate",
        dispatch: dispatch_mate,
    },
    ConstraintKindSpec {
        kind: "Flush",
        wire_type: "flush",
        method: "assemblyConstraints.addFlush",
        dispatch: dispatch_flush,
    },
    ConstraintKindSpec {
        kind: "Angle",
        wire_type: "angle",
        method: "assemblyConstraints.addAngle",
        dispatch: dispatch_angle,
    },
    ConstraintKindSpec {
        kind: "Tangent",
        wire_type: "tangent",
        method: "assemblyConstraints.addTangent",
        dispatch: dispatch_tangent,
    },
    ConstraintKindSpec {
        kind: "Insert",
        wire_type: "insert",
        method: "assemblyConstraints.addInsert",
        dispatch: dispatch_insert,
    },
    ConstraintKindSpec {
        kind: "Symmetry",
        wire_type: "symmetry",
        method: "assemblyConstraints.addSymmetry",
        dispatch: dispatch_symmetry,
    },
    ConstraintKindSpec {
        kind: "Rotation",
        wire_type: "rotateRotate",
        method: "assemblyConstraints.addRotateRotate",
        dispatch: dispatch_rotate_rotate,
    },
    ConstraintKindSpec {
        kind: "RotationTranslation",
        wire_type: "rotateTranslate",
        method: "assemblyConstraints.addRotateTranslate",
        dispatch: dispatch_rotate_translate,
    },
    ConstraintKindSpec {
        kind: "Transitional",
        wire_type: "transitional",
        method: "assemblyConstraints.addTransitional",
        dispatch: dispatch_transitional,
    },
];

pub(super) fn wire_type_for(kind: &str) -> &str {
    CONSTRAINT_SPECS
        .iter()
        .find(|s| s.kind.eq_ignore_ascii_case(kind) || s.wire_type.eq_ignore_ascii_case(kind))
        .map_or(kind, |s| s.wire_type)
}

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
    let first = occs.first().expect("expected first assembly occurrence").id;
    let second = occs
        .iter()
        .find(|o| !o.grounded)
        .or_else(|| occs.get(1))
        .or_else(|| occs.first())
        .expect("expected second assembly occurrence")
        .id;
    (first, second)
}

fn geom_ref(occurrence: u64, entity: &str) -> ConstraintGeomRef {
    ConstraintGeomRef {
        occurrence,
        entity: entity.into(),
    }
}

fn dispatch_mate(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    c.assembly_constraints().add_mate(&AddMateArgs {
        a: i.a.clone(),
        b: i.b.clone(),
        offset: i.value * MM_TO_CM,
        solution: if i.solution == 1 {
            "aligned"
        } else {
            "opposed"
        }
        .into(),
    })
}

fn dispatch_flush(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    c.assembly_constraints().add_flush(&AddFlushArgs {
        a: i.a.clone(),
        b: i.b.clone(),
        offset: i.value * MM_TO_CM,
    })
}

fn dispatch_angle(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    let sol = match i.solution {
        0 => "directed",
        1 => "undirected",
        _ => "reference-vector",
    };
    c.assembly_constraints().add_angle(&AddAngleArgs {
        a: i.a.clone(),
        b: i.b.clone(),
        angle: i.value.to_radians(),
        solution: sol.into(),
        reference_vector: i.third.clone(),
    })
}

fn dispatch_tangent(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    c.assembly_constraints().add_tangent(&AddTangentArgs {
        a: i.a.clone(),
        b: i.b.clone(),
        inside: i.solution == 0,
    })
}

fn dispatch_insert(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    c.assembly_constraints().add_insert(&AddInsertArgs {
        a: i.a.clone(),
        b: i.b.clone(),
        offset: i.value * MM_TO_CM,
        aligned: i.solution == 1,
    })
}

fn dispatch_symmetry(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    c.assembly_constraints().add_symmetry(&AddSymmetryArgs {
        a: i.a.clone(),
        b: i.b.clone(),
        plane: i.third.clone(),
    })
}

fn dispatch_rotate_rotate(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    c.assembly_constraints()
        .add_rotate_rotate(&AddRotateRotateArgs {
            a: i.a.clone(),
            b: i.b.clone(),
            ratio: i.value,
        })
}

fn dispatch_rotate_translate(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    c.assembly_constraints()
        .add_rotate_translate(&AddRotateTranslateArgs {
            a: i.a.clone(),
            b: i.b.clone(),
            distance: i.value * MM_TO_CM,
        })
}

fn dispatch_transitional(
    c: &Client<&WireCaller>,
    i: &ConstraintInput,
) -> Result<ConstraintResult, oblikovati_api::Error> {
    c.assembly_constraints()
        .add_transitional(&AddTransitionalArgs {
            a: i.a.clone(),
            b: i.b.clone(),
        })
}

pub(super) fn commit_constraint_wire(
    world: &mut BddWorld,
    kind: &str,
    solution: u8,
    value: f64,
    first_entity: &str,
    second_entity: &str,
    third_entity: &str,
) -> u64 {
    let spec = CONSTRAINT_SPECS
        .iter()
        .find(|s| s.kind == kind)
        .unwrap_or_else(|| panic!("unsupported constraint kind {kind:?}"));
    let (occ_a, occ_b) = resolve_occ_pair(world);
    // A work plane belongs to the assembly, which has the occurrence number zero.
    let third = match third_entity.starts_with("Work Plane") {
        true => [0, occ_b],
        false => [occ_b, occ_a],
    };
    let input = ConstraintInput {
        solution,
        value,
        a: geometry_ref(world, [occ_a, occ_b], first_entity),
        b: geometry_ref(world, [occ_b, occ_a], second_entity),
        third: geometry_ref(world, third, third_entity),
    };
    record_wire(world, spec.method);
    let client = world.client().expect("wire client");
    let res =
        (spec.dispatch)(&client, &input).unwrap_or_else(|e| panic!("{} failed: {e}", spec.method));
    res.constraint.id
}

pub(super) fn set_limits_wire(world: &mut BddWorld, id: u64, limits: ConstraintLimits) {
    ensure_assembly_document(world);
    record_wire(world, "assemblyConstraints.setLimits");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .set_limits(&SetConstraintLimitsArgs { id, limits })
        .unwrap_or_else(|e| panic!("assemblyConstraints.setLimits({id}) failed: {e}"));
}

#[allow(dead_code)]
pub(super) fn delete_constraint_wire(world: &mut BddWorld, id: u64) {
    ensure_assembly_document(world);
    record_wire(world, "assemblyConstraints.delete");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .delete(&DeleteAssemblyConstraintArgs { id })
        .unwrap_or_else(|e| panic!("assemblyConstraints.delete({id}) failed: {e}"));
    solve_and_refresh_wire(world);
}

pub(super) fn list_constraints_wire(world: &BddWorld) -> Vec<AssemblyConstraintInfo> {
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .list(&EmptyObject::default())
        .expect("assemblyConstraints.list should succeed")
        .constraints
        .unwrap_or_default()
}

/// Reads constraint health without solving, so a `#[then]` step observes the committed
/// pose instead of producing a new one.
pub(super) fn constraints_health_wire(world: &mut BddWorld) -> AssemblyHealthResult {
    record_wire(world, "assemblyConstraints.health");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .health(&EmptyObject::default())
        .unwrap_or_else(|e| panic!("assemblyConstraints.health: {e}"))
}

pub(super) fn refresh_constraints_wire(world: &mut BddWorld) {
    let listed = list_constraints_wire(world);
    world.assembly.relationship_names = listed.into_iter().map(|i| i.name).collect();
    refresh_assembly_state(world);
}

pub(super) fn solve_and_refresh_wire(world: &mut BddWorld) -> AssemblyHealthResult {
    record_wire(world, "assemblyConstraints.solve");
    let client = world.client().expect("wire client");
    let health = client
        .assembly_constraints()
        .solve(&EmptyObject::default())
        .expect("assemblyConstraints.solve should succeed");
    refresh_constraints_wire(world);
    health
}

pub(super) fn add_rigid_joint_wire(world: &mut BddWorld, gap: f64) {
    let (a, b) = resolve_occ_pair(world);
    record_wire(world, "assemblyJoints.addRigid");
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .add_rigid(&AddJointArgs {
            a: geom_ref(a, "Center Point"),
            b: geom_ref(b, "Center Point"),
            gap,
            flip: false,
        })
        .expect("assemblyJoints.addRigid should succeed");
    refresh_assembly_state(world);
}

pub(super) fn add_suppressed_rotational_joint_wire(world: &mut BddWorld) {
    let (occ_a, occ_b) = resolve_occ_pair(world);
    record_wire(world, "assemblyJoints.addRotational");
    let added = world
        .client()
        .expect("wire client")
        .assembly_joints()
        .add_rotational(&AddJointArgs {
            a: geom_ref(occ_b, "Center Point"),
            b: geom_ref(occ_a, "Center Point"),
            flip: false,
            gap: 0.0,
        })
        .expect("assemblyJoints.addRotational should succeed");
    right_click_widget_live(world, &added.joint.name);
    click_widget_live(world, "Suppress");
    refresh_assembly_state(world);
}

pub(super) fn undo_wire(world: &mut BddWorld) {
    record_wire(world, "transactions.undo");
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo should succeed");
    refresh_constraints_wire(world);
}

pub(super) fn redo_wire(world: &mut BddWorld) {
    record_wire(world, "transactions.redo");
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo should succeed");
    refresh_constraints_wire(world);
}
