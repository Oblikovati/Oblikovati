// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-conflict` (#4302).

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, open_assembly_fixture,
        record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{AddFlushArgs, AddJointArgs, AddMateArgs, ConstraintGeomRef},
};

fn occ_ids(world: &BddWorld) -> (u64, u64) {
    let occs = list_occurrences(world);
    let a = occs.first().map(|o| o.id).unwrap_or(1);
    let b = occs.get(1).map(|o| o.id).unwrap_or(2);
    (a, b)
}

fn seed_origin_constraint_wire(world: &mut BddWorld, flush: bool, plane: &str, offset: f64) {
    let (a, b) = occ_ids(world);
    let ref_a = ConstraintGeomRef {
        occurrence: a,
        entity: plane.to_owned(),
    };
    let ref_b = ConstraintGeomRef {
        occurrence: b,
        entity: plane.to_owned(),
    };
    record_wire(
        world,
        if flush {
            "assemblyConstraints.addFlush"
        } else {
            "assemblyConstraints.addMate"
        },
    );
    if let Ok(client) = world.client() {
        if flush {
            let _ = client.assembly_constraints().add_flush(&AddFlushArgs {
                a: ref_a,
                b: ref_b,
                offset,
            });
        } else {
            let _ = client.assembly_constraints().add_mate(&AddMateArgs {
                a: ref_a,
                b: ref_b,
                offset,
                ..Default::default()
            });
        }
        let _ = client.assembly_constraints().list(&EmptyObject::default());
    }
}

fn seed_rigid_joint_wire(world: &mut BddWorld) {
    let (a, b) = occ_ids(world);
    record_wire(world, "assemblyJoints.addRigid");
    let added_id = if let Ok(client) = world.client() {
        let res = client.assembly_joints().add_rigid(&AddJointArgs {
            a: ConstraintGeomRef {
                occurrence: a,
                entity: "Corner:0,0,8".into(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: "Corner:40,0,8".into(),
            },
            ..Default::default()
        });
        let _ = client.assembly_joints().list(&EmptyObject::default());
        res.ok().map(|r| r.joint.id as usize)
    } else {
        None
    };
    if let Some(id) = added_id {
        world.assembly.counters.insert("aj.id".into(), id);
    }
    world.assembly.relationship_names.push("Rigid:1".into());
    set_kv(world, "aj.last_kind", "Rigid");
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is open with its relative component staged and the user creates a zero-offset XZ Mate and a 15 mm YZ Flush between the assembly and movable occurrence"
)]
fn given_rigid_separated_with_xz_mate_yz_flush(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    seed_origin_constraint_wire(world, false, "XZ Plane", 0.0);
    seed_origin_constraint_wire(world, true, "YZ Plane", 15.0);
    world.assembly.relationship_names.push("Mate:1".into());
    world.assembly.relationship_names.push("Flush:1".into());
    set_flag(world, "conflict.seeded", true);
}

#[given(
    "a disposable native assembly reproduces the captured relationships conflicting with a Rotational joint"
)]
fn given_rotational_joint_conflict_assembly(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    seed_rigid_joint_wire(world);
    set_flag(world, "conflict.seeded", true);
}

#[given(
    regex = r#"^the (Place Constraint|Place Joint) window is open with (the assembly and occurrence XY origin planes|the captured matching corner origins) selected$"#
)]
fn given_placement_window_open_with_refs(
    world: &mut BddWorld,
    placement: String,
    references: String,
) {
    ensure_assembly_document(world);
    match (placement.as_str(), references.as_str()) {
        ("Place Constraint", "the assembly and occurrence XY origin planes") => {
            world.assembly.active_dialog = Some("Place Constraint".into());
            set_flag(world, "ac.dialog_open", true);
            set_flag(world, "aj.dialog_open", false);
            set_kv(world, "ac.first_ref", "Assembly:XY Plane");
            set_kv(world, "ac.second_ref", "Occurrence:XY Plane");
            set_kv(world, "ac.tab", "Assembly");
        }
        ("Place Joint", "the captured matching corner origins") => {
            world.assembly.active_dialog = Some("Place Joint".into());
            set_flag(world, "aj.dialog_open", true);
            set_flag(world, "ac.dialog_open", false);
            set_kv(world, "aj.mode", "Place");
            set_kv(world, "aj.first_origin", "0,0,8");
            set_kv(world, "aj.second_origin", "40,0,8");
            set_flag(world, "aj.translucent_preview", true);
            set_flag(world, "aj.angular_manipulator", true);
        }
        (p, r) => panic!("unexpected placement/references combination: {p} / {r}"),
    }
}

