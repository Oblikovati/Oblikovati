// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-conflict` (#4302).

use super::common_relationship_suppression::create_origin_plane_mate_gui;
use crate::{
    a11y::A11yNode,
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, ensure_assembly_document, list_occurrences,
        open_assembly_fixture, record_wire, wait_for_widget,
    },
    steps::expect,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{AddFlushArgs, AddJointArgs, AddMateArgs, ConstraintGeomRef};

fn occ_ids(world: &BddWorld) -> (u64, u64) {
    let occs = list_occurrences(world);
    (
        occs.first().expect("first occurrence").id,
        occs.get(1).expect("second occurrence").id,
    )
}

/// Builds the origin-entity reference both conflict seeds send over the wire.
fn origin_ref(occurrence: u64, plane: &str) -> ConstraintGeomRef {
    ConstraintGeomRef {
        occurrence,
        entity: plane.to_owned(),
    }
}

/// Records and sends a wire Flush between two origin references; returns the constraint name.
fn add_origin_flush_wire(
    world: &mut BddWorld,
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    offset: f64,
) -> String {
    record_wire(world, "assemblyConstraints.addFlush");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_flush(&AddFlushArgs { a, b, offset })
        .expect("assemblyConstraints.addFlush should succeed")
        .constraint
        .name
}

/// Records and sends a wire Mate between two origin references; returns the constraint name.
fn add_origin_mate_wire(
    world: &mut BddWorld,
    a: ConstraintGeomRef,
    b: ConstraintGeomRef,
    offset: f64,
) -> String {
    record_wire(world, "assemblyConstraints.addMate");
    world
        .client()
        .expect("wire client")
        .assembly_constraints()
        .add_mate(&AddMateArgs {
            a,
            b,
            offset,
            ..Default::default()
        })
        .expect("assemblyConstraints.addMate should succeed")
        .constraint
        .name
}

fn seed_origin_constraint_wire(world: &mut BddWorld, flush: bool, plane: &str, offset: f64) {
    let (a, b) = occ_ids(world);
    let (ref_a, ref_b) = (origin_ref(a, plane), origin_ref(b, plane));
    let name = if flush {
        add_origin_flush_wire(world, ref_a, ref_b, offset)
    } else {
        add_origin_mate_wire(world, ref_a, ref_b, offset)
    };
    world.assembly.relationship_names.push(name);
}

fn seed_rigid_joint_wire(world: &mut BddWorld) {
    let (a, b) = occ_ids(world);
    record_wire(world, "assemblyJoints.addRigid");
    let added = world
        .client()
        .expect("wire client")
        .assembly_joints()
        .add_rigid(&AddJointArgs {
            a: ConstraintGeomRef {
                occurrence: a,
                entity: "Center Point".into(),
            },
            b: ConstraintGeomRef {
                occurrence: b,
                entity: "Center Point".into(),
            },
            ..Default::default()
        })
        .expect("assemblyJoints.addRigid should succeed");
    world.assembly.relationship_names.push(added.joint.name);
}

#[given(
    "a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate.oad` is open with its relative component staged and the user creates a zero-offset XZ Mate and a 15 mm YZ Flush between the assembly and movable occurrence"
)]
fn given_rigid_separated_with_xz_mate_yz_flush(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    let occs = list_occurrences(world);
    let movable = &occs[1].name;
    create_origin_plane_mate_gui(world, "Mate", "XZ Plane", movable, None, "Mate:1");
    create_origin_plane_mate_gui(
        world,
        "Flush",
        "YZ Plane",
        movable,
        Some(("Offset", "15 mm")),
        "Flush:1",
    );
}

#[given(
    "a disposable native assembly reproduces the captured relationships conflicting with a Rotational joint"
)]
fn given_rotational_joint_conflict_assembly(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    // The gap of 5 mm contradicts a Rotational joint of the same origins.
    super::assembly_joint_dialog::create_joint_gui(world, "Rigid", Some(5.0), None);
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
    let occs = list_occurrences(world);
    let ribbon_btn = match (placement.as_str(), references.as_str()) {
        ("Place Constraint", "the assembly and occurrence XY origin planes") => "Constrain",
        ("Place Joint", "the captured matching corner origins") => "Joint",
        (p, r) => panic!("unexpected placement/references combination: {p} / {r}"),
    };
    click_widget_live(world, "Origin");
    click_widget_live(world, ribbon_btn);
    wait_for_widget(world, &placement);
    if placement == "Place Constraint" {
        click_widget_live(world, "XY Plane");
        click_widget_live(world, &format!("XY Plane ({})", occs[1].name));
    } else {
        click_widget_live(world, &format!("YZ Plane ({})", occs[1].name));
        click_widget_live(world, &format!("YZ Plane ({})", occs[0].name));
        wait_for_widget(world, "Joint Confirmation");
        click_widget_live(world, "Yes");
    }
    world.assembly.active_dialog = Some(placement);
}

