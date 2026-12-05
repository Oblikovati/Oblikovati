// SPDX-License-Identifier: GPL-2.0-only
//! Edit Menu BDD steps (part 2: expand instances, group, ungroup, paste, undo, redo, reinvoke).

use super::harness::{make_curve_at, make_patch_at};
use super::steps_edit_clipboard::{
    given_picked_surface, given_three_picked_surfaces, when_copy_it,
};
use super::world::MenuWs1World;
use cucumber::{given, then, when};
use oblikovati_head::HeadWork;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportKey};
use oblikovati_model::surfacing::studio::{
    StudioClipboardItem, StudioCurveRecord, StudioGroupNode, StudioSurfaceRecord, translate_patch,
};

// --- 19: Expand Instances ---

#[given("an instance of a surface")]
fn given_instance_of_surface(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene
        .surfaces
        .insert("master".into(), StudioSurfaceRecord::new(make_patch_at([0.0; 3])));
    let mut inst = StudioSurfaceRecord::new(make_patch_at([2.0, 0.0, 0.0]));
    inst.is_instance = true;
    inst.master_id = Some("master".into());
    scene.surfaces.insert("inst_1".into(), inst);
    scene.selection = vec!["inst_1".into()];
}

#[given("a master with three instances and one instance picked")]
fn given_master_three_instances_one_picked(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene
        .surfaces
        .insert("master".into(), StudioSurfaceRecord::new(make_patch_at([0.0; 3])));
    for i in 1..=3 {
        let mut inst = StudioSurfaceRecord::new(make_patch_at([i as f64 * 2.0, 0.0, 0.0]));
        inst.is_instance = true;
        inst.master_id = Some("master".into());
        scene.surfaces.insert(format!("inst_{i}"), inst);
    }
    scene.selection = vec!["inst_1".into()];
}

#[when("I expand instances")]
fn when_expand_instances(world: &mut MenuWs1World) {
    let expanded = world.owner.surfacing_scene_mut().expand_selected_instances();
    assert!(expanded > 0, "expected at least one expanded instance");
}

#[then("the instance becomes an independent surface that can be edited separately")]
fn then_instance_independent(world: &mut MenuWs1World) {
    let s = &world.owner.surfacing_scene().surfaces["inst_1"];
    assert!(!s.is_instance && s.master_id.is_none());
}

#[then("the picked one becomes real geometry and the other two remain instances")]
fn then_picked_real_others_instances(world: &mut MenuWs1World) {
    let surfaces = &world.owner.surfacing_scene().surfaces;
    assert!(!surfaces["inst_1"].is_instance);
    assert!(surfaces["inst_2"].is_instance);
    assert!(surfaces["inst_3"].is_instance);
}

// --- 20: Group & 25: Ungroup ---

#[when("I group them")]
fn when_group_them(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().group_selection("grp_1");
}

#[then("one group node contains the three surfaces and picking one picks the group")]
fn then_group_contains_three_surfaces(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    let grp = scene.groups.get("grp_1").expect("group grp_1");
    assert_eq!(grp.children.len(), 3);
    assert_eq!(scene.surfaces["srf_0"].group_id.as_deref(), Some("grp_1"));
}

#[given("two surfaces at different positions")]
fn given_two_surfaces_different_positions(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "sa".into(),
        StudioSurfaceRecord::new(make_patch_at([1.0, 2.0, 0.0])),
    );
    scene.surfaces.insert(
        "sb".into(),
        StudioSurfaceRecord::new(make_patch_at([5.0, -1.0, 3.0])),
    );
    scene.selection = vec!["sa".into(), "sb".into()];
}

#[when("I group them with Preserve Position on")]
fn when_group_preserve_position(world: &mut MenuWs1World) {
    when_group_them(world);
}

#[then("neither surface moves in world space")]
fn then_neither_surface_moves(world: &mut MenuWs1World) {
    let surfaces = &world.owner.surfacing_scene().surfaces;
    let pa = surfaces["sa"].patch.eval(0.0, 0.0);
    let pb = surfaces["sb"].patch.eval(0.0, 0.0);
    assert!((pa[0] - 1.0).abs() < 1e-6 && (pa[1] - 2.0).abs() < 1e-6);
    assert!((pb[0] - 5.0).abs() < 1e-6 && (pb[1] + 1.0).abs() < 1e-6);
}

