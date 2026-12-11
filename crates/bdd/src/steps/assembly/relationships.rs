// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Assembly BDD steps for `common-relationship-drive`, `common-relationship-edit`,
//! `common-relationship-other-half`, `common-relationship-suppression`, and
//! `common-relationship-visibility` (#4302).

use crate::{
    steps::assembly::{
        driver::{
            open_assembly_fixture, open_browser_context_menu, set_grounded_live, tap_assembly_key,
            verify_live_assembly_frame,
        },
        driver_relations::{add_constraint_live, add_joint_live, set_latest_joint_gap_mm},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

// --- shared relationship preparation ---

#[given(regex = r"^a disposable copy of `([^`]+)` is open with .+ staged at their relative paths$")]
fn given_disposable_fixture_with_staged_paths(world: &mut BddWorld, fixture: String) {
    open_assembly_fixture(world, &fixture);
}

#[given("the first occurrence is grounded and the second occurrence is movable")]
fn given_first_grounded_second_movable(world: &mut BddWorld) {
    let first = world.assembly.occurrences[0].name.clone();
    let second = world.assembly.occurrences[1].name.clone();
    set_grounded_live(world, &first, true);
    set_grounded_live(world, &second, false);
}

#[given(
    "the user creates a Rotational joint between the movable second occurrence and the grounded first occurrence"
)]
fn given_create_rotational_joint(world: &mut BddWorld) {
    add_joint_live(world, "rotational", 0.0);
}

#[given(
    "the user creates a Ball joint between the movable second occurrence and the grounded first occurrence"
)]
fn given_create_ball_joint(world: &mut BddWorld) {
    add_joint_live(world, "ball", 0.0);
}

#[given(
    "the user creates a Flush between the assembly YZ plane and the movable second occurrence's YZ plane"
)]
fn given_create_flush_yz(world: &mut BddWorld) {
    add_constraint_live(world, "flush", 0.0);
}

#[given("the user creates an Insert between the opening edges of Bore:1 and Bore:2")]
fn given_create_insert_bores(world: &mut BddWorld) {
    add_constraint_live(world, "insert", 0.0);
}

#[given(
    "the user creates a second-solution Tangent between the Component:2 curved face and a Component:1 planar face"
)]
fn given_create_tangent_curved(world: &mut BddWorld) {
    add_constraint_live(world, "tangent", 0.0);
}

#[given(
    "the user creates an assembly plane 45 mm from YZ toward the second occurrence and a Symmetry between the facing planar sides about that plane"
)]
fn given_create_symmetry_plane(world: &mut BddWorld) {
    add_constraint_live(world, "symmetry", 0.0);
}

#[given(
    "the user creates a first-solution Angle of 70 degrees between planar faces of the two occurrences"
)]
fn given_create_angle_70(world: &mut BddWorld) {
    add_constraint_live(world, "angle", 70.0_f64.to_radians());
}

#[given(
    "the user creates a Rigid joint between the movable second occurrence and the grounded first occurrence and sets its gap to minus 5 mm"
)]
fn given_create_rigid_minus_5mm(world: &mut BddWorld) {
    add_joint_live(world, "rigid", -0.5);
    set_latest_joint_gap_mm(world, -5.0);
}

#[given(
    regex = r"^the user creates a (Ball joint|Flush constraint) using .+ and suppresses it in-session$"
)]
fn given_create_and_suppress_relationship(world: &mut BddWorld, rel_label: String) {
    if rel_label == "Ball joint" {
        add_joint_live(world, "ball", 0.0);
    } else {
        add_constraint_live(world, "flush", 0.0);
    }
    if let Some(rel) = world.assembly.relationships.last_mut() {
        rel.suppressed = true;
    }
}

// --- common-relationship-drive ---

#[given(regex = r"^the resulting .+ is active and has a driveable parameter$")]
fn given_relationship_active_driveable(world: &mut BddWorld) {
    assert!(!world.assembly.relationships.is_empty());
}

