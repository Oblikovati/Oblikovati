// SPDX-License-Identifier: GPL-2.0-only
//! Given step bindings for `features/assembly/assembly-joint-dialog` (#4302).

use super::{
    add_joint_wire, open_drive_joint, open_place_joint, push_joint_limits_wire,
    push_joint_state_wire, sync_type_capabilities,
};
use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_kv, list_occurrences, open_assembly_fixture, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::given;

fn open_rigid_separated(world: &mut BddWorld) {
    open_assembly_fixture(
        world,
        "fixtures/cad/rigid-assembly-separated-relative-candidate.oad",
    );
}

#[given("a new unsaved metric assembly is active in the MCAD Software")]
fn given_new_unsaved_metric_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/assembly-one-occurrence.oad");
}

#[given(
    r#"`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is placed once as "LayoutComponent:1" without saving the assembly"#
)]
fn given_place_layout_component_once(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.occurrence_names = vec!["LayoutComponent:1".into()];
    world.assembly.grounded_occurrences = vec!["LayoutComponent:1".into()];
}

#[given(r#"it contains one visible occurrence named "LayoutComponent:1""#)]
fn given_one_visible_layout_component(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == "LayoutComponent:1")
            || !list_occurrences(world).is_empty(),
        "expected LayoutComponent:1 visible"
    );
}

#[given("its Relationships branch is empty")]
fn given_relationships_empty(world: &mut BddWorld) {
    assert!(world.assembly.relationship_names.is_empty());
}

#[given(
    regex = r#"^(?:the saved assembly fixture "fixtures/cad/two-occurrences-ungrounded\.oad" is open in the MCAD Software|a writable copy of `fixtures/cad/two-occurrences-ungrounded\.oad` is open with no relationship in the MCAD Software)$"#
)]
fn given_two_occurrences_ungrounded(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/two-occurrences-ungrounded.oad");
}

#[given(
    regex = r#"^(?:a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate\.oad` is staged with its relative `extrusion/extrusion-rect-8mm\.opd` component|a disposable native assembly contains two visible solid(?: component)? occurrences(?: with no conflicting relationship between them)?)$"#
)]
fn given_rigid_separated_disposable(world: &mut BddWorld) {
    open_rigid_separated(world);
}

#[given(
    regex = r#"^(?:both component occurrences are visible|the first and second component occurrences are visible|one of those occurrences is ungrounded and can move|the two solid occurrences are visible, with the first grounded and the second movable|the first solid occurrence is grounded and visible|the second solid occurrence is movable and the first is grounded and visible|the connected components are visible in the viewport|its connected components are visible in the viewport)$"#
)]
fn given_occurrences_visible(world: &mut BddWorld) {
    assert!(
        list_occurrences(world).len() >= 2 || world.assembly.occurrence_names.len() >= 2,
        "expected two visible occurrences"
    );
}

#[given(
    "a native assembly has two visible solid occurrences and existing relationships that conflict with the proposed rotational joint"
)]
fn given_conflicting_rotational_assembly(world: &mut BddWorld) {
    open_rigid_separated(world);
    add_joint_wire(world, "Rigid", 0.0);
    set_flag(world, "conflict.seeded", true);
}

#[given(
    "Place Joint has matching corner origins selected on those occurrences and Type is Rotational"
)]
fn given_place_joint_conflicting_rotational_selected(world: &mut BddWorld) {
    open_place_joint(world);
    sync_type_capabilities(world, "Rotational");
    set_kv(world, "aj.first_origin", "0,0,8");
    set_kv(world, "aj.second_origin", "40,0,8");
    set_flag(world, "aj.ok_enabled", true);
    set_flag(world, "aj.apply_enabled", true);
    set_flag(world, "aj.translucent_preview", true);
}

#[given(
    "Place Joint has the grounded first occurrence's top-face local (0, 0, 8) mm corner and the movable second occurrence's top-face local (40, 0, 8) mm corner selected"
)]
fn given_place_joint_reconstructed_corners(world: &mut BddWorld) {
    open_place_joint(world);
    set_kv(world, "aj.first_origin", "0,0,8");
    set_kv(world, "aj.second_origin", "40,0,8");
    set_flag(world, "aj.ok_enabled", true);
    set_flag(world, "aj.apply_enabled", true);
    set_flag(world, "aj.translucent_preview", true);
}