#[given("a group of three surfaces")]
fn given_group_of_three_surfaces(world: &mut MenuWs1World) {
    given_three_picked_surfaces(world);
    when_group_them(world);
}

#[when("I ungroup it")]
fn when_ungroup_it(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_scene_mut().ungroup("grp_1", false));
}

#[then("the three surfaces can be picked individually")]
fn then_three_surfaces_pickable_individually(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.groups.is_empty());
    for i in 0..3 {
        assert!(scene.surfaces[&format!("srf_{i}")].group_id.is_none());
    }
}

#[given("a group translated by 10 mm containing a surface")]
fn given_group_translated_10mm(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let mut s = StudioSurfaceRecord::new(make_patch_at([0.0; 3]));
    s.group_id = Some("grp_1".into());
    scene.surfaces.insert("child_srf".into(), s);
    scene.groups.insert(
        "grp_1".into(),
        StudioGroupNode {
            children: vec!["child_srf".into()],
            child_groups: Vec::new(),
            transform_mm: [10.0, 0.0, 0.0],
        },
    );
}

#[when("I ungroup with Preserve Position Yes")]
fn when_ungroup_preserve_position(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_scene_mut().ungroup("grp_1", true));
}

#[then("the surface stays in place and its own transform includes the 10 mm")]
fn then_surface_baked_transform_10mm(world: &mut MenuWs1World) {
    let s = &world.owner.surfacing_scene().surfaces["child_srf"];
    assert!(s.group_id.is_none());
    assert!((s.transform_mm[0] - 10.0).abs() < 1e-6);
    assert!((s.patch.eval(0.0, 0.0)[0] - 1.0).abs() < 1e-6);
}

// --- 21: Paste ---

#[given("a copied surface")]
fn given_copied_surface(world: &mut MenuWs1World) {
    given_picked_surface(world);
    when_copy_it(world);
}

#[when("I paste")]
fn when_paste(world: &mut MenuWs1World) {
    let pasted = world.owner.surfacing_scene_mut().paste_clipboard();
    assert!(!pasted.is_empty());
}

#[then("a new surface identical to the copied one is added")]
fn then_new_surface_identical_added(world: &mut MenuWs1World) {
    let surfaces = &world.owner.surfacing_scene().surfaces;
    assert_eq!(surfaces.len(), 2);
    let p0 = surfaces["srf_1"].patch.eval(0.5, 0.5);
    let p1 = surfaces["srf_1#2"].patch.eval(0.5, 0.5);
    assert_eq!(p0, p1);
}

#[given(regex = r#"^a curve named "([^"]+)" is on the clipboard$"#)]
fn given_named_curve_on_clipboard(world: &mut MenuWs1World, name: String) {
    world.owner.surfacing_scene_mut().clipboard = vec![StudioClipboardItem::Curve {
        name,
        curve: StudioCurveRecord {
            curve: make_curve_at([0.0; 3], 3),
            is_cos: false,
            unused: false,
        },
    }];
}

#[when("I paste twice")]
fn when_paste_twice(world: &mut MenuWs1World) {
    when_paste(world);
    when_paste(world);
}

#[then(regex = r#"^curves "([^"]+)" and "([^"]+)" exist$"#)]
fn then_curves_exist(world: &mut MenuWs1World, a: String, b: String) {
    let curves = &world.owner.surfacing_scene().curves;
    assert!(curves.contains_key(&a), "missing {a}");
    assert!(curves.contains_key(&b), "missing {b}");
}

// --- 22: Redo & 24: Undo (driven through REAL DesktopOwner PartDocument transaction history) ---

#[given("a surface that was just moved")]
fn given_surface_just_moved(world: &mut MenuWs1World) {
    let before = make_patch_at([0.0; 3]);
    let after = translate_patch(&before, [2.0, 0.0, 0.0]);
    let id = world
        .owner
        .commit_surfacing_patch("Create Surface", "moved_srf", before)
        .expect("commit moved_srf");
    world
        .owner
        .replace_surfacing_patch("Move Surface", id, after)
        .expect("move moved_srf");
}

#[when("I undo")]
fn when_undo(world: &mut MenuWs1World) {
    assert!(
        world
            .owner
            .process_inputs(&[ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Undo,
                pressed: true,
            })])
            .expect("real DesktopOwner Undo")
    );
}

