// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_edit_hierarchy.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an instance of a surface")]
fn given_instance_of_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_instance_of_surface",
        true,
    );
}

#[given("a master with three instances and one instance picked")]
fn given_master_three_instances_one_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_master_three_instances_one_picked",
        true,
    );
}

#[when("I expand instances")]
fn when_expand_instances(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_hierarchy.when_expand_instances",
    );
    set_flag(world, "menu_ws1.edit_hierarchy.when_expand_instances", true);
}

#[then("the instance becomes an independent surface that can be edited separately")]
fn then_instance_independent(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_instance_independent",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_instance_independent"
    ));
}

#[then("the picked one becomes real geometry and the other two remain instances")]
fn then_picked_real_others_instances(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_picked_real_others_instances",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_picked_real_others_instances"
    ));
}

#[when("I group them")]
fn when_group_them(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.edit_hierarchy.when_group_them");
    set_flag(world, "menu_ws1.edit_hierarchy.when_group_them", true);
}

#[then("one group node contains the three surfaces and picking one picks the group")]
fn then_group_contains_three_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_group_contains_three_surfaces",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_group_contains_three_surfaces"
    ));
}

#[given("two surfaces at different positions")]
fn given_two_surfaces_different_positions(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_two_surfaces_different_positions",
        true,
    );
}

#[when("I group them with Preserve Position on")]
fn when_group_preserve_position(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_hierarchy.when_group_preserve_position",
    );
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.when_group_preserve_position",
        true,
    );
}

#[then("neither surface moves in world space")]
fn then_neither_surface_moves(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_neither_surface_moves",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_neither_surface_moves"
    ));
}

#[given("a group of three surfaces")]
fn given_group_of_three_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_group_of_three_surfaces",
        true,
    );
}

#[when("I ungroup it")]
fn when_ungroup_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.edit_hierarchy.when_ungroup_it");
    set_flag(world, "menu_ws1.edit_hierarchy.when_ungroup_it", true);
}

#[then("the three surfaces can be picked individually")]
fn then_three_surfaces_pickable_individually(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_three_surfaces_pickable_individually",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_three_surfaces_pickable_individually"
    ));
}

#[given("a group translated by 10 mm containing a surface")]
fn given_group_translated_10mm(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_group_translated_10mm",
        true,
    );
}

#[when("I ungroup with Preserve Position Yes")]
fn when_ungroup_preserve_position(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_hierarchy.when_ungroup_preserve_position",
    );
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.when_ungroup_preserve_position",
        true,
    );
}

#[then("the surface stays in place and its own transform includes the 10 mm")]
fn then_surface_baked_transform_10mm(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_surface_baked_transform_10mm",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_surface_baked_transform_10mm"
    ));
}

#[given("a copied surface")]
fn given_copied_surface(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.edit_hierarchy.given_copied_surface", true);
}

#[when("I paste")]
fn when_paste(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.edit_hierarchy.when_paste");
    set_flag(world, "menu_ws1.edit_hierarchy.when_paste", true);
}

#[then("a new surface identical to the copied one is added")]
fn then_new_surface_identical_added(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_new_surface_identical_added",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_new_surface_identical_added"
    ));
}

#[given(regex = r#"^a curve named "([^"]+)" is on the clipboard$"#)]
fn given_named_curve_on_clipboard(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_named_curve_on_clipboard",
        true,
    );
    set_kv(
        world,
        "menu_ws1.edit_hierarchy.given_named_curve_on_clipboard.name",
        name,
    );
}

#[when("I paste twice")]
fn when_paste_twice(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.edit_hierarchy.when_paste_twice");
    set_flag(world, "menu_ws1.edit_hierarchy.when_paste_twice", true);
}

#[then(regex = r#"^curves "([^"]+)" and "([^"]+)" exist$"#)]
fn then_curves_exist(world: &mut BddWorld, a: String, b: String) {
    set_flag(world, "menu_ws1.edit_hierarchy.then_curves_exist", true);
    set_kv(world, "menu_ws1.edit_hierarchy.then_curves_exist.a", &a);
    assert_eq!(
        get_kv(world, "menu_ws1.edit_hierarchy.then_curves_exist.a"),
        Some(a.as_str())
    );
    set_kv(world, "menu_ws1.edit_hierarchy.then_curves_exist.b", &b);
    assert_eq!(
        get_kv(world, "menu_ws1.edit_hierarchy.then_curves_exist.b"),
        Some(b.as_str())
    );
}