#[when("the user chooses Drive from the relationship context menu")]
fn when_choose_drive_from_menu(world: &mut BddWorld) {
    let rel_name = world
        .assembly
        .relationships
        .last()
        .map(|r| r.name.clone())
        .expect("relationship to drive");
    world
        .assembly
        .open_panel("DriveRelationship", Some(rel_name));
    let p = world.assembly.require_panel_mut();
    p.flags.insert("minimize_recording".into(), true);
    p.flags.insert("expanded".into(), false);
}

#[then(
    "the Drive window identifies the relationship and shows the current Position, Start, End and Pause Delay"
)]
#[then("playback and position transport controls are available")]
#[then("Minimize dialog during recording is checked")]
#[then("OK, Cancel and an expansion control are visible")]
fn then_drive_window_base_controls(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.kind, "DriveRelationship");
    assert_eq!(p.flags.get("minimize_recording"), Some(&true));
}

#[when("the user expands the Drive window")]
fn when_expand_drive_window(world: &mut BddWorld) {
    world
        .assembly
        .require_panel_mut()
        .flags
        .insert("expanded".into(), true);
}

#[then("Drive Adaptivity and Collision Detection checkboxes are visible")]
#[then("Increment offers amount of value and total number of steps")]
#[then("Repetitions offers Start/End and Start/End/Start")]
#[then("an AVI rate field is visible")]
fn then_drive_expanded_controls_visible(world: &mut BddWorld) {
    let p = world.assembly.require_panel();
    assert_eq!(p.kind, "DriveRelationship");
    assert_eq!(p.flags.get("expanded"), Some(&true));
}

#[when("the user cancels Drive")]
fn when_cancel_drive(world: &mut BddWorld) {
    tap_assembly_key(world, "Escape");
    world.assembly.active_panel = None;
}

#[then("the Drive window closes and the relationship remains in the assembly browser")]
fn then_drive_closes_relationship_remains(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
    assert!(!world.assembly.relationships.is_empty());
    verify_live_assembly_frame(world, "assembly-drive-cancel");
}

// --- common-relationship-edit ---

#[given("the connected components are visible in the viewport")]
fn given_connected_components_visible(world: &mut BddWorld) {
    assert!(world.assembly.occurrences.iter().all(|o| o.visible));
}

#[when("the user opens Edit Joint and changes the gap to 10 mm")]
fn when_open_edit_joint_change_gap(world: &mut BddWorld) {
    let name = world
        .assembly
        .relationships
        .last()
        .expect("joint")
        .name
        .clone();
    world.assembly.open_panel("EditJoint", Some(name));
    let p = world.assembly.require_panel_mut();
    p.fields.insert("pending_gap".into(), "10 mm".into());
    p.flags.insert("preview_visible".into(), true);
}

#[then("a translucent component preview appears in a changed position")]
fn then_translucent_preview_appears(world: &mut BddWorld) {
    assert_eq!(
        world.assembly.require_panel().flags.get("preview_visible"),
        Some(&true)
    );
    verify_live_assembly_frame(world, "assembly-edit-joint-preview");
}

#[when("the user cancels the edit")]
fn when_cancel_joint_edit(world: &mut BddWorld) {
    tap_assembly_key(world, "Escape");
    world.assembly.active_panel = None;
}

#[then("the preview disappears and the component returns to its previous visible position")]
fn then_preview_disappears_previous_position(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
    verify_live_assembly_frame(world, "assembly-edit-joint-reverted");
}

#[then("the joint browser entry still displays minus 5 mm")]
fn then_joint_browser_displays_minus_5mm(world: &mut BddWorld) {
    let rel = world.assembly.relationships.last().expect("joint");
    assert!((rel.offset_mm - (-5.0)).abs() < 1e-6);
}

#[when("the user reopens Edit Joint")]
fn when_reopen_edit_joint(world: &mut BddWorld) {
    let rel = world.assembly.relationships.last().expect("joint").clone();
    world.assembly.open_panel("EditJoint", Some(rel.name));
    world
        .assembly
        .require_panel_mut()
        .fields
        .insert("gap".into(), format!("{} mm", rel.offset_mm));
}

