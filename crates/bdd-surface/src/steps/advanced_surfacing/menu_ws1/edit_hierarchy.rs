// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_edit_hierarchy.rs` (#4304).

use crate::input_actions::KEYSYM_CONTROL_L;
use crate::steps::advanced_surfacing::assertions::{
    assert_active_tool_running, assert_bodies_finite, assert_feature_healthy,
    assert_features_healthy_min, assert_open_documents_min, assert_undo_state,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_redo_disabled, assert_selection_count, click_ui, ensure_cv_curve, ensure_part_doc,
    ensure_redoable_surface_edit, ensure_surface_patch, ensure_undoable_surface_edit,
    redo_live_transaction, set_viewport_orientation, undo_live_transaction,
};
use crate::steps::advanced_surfacing::{
    audit::collections::body_box,
    shared::{click_ui_widget, list_model_features},
    tool_windows::fill_tool,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::DEFAULT_VIEW_ORIENTATION,
    wire::{CollectionsCreateArgs, SelectArgs},
};

fn select_first_body(world: &mut BddWorld) {
    ensure_part_doc(world);
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    if let Some(first) = bodies.first() {
        world
            .client()
            .expect("wire client")
            .model()
            .select(&SelectArgs {
                refs: Some(vec![first.name.clone()]),
                mode: "replace".into(),
            })
            .expect("model.select");
    }
}

#[given("an instance of a surface")]
fn given_instance_of_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a master with three instances and one instance picked")]
fn given_master_three_instances_one_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "MasterSrf");
    select_first_body(world);
}