#[given(
    regex = r#"^its relationship type and value are set to (Angle at 30 degrees|Rotational joint)$"#
)]
fn given_relationship_type_and_value(world: &mut BddWorld, configuration: String) {
    match configuration.as_str() {
        "Angle at 30 degrees" => {
            click_widget_live(world, "Angle");
            super::assembly_joint_dialog::replace_field_text(world, "Angle", "30 deg");
        }
        "Rotational joint" => {
            click_widget_live(world, "Type:");
            click_widget_live(world, "Rotational");
        }
        other => panic!("unexpected conflict configuration: {other}"),
    }
}

#[when("the user confirms the placement")]
fn when_confirm_placement(world: &mut BddWorld) {
    let active = world
        .assembly
        .active_dialog
        .as_deref()
        .expect("expected Place Constraint or Place Joint open before confirming");
    wait_for_widget(world, active);
    click_widget_live(world, "OK");
}

#[then(
    regex = r#"^the warning closes and the (Place Constraint|Place Joint) window is available again$"#
)]
fn then_warning_closes_and_placement_available(world: &mut BddWorld, placement: String) {
    assert_widget_absent(world, "Joint Conflict");
    assert_widget_absent(world, "Assembly Solver Warning");
    wait_for_widget(world, &placement);
}

#[then(
    regex = r#"^the captured (two references and 30 degree Angle|Rotational type and joint preview) remains in the placement window$"#
)]
fn then_retained_state_in_placement_window(world: &mut BddWorld, retained: String) {
    match retained.as_str() {
        "two references and 30 degree Angle" => {
            expect::field_value(world, "Angle", "30 deg");
            // OK is on only while both references are selected.
            expect::widget_enabled(world, &["OK"], true);
        }
        "Rotational type and joint preview" => {
            wait_for_widget(world, "Type: Rotational");
            expect::widget_enabled(world, &["OK"], true);
        }
        other => panic!("unexpected retained state: {other}"),
    }
}

#[then("the placement window closes")]
fn then_placement_window_closes(world: &mut BddWorld) {
    assert_widget_absent(world, "Place Constraint");
    assert_widget_absent(world, "Place Joint");
    world.assembly.active_dialog = None;
}

#[given(
    "a disposable native assembly reproduces the captured Transitional constraint conflict between two occurrences"
)]
fn given_transitional_conflict_assembly(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/assembly-constraint-curved-unique-candidate/assembly.oad",
    );
    super::assembly_joint_dialog::create_joint_gui(world, "Rigid", None, None);
    seed_rigid_joint_wire(world);
}

#[given("confirming the constraint has opened the solver conflict warning")]
fn given_confirming_transitional_opened_conflict(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    click_widget_live(world, "Origin");
    click_widget_live(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    click_widget_live(world, "Transitional");
    // A Transitional constraint holds two surfaces together. The rigid joint keeps these two at a
    // right angle.
    click_widget_live(world, &format!("YZ Plane ({})", occs[0].name));
    click_widget_live(world, &format!("XZ Plane ({})", occs[1].name));
    click_widget_live(world, "OK");
    wait_for_widget(world, "Diagnose the relationship");
}

const ANALYSIS: &str = "Relationship Conflict Analysis";

/// The rows of the tree in the analysis window; the browser can have rows with the same names.
fn analysis_rows(world: &BddWorld) -> Vec<A11yNode> {
    let window = wait_for_widget(world, ANALYSIS);
    let [left, top, width, height] = window.bounds.expect("the analysis window has an area");
    let is_inside = |node: &A11yNode| {
        node.center().is_some_and(|[x, y]| {
            (left..left + width).contains(&x) && (top..top + height).contains(&y)
        })
    };
    let nodes = world.query_widgets().expect("query the analysis window");
    let rows = nodes.into_iter().filter(|node| node.role == "tree item");
    rows.filter(is_inside).collect()
}

#[then("the Relationship Conflict Analysis window opens")]
fn then_diagnose_window_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[ANALYSIS], true);
}