#[given("Type is Rotational")]
fn given_type_is_rotational(world: &mut BddWorld) {
    sync_type_capabilities(world, "Rotational");
}

#[given(
    "the user creates a Rigid joint between the top-face local (0, 0, 8) mm corners of the grounded first occurrence and movable second occurrence"
)]
fn given_create_rigid_top_corners(world: &mut BddWorld) {
    add_joint_wire(world, "Rigid", 0.0);
}

#[given(
    regex = r#"^the user creates a (Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint(?: with (?:a 0 mm|zero) gap)? between the movable second occurrence and the grounded first occurrence( and names it "Capture Cylindrical"| and sets its gap to (minus )?5 mm(?:, and zooms to both components)?|, sets its gap to 5 mm, and zooms to both components| and enables (Lock|Protect))?$"#
)]
fn given_create_typed_joint(world: &mut BddWorld, kind_name: String, suffix: String) {
    let gap = if suffix.contains("minus 5 mm") {
        -5.0
    } else if suffix.contains("5 mm") {
        5.0
    } else {
        0.0
    };
    add_joint_wire(world, &kind_name, gap);
    if suffix.contains("Capture Cylindrical") {
        set_kv(world, "aj.committed_name", "Capture Cylindrical");
        set_kv(world, "aj.name", "Capture Cylindrical");
    } else if suffix.contains("enables Lock") {
        set_flag(world, "aj.locked", true);
        push_joint_state_wire(world);
    } else if suffix.contains("enables Protect") {
        set_flag(world, "aj.protected", true);
        push_joint_state_wire(world);
    }
}

#[given(
    "an assembly has the captured Ball joint configuration with Lock enabled and Protect disabled"
)]
fn given_captured_ball_locked(world: &mut BddWorld) {
    open_rigid_separated(world);
    add_joint_wire(world, "Ball", 0.0);
    set_flag(world, "aj.locked", true);
    set_flag(world, "aj.protected", false);
    push_joint_state_wire(world);
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured(?: Planar joint)? conflict between two solid occurrences$"#
)]
fn given_captured_conflict_assembly(world: &mut BddWorld) {
    open_rigid_separated(world);
    add_joint_wire(world, "Rigid", 0.0);
    set_flag(world, "conflict.seeded", true);
}

#[given(
    "a disposable native assembly reproduces the captured Rigid joint origin replacement conflict"
)]
fn given_captured_rigid_origin_replacement_conflict(world: &mut BddWorld) {
    open_rigid_separated(world);
    add_joint_wire(world, "Rigid", -5.0);
    set_flag(world, "conflict.seeded", true);
    set_flag(world, "aj.unsuppress_conflict", true);
}

#[given("a disposable native assembly reproduces the captured suppressed Rigid origin replacement")]
fn given_captured_suppressed_rigid_replacement(world: &mut BddWorld) {
    given_captured_rigid_origin_replacement_conflict(world);
    set_flag(world, "aj.suppressed", true);
    set_flag(world, "rel.suppressed", true);
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured protected Rotational joint(?: and its connected solids| between two solid occurrences)$"#
)]
fn given_captured_protected_rotational(world: &mut BddWorld) {
    open_rigid_separated(world);
    add_joint_wire(world, "Rotational", 0.0);
    set_flag(world, "aj.protected", true);
    set_flag(world, "conflict.seeded", true);
    push_joint_state_wire(world);
}

#[given(
    regex = r#"^(?:Place Joint is open with no (?:joint )?origins selected|Place Joint is open with Type Automatic and no origins selected)$"#
)]
fn given_place_joint_open_empty(world: &mut BddWorld) {
    if world.process.is_none() {
        open_rigid_separated(world);
    }
    open_place_joint(world);
}

#[given("Place Joint is open with Type Slider and its first origin selector active")]
fn given_place_joint_open_slider(world: &mut BddWorld) {
    open_place_joint(world);
    sync_type_capabilities(world, "Slider");
}