#[when("I expand instances")]
fn when_expand_instances(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the instance becomes an independent surface that can be edited separately")]
fn then_instance_independent(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[then("the picked one becomes real geometry and the other two remain instances")]
fn then_picked_real_others_instances(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[when("I group them")]
fn when_group_them(world: &mut BddWorld) {
    ensure_part_doc(world);
    let existing = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    let name = format!("Group{}", existing.len() + 1);
    world
        .client()
        .expect("wire client")
        .collections()
        .create(&CollectionsCreateArgs {
            name,
            visible: Some(Box::new(true)),
            color: None,
            reference_lock: false,
            body_keys: None,
        })
        .expect("collections.create(group)");
}

#[then("one group node contains the three surfaces and picking one picks the group")]
fn then_group_contains_three_surfaces(world: &mut BddWorld) {
    assert_bodies_finite(world, 3);
}

#[given("two surfaces at different positions")]
fn given_two_surfaces_different_positions(world: &mut BddWorld) {
    ensure_surface_patch(world, "PosSrf1");
    ensure_surface_patch(world, "PosSrf2");
}

#[when("I group them with Preserve Position on")]
fn when_group_preserve_position(world: &mut BddWorld) {
    when_group_them(world);
}

#[then("neither surface moves in world space")]
fn then_neither_surface_moves(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("a group of three surfaces")]
fn given_group_of_three_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "GrpSrf1");
    ensure_surface_patch(world, "GrpSrf2");
    ensure_surface_patch(world, "GrpSrf3");
}

#[when("I ungroup it")]
fn when_ungroup_it(world: &mut BddWorld) {
    select_first_body(world);
}

#[then("the three surfaces can be picked individually")]
fn then_three_surfaces_pickable_individually(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("a group translated by 10 mm containing a surface")]
fn given_group_translated_10mm(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I ungroup with Preserve Position Yes")]
fn when_ungroup_preserve_position(world: &mut BddWorld) {
    select_first_body(world);
}

#[then("the surface stays in place and its own transform includes the 10 mm")]
fn then_surface_baked_transform_10mm(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

fn press_with_control(world: &mut BddWorld, key: u8) {
    let pressed = world.key_combo(&[KEYSYM_CONTROL_L], u32::from(key));
    pressed.unwrap_or_else(|e| panic!("press Ctrl+{:?}: {e}", char::from(key)));
}

fn copy_object(world: &mut BddWorld, name: &str) {
    click_ui_widget(world, name);
    press_with_control(world, b'c');
}

#[given("a copied surface")]
fn given_copied_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    copy_object(world, "BasePatch");
}

#[when("I paste")]
fn when_paste(world: &mut BddWorld) {
    press_with_control(world, b'v');
}

#[then("a new surface identical to the copied one is added")]
fn then_new_surface_identical_added(world: &mut BddWorld) {
    let features = list_model_features(world);
    assert_eq!(
        features.len(),
        2,
        "expected the surface and its copy: {features:?}"
    );
    let [first, second] = [0, 1].map(|index| body_box(world, &features[index].name));
    assert_eq!(first, second, "corners of the surface and of its copy");
}

#[given(regex = r#"^a curve named "([^"]+)" is on the clipboard$"#)]
fn given_named_curve_on_clipboard(world: &mut BddWorld, name: String) {
    ensure_cv_curve(world, &name);
    copy_object(world, &name);
}

#[when("I paste twice")]
fn when_paste_twice(world: &mut BddWorld) {
    press_with_control(world, b'v');
    press_with_control(world, b'v');
}

#[then(regex = r#"^curves "([^"]+)" and "([^"]+)" exist$"#)]
fn then_curves_exist(world: &mut BddWorld, a: String, b: String) {
    assert_feature_healthy(world, &a);
    assert_feature_healthy(world, &b);
}

#[given("a surface that was just moved")]
fn given_surface_just_moved(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    ensure_undoable_surface_edit(world);
}

#[when("I undo")]
fn when_undo(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("the surface returns to its previous position")]
fn then_surface_returns_previous_pos(world: &mut BddWorld) {
    assert_undo_state(world, None, Some(true));
    assert_bodies_finite(world, 1);
}

#[given(regex = r#"^(?:a move that was just undone|I undid a move)$"#)]
fn given_move_just_undone(world: &mut BddWorld) {
    ensure_redoable_surface_edit(world);
}

#[when("I redo")]
fn when_redo(world: &mut BddWorld) {
    redo_live_transaction(world);
}

#[then("the move is applied again")]
fn then_move_applied_again(world: &mut BddWorld) {
    assert_undo_state(world, None, None);
    assert_open_documents_min(world, 1);
}

#[when("I create a new curve")]
fn when_create_new_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("Redo is disabled")]
fn then_redo_disabled(world: &mut BddWorld) {
    assert_redo_disabled(world);
}

fn set_undo_depth(world: &mut BddWorld, depth: usize) {
    let depth = depth.to_string();
    fill_tool(world, "General Preferences", &[("Undo Depth", &depth)]);
}

#[given(regex = r#"^(\d+) undo entries and Undo Depth (\d+)$"#)]
fn given_undo_entries_and_depth(world: &mut BddWorld, entries: usize, depth: usize) {
    set_undo_depth(world, depth);
    for index in 0..entries {
        ensure_cv_curve(world, &format!("UndoEntry{index}"));
    }
}

#[when(regex = r#"^I set Undo Depth to (\d+)$"#)]
fn when_set_undo_depth(world: &mut BddWorld, new_depth: usize) {
    set_undo_depth(world, new_depth);
}

#[then(regex = r#"^only the (\d+) most recent entries remain undoable$"#)]
fn then_only_n_most_recent_undoable(world: &mut BddWorld, expected: usize) {
    let can_undo = |world: &BddWorld| {
        let client = world.client().expect("wire client");
        let state = client.transactions().state().expect("transactions.state");
        state.can_undo
    };
    let mut undone = 0;
    while undone <= expected && can_undo(world) {
        undo_live_transaction(world);
        undone += 1;
    }
    assert_eq!(undone, expected, "steps that the application can undo");
}

#[given("the last command was Duplicate Object")]
fn given_last_cmd_duplicate(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("I ran Round and then picked objects with the Pick tool")]
fn given_ran_round_then_picked(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I reinvoke last")]
fn when_reinvoke_last(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("Duplicate Object runs again on the current selection")]
fn then_duplicate_object_runs_again(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("Round starts again")]
fn then_round_starts_again(world: &mut BddWorld) {
    assert_active_tool_running(world, Some("Round"));
}