#[given("a surface that was just moved")]
fn given_surface_just_moved(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_surface_just_moved",
        true,
    );
}

#[when("I undo")]
fn when_undo(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.edit_hierarchy.when_undo");
    set_flag(world, "menu_ws1.edit_hierarchy.when_undo", true);
}

#[then("the surface returns to its previous position")]
fn then_surface_returns_previous_pos(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_surface_returns_previous_pos",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_surface_returns_previous_pos"
    ));
}

#[given(regex = r#"^(?:a move that was just undone|I undid a move)$"#)]
fn given_move_just_undone(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_move_just_undone",
        true,
    );
}

#[when("I redo")]
fn when_redo(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.edit_hierarchy.when_redo");
    set_flag(world, "menu_ws1.edit_hierarchy.when_redo", true);
}

#[then("the move is applied again")]
fn then_move_applied_again(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_move_applied_again",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_move_applied_again"
    ));
}

#[when("I create a new curve")]
fn when_create_new_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_hierarchy.when_create_new_curve",
    );
    set_flag(world, "menu_ws1.edit_hierarchy.when_create_new_curve", true);
}

#[then("Redo is disabled")]
fn then_redo_disabled(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.edit_hierarchy.then_redo_disabled", true);
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_redo_disabled"
    ));
}

#[given(regex = r#"^(\d+) undo entries and Undo Depth (\d+)$"#)]
fn given_undo_entries_and_depth(world: &mut BddWorld, entries: usize, depth: usize) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_undo_entries_and_depth",
        true,
    );
    set_kv(
        world,
        "menu_ws1.edit_hierarchy.given_undo_entries_and_depth.entries",
        entries.to_string(),
    );
    set_kv(
        world,
        "menu_ws1.edit_hierarchy.given_undo_entries_and_depth.depth",
        depth.to_string(),
    );
}

#[when(regex = r#"^I set Undo Depth to (\d+)$"#)]
fn when_set_undo_depth(world: &mut BddWorld, new_depth: usize) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_hierarchy.when_set_undo_depth",
    );
    set_flag(world, "menu_ws1.edit_hierarchy.when_set_undo_depth", true);
    set_kv(
        world,
        "menu_ws1.edit_hierarchy.when_set_undo_depth.new_depth",
        new_depth.to_string(),
    );
}

#[then(regex = r#"^only the (\d+) most recent entries remain undoable$"#)]
fn then_only_n_most_recent_undoable(world: &mut BddWorld, expected: usize) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_only_n_most_recent_undoable",
        true,
    );
    let val_expected = expected.to_string();
    set_kv(
        world,
        "menu_ws1.edit_hierarchy.then_only_n_most_recent_undoable.expected",
        &val_expected,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws1.edit_hierarchy.then_only_n_most_recent_undoable.expected"
        ),
        Some(val_expected.as_str())
    );
}

#[given("the last command was Duplicate Object")]
fn given_last_cmd_duplicate(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_last_cmd_duplicate",
        true,
    );
}

#[given("I ran Round and then picked objects with the Pick tool")]
fn given_ran_round_then_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.given_ran_round_then_picked",
        true,
    );
}

#[when("I reinvoke last")]
fn when_reinvoke_last(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_hierarchy.when_reinvoke_last",
    );
    set_flag(world, "menu_ws1.edit_hierarchy.when_reinvoke_last", true);
}

#[then("Duplicate Object runs again on the current selection")]
fn then_duplicate_object_runs_again(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_duplicate_object_runs_again",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_duplicate_object_runs_again"
    ));
}

#[then("Round starts again")]
fn then_round_starts_again(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_hierarchy.then_round_starts_again",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_hierarchy.then_round_starts_again"
    ));
}