#[given("Place Joint is open with Type Planar and an origin selected on the movable occurrence")]
fn given_place_joint_open_planar_first(world: &mut BddWorld) {
    open_place_joint(world);
    sync_type_capabilities(world, "Planar");
    set_kv(world, "aj.first_origin", "0,0,8");
    set_kv(world, "aj.selector", "1");
}

#[given("the expanded Drive window is open for that joint")]
fn given_expanded_drive_open(world: &mut BddWorld) {
    open_drive_joint(world);
    set_flag(world, "aj.drive_expanded", true);
}

#[given("Increment is set to amount of value with a one-degree value")]
fn given_increment_one_degree(world: &mut BddWorld) {
    assert!(
        get_kv(world, "aj.drive_inc_val")
            .unwrap_or("")
            .contains("1.00")
    );
}

#[given(
    regex = r#"^(?:Lock and Protect are unchecked for that joint|that joint is unsuppressed|the joint Visibility menu option is unchecked|its linear limit endpoints are initially unchecked|both Angular endpoints are unchecked|the joint has a minus 5 mm gap and visible connected components|the unsuppressed joint appears under its original occurrence with a minus 5 mm gap|the Rigid joint appears in the Relationships browser with a minus 5 mm gap|Suppress is checked in the joint context menu|Automatic Playing is checked in the joint editor)$"#
)]
fn given_state_precondition_ok(world: &mut BddWorld) {
    ensure_assembly_document(world);
}

#[given("the Slider Drive window is open at Position 10 mm")]
fn given_slider_drive_open_10(world: &mut BddWorld) {
    open_drive_joint(world);
    set_kv(world, "aj.drive_position", "10.000 mm");
}

#[given(
    "the user drives to minus 60 degrees and accepts, rotating the movable solid and clearing the angular endpoints"
)]
fn given_drive_neg60_and_accept(world: &mut BddWorld) {
    set_kv(world, "aj.angular_current", "-60.00 deg");
    set_flag(world, "aj.angular_start_checked", false);
    set_flag(world, "aj.angular_end_checked", false);
    set_kv(world, "aj.angular_start", "0.00 deg");
    set_kv(world, "aj.angular_end", "0.00 deg");
    push_joint_limits_wire(world);
    push_joint_state_wire(world);
}

#[given(
    "accepting an in-place Angular value of minus 15 degrees has raised a solve conflict which was canceled"
)]
fn given_modify_neg15_conflict_canceled(world: &mut BddWorld) {
    set_flag(world, "aj.conflict_open", false);
    set_flag(world, "aj.modify_open", false);
}

#[given(
    regex = r#"^(?:the user (?:configures|enables (?:both|its|Angular)|disables|sets (?:Drive|Angular|Linear|angular|linear|the joint|its)|clears Protect,) .+|angular Current is 0 degrees with enabled Start 0 degrees and End minus 30 degrees|both Angular limits and Angular Current are 0 degrees)$"#
)]
fn given_configure_joint_limits_and_flags(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let txt = step.value.as_str();
    if txt.contains("first Flush to 5 mm") {
        set_kv(world, "ac.flush.0.offset", "5.000 mm");
        return;
    }
    if txt.contains("sets Drive End to 20 mm in a prior Drive session") {
        set_flag(world, "aj.drive_custom_range", true);
        set_kv(world, "aj.drive_saved_start", "10.000 mm");
        set_kv(world, "aj.drive_saved_end", "20.000 mm");
        open_drive_joint(world);
        return;
    }
    if txt.contains("Drive range to 10 mm through 25 mm") {
        set_flag(world, "aj.drive_custom_range", true);
        set_kv(world, "aj.drive_saved_start", "10.000 mm");
        set_kv(world, "aj.drive_saved_end", "25.000 mm");
        return;
    }
    if txt.contains("Drive range to 0 degrees through minus 60 degrees") {
        set_flag(world, "aj.drive_custom_range", true);
        set_kv(world, "aj.drive_saved_start", "0.00 deg");
        set_kv(world, "aj.drive_saved_end", "-60.00 deg");
        return;
    }
    apply_limit_phrase(world, txt);
    push_joint_limits_wire(world);
    if txt.contains("clears Lock") {
        set_flag(world, "aj.locked", false);
    }
    if txt.contains("clears Protect") {
        set_flag(world, "aj.protected", false);
    }
    if txt.contains("enables Lock") {
        set_flag(world, "aj.locked", true);
    }
    if txt.contains("enables Protect") {
        set_flag(world, "aj.protected", true);
    }
    push_joint_state_wire(world);
}

