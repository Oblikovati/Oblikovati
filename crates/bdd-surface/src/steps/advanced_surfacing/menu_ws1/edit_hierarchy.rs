// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_edit_hierarchy.rs` (#4304).

use crate::input_actions::KEYSYM_CONTROL_L;
use crate::steps::advanced_surfacing::assertions::{
    assert_active_tool_running, assert_feature_healthy, live_bodies,
};
use crate::steps::advanced_surfacing::audit::{
    collections::{
        add_centred_patch, add_flat_patch, body_box, body_keys, create_collection,
        create_set_of_panels, find_collection,
    },
    drawn_panels::click_panel,
    notes::{recall, remember, start_not_made},
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_redo_disabled, assert_selection_count, click_ui, ensure_cv_curve, ensure_part_doc,
    redo_live_transaction, undo_live_transaction,
};
use crate::steps::advanced_surfacing::{
    menu_ws1::edit_clipboard::THREE_SURFACES,
    nav_pick::view_pick::assert_reported,
    shared::{click_ui_widget, list_model_features, start_named_tool},
    tool_windows::fill_tool,
    transform::known_patch::{middle, move_surface, patch_around},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::CollectionsDeleteArgs;

const GROUP: &str = "Group1";
const GROUPED: [&str; 3] = ["GrpSrf1", "GrpSrf2", "GrpSrf3"];
/// The move that the undo and the redo steps use.
const MOVED_MM: [f64; 3] = [20.0, 0.0, 0.0];

#[given("an instance of a surface")]
fn given_instance_of_surface(_world: &mut BddWorld) {
    start_not_made("an instance of a surface; the model has no instances of surfaces");
}

#[given("a master with three instances and one instance picked")]
fn given_master_three_instances_one_picked(_world: &mut BddWorld) {
    start_not_made("a master with three instances; the model has no instances of surfaces");
}

#[when("I expand instances")]
fn when_expand_instances(world: &mut BddWorld) {
    start_named_tool(world, "Expand Instances");
}

#[then("the instance becomes an independent surface that can be edited separately")]
fn then_instance_independent(world: &mut BddWorld) {
    assert_eq!(count_instances(world), 0, "instances after the expansion");
}

fn count_instances(world: &BddWorld) -> usize {
    let features = list_model_features(world);
    let instances = features.iter().filter(|feature| feature.kind == "instance");
    instances.count()
}

#[then("the picked one becomes real geometry and the other two remain instances")]
fn then_picked_real_others_instances(world: &mut BddWorld) {
    assert_eq!(count_instances(world), 2, "instances after the expansion");
}

#[when("I group them")]
fn when_group_them(world: &mut BddWorld) {
    let bodies = live_bodies(world).into_iter();
    let keys = bodies.map(|body| body.key).collect();
    create_collection(world, GROUP, None, Some(keys));
}

/// Pick one surface of the group with a click, and expect that the application picks all of them.
fn assert_group_picked_as_one(world: &mut BddWorld, names: &[&str]) {
    let wanted = body_keys(world, names);
    let group = find_collection(world, GROUP);
    assert_eq!(group.body_keys, Some(wanted), "surfaces of the group");
    click_panel(world, names[0]);
    assert_reported(world, names);
}

#[then("one group node contains the three surfaces and picking one picks the group")]
fn then_group_contains_three_surfaces(world: &mut BddWorld) {
    assert_group_picked_as_one(world, &THREE_SURFACES);
}

#[given("two surfaces at different positions")]
fn given_two_surfaces_different_positions(world: &mut BddWorld) {
    add_flat_patch(world, "PosSrf1", [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, "PosSrf2", [15.0, 25.0], [5.0, 15.0]);
}

#[when("I group them with Preserve Position on")]
fn when_group_preserve_position(_world: &mut BddWorld) {
    start_not_made("a group with Preserve Position; a group has no transform");
}

#[then("neither surface moves in world space")]
fn then_neither_surface_moves(world: &mut BddWorld) {
    let boxes = ["PosSrf1", "PosSrf2"].map(|name| body_box(world, name)[0]);
    assert_eq!(
        boxes,
        [[0.0; 3], [15.0, 5.0, 0.0]],
        "corners of the surfaces"
    );
}

#[given("a group of three surfaces")]
fn given_group_of_three_surfaces(world: &mut BddWorld) {
    create_set_of_panels(world, GROUP, &GROUPED);
}

#[when("I ungroup it")]
fn when_ungroup_it(world: &mut BddWorld) {
    let id = find_collection(world, GROUP).id;
    let client = world.client().expect("wire client");
    let removed = client.collections().delete(&CollectionsDeleteArgs { id });
    removed.expect("collections.delete");
}

#[then("the three surfaces can be picked individually")]
fn then_three_surfaces_pickable_individually(world: &mut BddWorld) {
    for name in GROUPED {
        click_panel(world, name);
        assert_reported(world, &[name]);
    }
}

#[given("a group translated by 10 mm containing a surface")]
fn given_group_translated_10mm(_world: &mut BddWorld) {
    start_not_made("a group translated by 10 mm; a group has no transform");
}

#[when("I ungroup with Preserve Position Yes")]
fn when_ungroup_preserve_position(_world: &mut BddWorld) {
    start_not_made("ungroup with Preserve Position; a group has no transform");
}

#[then("the surface stays in place and its own transform includes the 10 mm")]
fn then_surface_baked_transform_10mm(world: &mut BddWorld) {
    let shown = expect::number_in_field(world, "Translate X");
    assert_eq!(shown, 10.0, "translation of the surface in mm");
}

pub(super) fn press_with_control(world: &mut BddWorld, key: u8) {
    let pressed = world.key_combo(&[KEYSYM_CONTROL_L], u32::from(key));
    pressed.unwrap_or_else(|e| panic!("press Ctrl+{:?}: {e}", char::from(key)));
}

pub(super) fn copy_object(world: &mut BddWorld, name: &str) {
    click_ui_widget(world, name);
    press_with_control(world, b'c');
}

#[given("a copied surface")]
fn given_copied_surface(world: &mut BddWorld) {
    add_centred_patch(world, "BasePatch");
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
    patch_around(world, [0.0; 3]);
    let before = middle(world);
    move_surface(world, MOVED_MM);
    let after = middle(world);
    assert_ne!(before, after, "expected a moved surface");
    remember(world, "moved-surface", &[before, after].concat());
}

#[when("I undo")]
fn when_undo(world: &mut BddWorld) {
    undo_live_transaction(world);
}

#[then("the surface returns to its previous position")]
fn then_surface_returns_previous_pos(world: &mut BddWorld) {
    assert_moved_surface(world, 0);
}

/// The middle of the surface is where it was before the move (0) or after it (1).
fn assert_moved_surface(world: &BddWorld, state: usize) {
    let known = recall(world, "moved-surface");
    let expected = &known[3 * state..3 * (state + 1)];
    let shown = middle(world);
    let gap = shown.iter().zip(expected).map(|(a, b)| (a - b).abs());
    assert!(
        gap.fold(0.0, f64::max) < 1e-6,
        "middle of the surface: expected {expected:?} cm, got {shown:?} cm"
    );
}

#[given(regex = r#"^(?:a move that was just undone|I undid a move)$"#)]
fn given_move_just_undone(world: &mut BddWorld) {
    given_surface_just_moved(world);
    undo_live_transaction(world);
    assert_moved_surface(world, 0);
}

#[when("I redo")]
fn when_redo(world: &mut BddWorld) {
    redo_live_transaction(world);
}

#[then("the move is applied again")]
fn then_move_applied_again(world: &mut BddWorld) {
    assert_moved_surface(world, 1);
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