#[then("its tree groups connected components and their relationships")]
fn then_diagnose_tree_groups_components(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let names: Vec<String> = analysis_rows(world)
        .into_iter()
        .map(|row| row.name)
        .collect();
    let mut groups = Vec::new();
    for occ in occs.iter().take(2) {
        let at = names.iter().position(|name| *name == occ.name);
        groups.push(at.unwrap_or_else(|| panic!("no component {:?} in {names:?}", occ.name)));
    }
    // Each component has its relationships below it.
    let first = &names[groups[0] + 1..groups[1]];
    let second = &names[groups[1] + 1..];
    for own in [first, second] {
        let has_joint = own.iter().any(|name| name.starts_with("Rigid"));
        assert!(
            has_joint,
            "expected the Rigid joint in {own:?} of {names:?}"
        );
    }
}

#[then("the solve result shows a red failure mark")]
fn then_diagnose_solve_failed(world: &mut BddWorld) {
    expect::text_shown(world, &["Solve result: failed"]);
    expect::red_text(world, "Solve result: failed");
}

#[then("Suppress broken relationships is selected and Delete broken relationships is available")]
fn then_diagnose_suppress_selected_delete_available(world: &mut BddWorld) {
    expect::radio_chosen(world, "Suppress broken relationships");
    expect::widget_checked(world, &["Delete broken relationships"], false);
    expect::widget_enabled(world, &["Delete broken relationships"], true);
}

#[then("Display only conflicting relationships is initially unchecked")]
fn then_diagnose_only_conflicting_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Display only conflicting relationships"], false);
}

#[then(
    "the tree displays the conflicting Transitional relationship under both connected component paths"
)]
fn then_diagnose_displays_transitional_under_both(world: &mut BddWorld) {
    expect::widget_checked(world, &["Display only conflicting relationships"], true);
    let rows = analysis_rows(world);
    let is_it = |row: &&A11yNode| row.name.starts_with("Transitional") && row.value == "conflict";
    let found = rows.iter().filter(is_it).count();
    assert_eq!(
        found, 2,
        "expected Transitional below both components: {rows:?}"
    );
}

#[then("the Transitional browser entry remains marked with a warning")]
fn then_transitional_marked_with_warning(world: &mut BddWorld) {
    expect::field_value(world, "Transitional:1", "(conflict)");
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured (origin axes|symmetry planes) conflict state$"#
)]
fn given_cancel_conflict_state(world: &mut BddWorld, configuration: String) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
    super::assembly_joint_dialog::create_joint_gui(world, "Rigid", None, None);
    seed_origin_constraint_wire(world, false, "XZ Plane", 0.0);
    click_widget_live(world, "Origin");
    click_widget_live(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    world.assembly.active_dialog = Some("Place Constraint".into());
    match configuration.as_str() {
        "origin axes" => click_widget_live(world, "Insert"),
        "symmetry planes" => {
            click_widget_live(world, "Symmetry");
            wait_for_widget(world, "3")
        }
        other => panic!("unexpected cancel-conflict configuration: {other}"),
    };
}

#[given("Place Constraint has the captured references selected")]
fn given_place_constraint_captured_refs(world: &mut BddWorld) {
    wait_for_widget(world, "Place Constraint");
    wait_for_widget(world, "1");
    wait_for_widget(world, "2");
    let occs = list_occurrences(world);
    if world.find_widget("3").is_ok() {
        // The mirror image of a YZ plane in an XY plane is a YZ plane, thus an XZ plane conflicts.
        click_widget_live(world, &format!("YZ Plane ({})", occs[0].name));
        click_widget_live(world, &format!("XZ Plane ({})", occs[1].name));
        click_widget_live(world, &format!("XY Plane ({})", occs[0].name));
    } else {
        // The rigid joint holds these axes at a right angle.
        click_widget_live(world, &format!("X Axis ({})", occs[0].name));
        click_widget_live(world, &format!("Y Axis ({})", occs[1].name));
    }
}