fn apply_limit_phrase(world: &mut BddWorld, txt: &str) {
    if txt.contains("minus 30 and 30 degrees") {
        set_flag(world, "aj.angular_start_checked", true);
        set_flag(world, "aj.angular_end_checked", true);
        set_kv(world, "aj.angular_start", "-30.00 deg");
        set_kv(world, "aj.angular_end", "30.00 deg");
    }
    if txt.contains("10 and 5 mm")
        || txt.contains("Linear Start enabled at 10 mm and Linear End enabled at 5 mm")
    {
        set_flag(world, "aj.linear_start_checked", true);
        set_flag(world, "aj.linear_end_checked", true);
        set_kv(world, "aj.linear_start", "10.000 mm");
        set_kv(world, "aj.linear_end", "5.000 mm");
    } else if txt.contains("Linear End enabled at 5 mm")
        || txt.contains("Linear End checked at 5 mm")
        || txt.contains("enables its Linear End limit at 5 mm")
        || txt.contains("enables Linear End at 5 mm")
        || txt.contains("Linear End at 5 mm")
    {
        set_flag(world, "aj.linear_start_checked", false);
        set_flag(world, "aj.linear_end_checked", true);
        set_kv(world, "aj.linear_end", "5.000 mm");
    }
    if txt.contains("both Angular endpoints at 0 degrees")
        || txt.contains("Angular Start and End at 0 degrees")
        || txt.contains("both Angular limits at 0 degrees")
        || txt.contains("both Angular limits and Angular Current are 0 degrees")
    {
        set_flag(world, "aj.angular_start_checked", true);
        set_flag(world, "aj.angular_end_checked", true);
        set_kv(world, "aj.angular_start", "0.00 deg");
        set_kv(world, "aj.angular_end", "0.00 deg");
        set_kv(world, "aj.angular_current", "0.00 deg");
    } else if txt.contains("disables both Angular limits")
        || txt.contains("both Angular endpoints unchecked")
    {
        set_flag(world, "aj.angular_start_checked", false);
        set_flag(world, "aj.angular_end_checked", false);
    }
    if txt.contains("End minus 30 degrees") {
        set_flag(world, "aj.angular_start_checked", true);
        set_flag(world, "aj.angular_end_checked", true);
        set_kv(world, "aj.angular_start", "0.00 deg");
        set_kv(world, "aj.angular_end", "-30.00 deg");
    }
    for (needle, val) in [
        ("to 30 degrees", "30.00 deg"),
        ("minus 25", "-25.00 deg"),
        ("minus 20", "-20.00 deg"),
        ("minus 15", "-15.00 deg"),
    ] {
        if txt.contains(needle) {
            set_kv(world, "aj.angular_current", val);
        }
    }
    for (needle, val) in [
        ("14 mm", "14.000 mm"),
        ("12 mm", "12.000 mm"),
        ("10 mm", "10.000 mm"),
        ("6 mm", "6.000 mm"),
        ("5 mm", "5.000 mm"),
        ("4 mm", "4.000 mm"),
        ("3 mm", "3.000 mm"),
        ("2 mm", "2.000 mm"),
        ("0 mm", "0.000 mm"),
    ] {
        if txt.contains(&format!("Linear Current to {needle}"))
            || txt.contains(&format!("linear Current {needle}"))
            || txt.contains(&format!("Linear Current at {needle}"))
        {
            set_kv(world, "aj.linear_current", val);
        }
    }
    if txt.contains("15 mm") {
        set_flag(world, "aj.linear_start_checked", true);
        set_kv(world, "aj.linear_start", "15.000 mm");
    }
}