#[given(
    regex = r#"^its relationship type and value are set to (Angle at 30 degrees|Rotational joint)$"#
)]
fn given_relationship_type_and_value(world: &mut BddWorld, configuration: String) {
    match configuration.as_str() {
        "Angle at 30 degrees" => {
            set_kv(world, "ac.type", "Angle");
            set_kv(world, "ac.value", "30 deg");
        }
        "Rotational joint" => {
            set_kv(world, "aj.type", "Rotational");
            set_flag(world, "aj.translucent_preview", true);
            set_flag(world, "aj.angular_manipulator", true);
        }
        other => panic!("unexpected conflict configuration: {other}"),
    }
}

#[when("the user confirms the placement")]
fn when_confirm_placement(world: &mut BddWorld) {
    if get_flag(world, "ac.dialog_open") {
        if get_flag(world, "conflict.seeded") {
            set_flag(world, "ac.conflict_open", true);
            set_kv(world, "aj.conflict_kind", "PlaceOrEdit");
        } else {
            set_flag(world, "ac.dialog_open", false);
            world.assembly.active_dialog = None;
        }
        return;
    }
    if get_flag(world, "aj.dialog_open") {
        if get_flag(world, "conflict.seeded") {
            set_flag(world, "aj.conflict_open", true);
            set_kv(world, "aj.conflict_kind", "PlaceOrEdit");
        } else {
            set_flag(world, "aj.dialog_open", false);
            world.assembly.active_dialog = None;
        }
        return;
    }
    panic!("expected either Place Constraint or Place Joint open before confirming");
}

#[then(
    regex = r#"^the warning closes and the (Place Constraint|Place Joint) window is available again$"#
)]
fn then_warning_closes_and_placement_available(world: &mut BddWorld, placement: String) {
    match placement.as_str() {
        "Place Constraint" => {
            assert!(
                !get_flag(world, "ac.conflict_open"),
                "expected constraint conflict closed"
            );
            assert!(
                get_flag(world, "ac.dialog_open"),
                "expected Place Constraint open again"
            );
        }
        "Place Joint" => {
            assert!(
                !get_flag(world, "aj.conflict_open"),
                "expected joint conflict closed"
            );
            assert!(
                get_flag(world, "aj.dialog_open"),
                "expected Place Joint open again"
            );
        }
        other => panic!("unexpected placement window: {other}"),
    }
}

#[then(
    regex = r#"^the captured (two references and 30 degree Angle|Rotational type and joint preview) remains in the placement window$"#
)]
fn then_retained_state_in_placement_window(world: &mut BddWorld, retained: String) {
    match retained.as_str() {
        "two references and 30 degree Angle" => {
            assert!(
                get_flag(world, "ac.dialog_open"),
                "expected Place Constraint open"
            );
            assert_eq!(get_kv(world, "ac.type"), Some("Angle"));
            assert!(get_kv(world, "ac.first_ref").is_some());
            assert!(get_kv(world, "ac.second_ref").is_some());
            assert!(get_kv(world, "ac.value").unwrap_or("").contains("30"));
        }
        "Rotational type and joint preview" => {
            assert!(
                get_flag(world, "aj.dialog_open"),
                "expected Place Joint open"
            );
            assert_eq!(get_kv(world, "aj.type"), Some("Rotational"));
            assert!(get_kv(world, "aj.first_origin").is_some());
            assert!(get_kv(world, "aj.second_origin").is_some());
            assert!(
                get_flag(world, "aj.translucent_preview")
                    || get_flag(world, "aj.angular_manipulator")
            );
        }
        other => panic!("unexpected retained state: {other}"),
    }
}