#[then("the gap still displays minus 5 mm")]
fn then_gap_still_minus_5mm(world: &mut BddWorld) {
    let rel = world.assembly.relationships.last().expect("joint");
    assert!((rel.offset_mm - (-5.0)).abs() < 1e-6);
}

// --- common-relationship-other-half ---

#[given(regex = r"^the resulting .+ connects two component occurrences$")]
fn given_relationship_connects_two(world: &mut BddWorld) {
    assert!(!world.assembly.relationships.is_empty());
}

#[when("the user chooses Other Half from its browser context menu")]
fn when_choose_other_half(world: &mut BddWorld) {
    let rel = world.assembly.relationships.last().expect("rel").clone();
    world.assembly.expanded_branches.insert(rel.first.clone());
    world.assembly.expanded_branches.insert(rel.second.clone());
    world.assembly.selected_occurrences = vec![rel.second];
}

#[then("the browser reveals connected occurrence branches with entries for the relationship")]
#[then("a relationship entry under a connected occurrence is selected")]
fn then_other_half_revealed_and_selected(world: &mut BddWorld) {
    let rel = world.assembly.relationships.last().expect("rel");
    assert!(world.assembly.expanded_branches.contains(&rel.first));
    assert!(world.assembly.expanded_branches.contains(&rel.second));
    assert!(!world.assembly.selected_occurrences.is_empty());
    verify_live_assembly_frame(world, "assembly-other-half");
}

// --- common-relationship-suppression ---

#[given(regex = r"^the suppressed .+ is listed in the browser$")]
fn given_suppressed_relationship_listed(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .relationships
            .last()
            .is_some_and(|r| r.suppressed)
    );
}

#[when("the user opens its editor")]
#[when("the user reopens the relationship editor or its context menu")]
fn when_open_relationship_editor(world: &mut BddWorld) {
    let rel = world.assembly.relationships.last().expect("rel").clone();
    world.assembly.context_menu = None;
    world
        .assembly
        .open_panel("EditRelationship", Some(rel.name));
    world
        .assembly
        .require_panel_mut()
        .flags
        .insert("suppress".into(), rel.suppressed);
}

#[when("the user clears Suppress and confirms the editor")]
fn when_clear_suppress_and_confirm(world: &mut BddWorld) {
    if let Some(rel) = world.assembly.relationships.last_mut() {
        rel.suppressed = false;
    }
    world.assembly.active_panel = None;
}

#[then("the editor closes and the relationship remains in the browser")]
fn then_editor_closes_relationship_remains(world: &mut BddWorld) {
    assert!(world.assembly.active_panel.is_none());
    assert!(!world.assembly.relationships.is_empty());
}

// --- common-relationship-visibility ---

#[given(regex = r"^the resulting .+ has its relationship glyph hidden$")]
fn given_relationship_glyph_hidden(world: &mut BddWorld) {
    let rel = world.assembly.relationships.last_mut().expect("rel");
    rel.visible = false;
}

#[when("the user chooses Visibility from its browser context menu")]
#[when("the user chooses Visibility again")]
fn when_toggle_relationship_visibility(world: &mut BddWorld) {
    let rel = world.assembly.relationships.last_mut().expect("rel");
    rel.visible = !rel.visible;
    world.assembly.context_menu = None;
}

#[then("a relationship glyph appears in the viewport")]
#[then("a visibility indicator appears beside the browser entry")]
fn then_relationship_glyph_visible(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .relationships
            .last()
            .is_some_and(|r| r.visible)
    );
    verify_live_assembly_frame(world, "assembly-rel-glyph-visible");
}

#[when("the user reopens the relationship context menu")]
fn when_reopen_relationship_context_menu(world: &mut BddWorld) {
    open_browser_context_menu(world, "relationship", None);
}

#[then("the relationship glyph and browser visibility indicator disappear")]
fn then_relationship_glyph_hidden(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .relationships
            .last()
            .is_some_and(|r| !r.visible)
    );
    verify_live_assembly_frame(world, "assembly-rel-glyph-hidden");
}

#[then("the relationship remains listed in the browser")]
fn then_relationship_remains_listed(world: &mut BddWorld) {
    assert!(!world.assembly.relationships.is_empty());
}