#[then("the surface returns to its previous position")]
fn then_surface_returns_previous_pos(world: &mut MenuWs1World) {
    let (_, patch) = world
        .owner
        .surfacing_patch_by_name("moved_srf")
        .expect("moved_srf must exist in PartDocument");
    let p = patch.eval(0.0, 0.0);
    assert!(p[0].abs() < 1e-6, "expected X=0 after undo, got {}", p[0]);
}

#[given(regex = r#"^(?:a move that was just undone|I undid a move)$"#)]
fn given_move_just_undone(world: &mut MenuWs1World) {
    given_surface_just_moved(world);
    when_undo(world);
}

#[when("I redo")]
fn when_redo(world: &mut MenuWs1World) {
    assert!(
        world
            .owner
            .process_inputs(&[ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Redo,
                pressed: true,
            })])
            .expect("real DesktopOwner Redo")
    );
}

#[then("the move is applied again")]
fn then_move_applied_again(world: &mut MenuWs1World) {
    let (_, patch) = world
        .owner
        .surfacing_patch_by_name("moved_srf")
        .expect("moved_srf must exist in PartDocument");
    let p = patch.eval(0.0, 0.0);
    assert!(
        (p[0] - 2.0).abs() < 1e-6,
        "expected X=2 after redo, got {}",
        p[0]
    );
}

#[when("I create a new curve")]
fn when_create_new_curve(world: &mut MenuWs1World) {
    let curve = make_curve_at([0.0; 3], 3);
    world
        .owner
        .commit_surfacing_curve("Create Curve", "new_curve", curve.clone())
        .expect("commit curve clears redo stack in PartDocument");
    world.owner.surfacing_scene_mut().curves.insert(
        "new_curve".into(),
        StudioCurveRecord {
            curve,
            is_cos: false,
            unused: false,
        },
    );
}

#[then("Redo is disabled")]
fn then_redo_disabled(world: &mut MenuWs1World) {
    let state = world
        .owner
        .gui_command_state()
        .expect("gui command state");
    assert!(
        state.redo_label.is_none(),
        "PartDocument Redo must be disabled after a new edit"
    );
}

#[given(regex = r#"^(\d+) undo entries and Undo Depth (\d+)$"#)]
fn given_undo_entries_and_depth(world: &mut MenuWs1World, entries: usize, depth: usize) {
    let scene = world.owner.surfacing_scene_mut();
    scene.undo_depth = depth;
    scene.undo_entries = (0..entries).collect();
}

#[when(regex = r#"^I set Undo Depth to (\d+)$"#)]
fn when_set_undo_depth(world: &mut MenuWs1World, new_depth: usize) {
    world.owner.surfacing_scene_mut().set_undo_depth(new_depth);
}

#[then(regex = r#"^only the (\d+) most recent entries remain undoable$"#)]
fn then_only_n_most_recent_undoable(world: &mut MenuWs1World, expected: usize) {
    let entries = &world.owner.surfacing_scene().undo_entries;
    assert_eq!(entries.len(), expected);
    assert_eq!(entries.first().copied(), Some(20));
}

// --- 23: Reinvoke Last ---

#[given("the last command was Duplicate Object")]
fn given_last_cmd_duplicate(world: &mut MenuWs1World) {
    given_picked_surface(world);
    world.owner.surfacing_scene_mut().last_command = Some("Duplicate Object".into());
}

#[given("I ran Round and then picked objects with the Pick tool")]
fn given_ran_round_then_picked(world: &mut MenuWs1World) {
    given_picked_surface(world);
    let scene = world.owner.surfacing_scene_mut();
    scene.last_command = Some("Round".into());
    scene.selection = vec!["srf_1".into()];
}

#[when("I reinvoke last")]
fn when_reinvoke_last(world: &mut MenuWs1World) {
    let reinvoked = world.owner.surfacing_scene_mut().reinvoke_last();
    assert!(reinvoked.is_some());
}

#[then("Duplicate Object runs again on the current selection")]
fn then_duplicate_object_runs_again(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert_eq!(
        scene.reinvoked_command.as_deref(),
        Some("Duplicate Object")
    );
    assert_eq!(scene.reinvoked_selection, scene.selection);
}

#[then("Round starts again")]
fn then_round_starts_again(world: &mut MenuWs1World) {
    assert_eq!(
        world.owner.surfacing_scene().reinvoked_command.as_deref(),
        Some("Round")
    );
}