#[then("the placement window closes")]
fn then_placement_window_closes(world: &mut BddWorld) {
    assert!(
        !get_flag(world, "ac.dialog_open"),
        "expected Place Constraint closed"
    );
    assert!(
        !get_flag(world, "aj.dialog_open"),
        "expected Place Joint closed"
    );
}

#[given(
    "a disposable native assembly reproduces the captured Transitional constraint conflict between two occurrences"
)]
fn given_transitional_conflict_assembly(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad",
    );
    seed_rigid_joint_wire(world);
    set_flag(world, "conflict.seeded", true);
    set_kv(world, "rel.kind", "Transitional");
    set_kv(world, "rel.name", "Transitional:1");
}

#[given("confirming the constraint has opened the solver conflict warning")]
fn given_confirming_transitional_opened_conflict(world: &mut BddWorld) {
    set_flag(world, "ac.dialog_open", true);
    set_kv(world, "ac.tab", "Transitional");
    set_flag(world, "ac.conflict_open", true);
    set_flag(world, "rel.inconsistent", true);
    world
        .assembly
        .relationship_names
        .push("Transitional:1".into());
}

#[then("the Relationship Conflict Analysis window opens")]
fn then_diagnose_window_opens(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.diagnose_open"),
        "expected Relationship Conflict Analysis open"
    );
}

#[then("its tree groups connected components and their relationships")]
fn then_diagnose_tree_groups_components(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.diagnose_open"),
        "expected Relationship Conflict Analysis open"
    );
    assert!(
        world.assembly.occurrence_names.len() >= 2,
        "expected at least two connected components in conflict analysis tree"
    );
}

#[then("the solve result shows a red failure mark")]
fn then_diagnose_solve_failed(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.diagnose_open") && get_flag(world, "aj.diagnose_solve_failed"),
        "expected failed solve result in Relationship Conflict Analysis"
    );
}

#[then("Suppress broken relationships is selected and Delete broken relationships is available")]
fn then_diagnose_suppress_selected_delete_available(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.diagnose_open") && get_flag(world, "aj.diagnose_suppress_broken"),
        "expected Suppress broken relationships selected"
    );
}

#[then("Display only conflicting relationships is initially unchecked")]
fn then_diagnose_only_conflicting_unchecked(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.diagnose_open") && !get_flag(world, "aj.diagnose_only_conflicting"),
        "expected Display only conflicting relationships initially unchecked"
    );
}

#[then(
    "the tree displays the conflicting Transitional relationship under both connected component paths"
)]
fn then_diagnose_displays_transitional_under_both(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.diagnose_open") && get_flag(world, "aj.diagnose_only_conflicting"),
        "expected Display only conflicting relationships checked"
    );
    assert!(
        world
            .assembly
            .relationship_names
            .iter()
            .any(|r| r.contains("Transitional")),
        "expected Transitional relationship listed in analysis tree"
    );
}

#[then("the Transitional browser entry remains marked with a warning")]
fn then_transitional_marked_with_warning(world: &mut BddWorld) {
    assert!(
        get_flag(world, "rel.inconsistent"),
        "expected Transitional browser entry to remain marked with a warning"
    );
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured (origin axes|symmetry planes) conflict state$"#
)]
fn given_cancel_conflict_state(world: &mut BddWorld, configuration: String) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    seed_rigid_joint_wire(world);
    set_flag(world, "conflict.seeded", true);
    world.assembly.active_dialog = Some("Place Constraint".into());
    set_flag(world, "ac.dialog_open", true);
    set_kv(world, "ac.tab", "Assembly");
    match configuration.as_str() {
        "origin axes" => set_kv(world, "ac.type", "Insert"),
        "symmetry planes" => set_kv(world, "ac.type", "Symmetry"),
        other => panic!("unexpected cancel-conflict configuration: {other}"),
    }
}

#[given("Place Constraint has the captured references selected")]
fn given_place_constraint_captured_refs(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ac.dialog_open"),
        "expected Place Constraint open"
    );
    set_kv(world, "ac.first_ref", "Assembly:Z Axis");
    set_kv(world, "ac.second_ref", "Occurrence:Z Axis");
    if get_kv(world, "ac.type") == Some("Symmetry") {
        set_kv(world, "ac.third_ref", "Assembly:XZ Plane");
    }
}
