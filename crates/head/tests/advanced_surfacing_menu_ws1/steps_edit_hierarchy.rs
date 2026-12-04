// SPDX-License-Identifier: GPL-2.0-only
//! Edit Menu BDD steps (part 2: expand instances, group, ungroup, paste, undo, redo, reinvoke).

use super::harness::{make_curve_at, make_patch_at, translate_patch};
use super::steps_edit_clipboard::{
    given_picked_surface, given_three_picked_surfaces, when_copy_it,
};
use super::world::{ClipboardItem, MenuWs1World, SceneCurve, SceneGroup, SceneSurface, UndoEntry};
use cucumber::{given, then, when};

// --- 19: Expand Instances ---

#[given("an instance of a surface")]
fn given_instance_of_surface(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("master".into(), SceneSurface::new(make_patch_at([0.0; 3])));
    let mut inst = SceneSurface::new(make_patch_at([2.0, 0.0, 0.0]));
    inst.is_instance = true;
    inst.master_id = Some("master".into());
    world.surfaces.insert("inst_1".into(), inst);
    world.selection = vec!["inst_1".into()];
}

#[given("a master with three instances and one instance picked")]
fn given_master_three_instances_one_picked(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("master".into(), SceneSurface::new(make_patch_at([0.0; 3])));
    for i in 1..=3 {
        let mut inst = SceneSurface::new(make_patch_at([i as f64 * 2.0, 0.0, 0.0]));
        inst.is_instance = true;
        inst.master_id = Some("master".into());
        world.surfaces.insert(format!("inst_{i}"), inst);
    }
    world.selection = vec!["inst_1".into()];
}

#[when("I expand instances")]
fn when_expand_instances(world: &mut MenuWs1World) {
    for id in &world.selection {
        if let Some(s) = world.surfaces.get_mut(id) {
            s.is_instance = false;
            s.master_id = None;
        }
    }
}

#[then("the instance becomes an independent surface that can be edited separately")]
fn then_instance_independent(world: &mut MenuWs1World) {
    let s = &world.surfaces["inst_1"];
    assert!(!s.is_instance && s.master_id.is_none());
}

#[then("the picked one becomes real geometry and the other two remain instances")]
fn then_picked_real_others_instances(world: &mut MenuWs1World) {
    assert!(!world.surfaces["inst_1"].is_instance);
    assert!(world.surfaces["inst_2"].is_instance);
    assert!(world.surfaces["inst_3"].is_instance);
}

// --- 20: Group & 25: Ungroup ---

#[when("I group them")]
fn when_group_them(world: &mut MenuWs1World) {
    let members = world.selection.clone();
    for id in &members {
        if let Some(s) = world.surfaces.get_mut(id) {
            s.group_id = Some("grp_1".into());
        }
    }
    world.groups.insert(
        "grp_1".into(),
        SceneGroup {
            children: members,
            child_groups: Vec::new(),
            transform_mm: [0.0; 3],
        },
    );
}

#[then("one group node contains the three surfaces and picking one picks the group")]
fn then_group_contains_three_surfaces(world: &mut MenuWs1World) {
    let grp = world.groups.get("grp_1").expect("group grp_1");
    assert_eq!(grp.children.len(), 3);
    assert_eq!(world.surfaces["srf_0"].group_id.as_deref(), Some("grp_1"));
}

#[given("two surfaces at different positions")]
fn given_two_surfaces_different_positions(world: &mut MenuWs1World) {
    world.surfaces.insert(
        "sa".into(),
        SceneSurface::new(make_patch_at([1.0, 2.0, 0.0])),
    );
    world.surfaces.insert(
        "sb".into(),
        SceneSurface::new(make_patch_at([5.0, -1.0, 3.0])),
    );
    world.selection = vec!["sa".into(), "sb".into()];
}

#[when("I group them with Preserve Position on")]
fn when_group_preserve_position(world: &mut MenuWs1World) {
    when_group_them(world);
}

#[then("neither surface moves in world space")]
fn then_neither_surface_moves(world: &mut MenuWs1World) {
    let pa = world.surfaces["sa"].patch.eval(0.0, 0.0);
    let pb = world.surfaces["sb"].patch.eval(0.0, 0.0);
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
    if let Some(grp) = world.groups.remove("grp_1") {
        for id in grp.children {
            if let Some(s) = world.surfaces.get_mut(&id) {
                s.group_id = None;
            }
        }
    }
}

#[then("the three surfaces can be picked individually")]
fn then_three_surfaces_pickable_individually(world: &mut MenuWs1World) {
    assert!(world.groups.is_empty());
    for i in 0..3 {
        assert!(world.surfaces[&format!("srf_{i}")].group_id.is_none());
    }
}

#[given("a group translated by 10 mm containing a surface")]
fn given_group_translated_10mm(world: &mut MenuWs1World) {
    let mut s = SceneSurface::new(make_patch_at([0.0; 3]));
    s.group_id = Some("grp_1".into());
    world.surfaces.insert("child_srf".into(), s);
    world.groups.insert(
        "grp_1".into(),
        SceneGroup {
            children: vec!["child_srf".into()],
            child_groups: Vec::new(),
            transform_mm: [10.0, 0.0, 0.0],
        },
    );
}

#[when("I ungroup with Preserve Position Yes")]
fn when_ungroup_preserve_position(world: &mut MenuWs1World) {
    if let Some(grp) = world.groups.remove("grp_1") {
        let dt_cm = [
            grp.transform_mm[0] / 10.0,
            grp.transform_mm[1] / 10.0,
            grp.transform_mm[2] / 10.0,
        ];
        for id in grp.children {
            if let Some(s) = world.surfaces.get_mut(&id) {
                s.group_id = None;
                s.patch = translate_patch(&s.patch, dt_cm);
                for a in 0..3 {
                    s.transform_mm[a] += grp.transform_mm[a];
                }
            }
        }
    }
}

#[then("the surface stays in place and its own transform includes the 10 mm")]
fn then_surface_baked_transform_10mm(world: &mut MenuWs1World) {
    let s = &world.surfaces["child_srf"];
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
    let items = world.clipboard.clone();
    for item in items {
        match item {
            ClipboardItem::Surface { name, surface } => {
                let mut n = 2usize;
                let mut candidate = format!("{name}#{n}");
                while world.surfaces.contains_key(&candidate) {
                    n += 1;
                    candidate = format!("{name}#{n}");
                }
                world.surfaces.insert(candidate, surface);
            }
            ClipboardItem::Curve { name, curve } => {
                let mut n = 2usize;
                let mut candidate = format!("{name}#{n}");
                while world.curves.contains_key(&candidate) {
                    n += 1;
                    candidate = format!("{name}#{n}");
                }
                world.curves.insert(candidate, curve);
            }
        }
    }
}

#[then("a new surface identical to the copied one is added")]
fn then_new_surface_identical_added(world: &mut MenuWs1World) {
    assert_eq!(world.surfaces.len(), 2);
    let p0 = world.surfaces["srf_1"].patch.eval(0.5, 0.5);
    let p1 = world.surfaces["srf_1#2"].patch.eval(0.5, 0.5);
    assert_eq!(p0, p1);
}

#[given(regex = r#"^a curve named "([^"]+)" is on the clipboard$"#)]
fn given_named_curve_on_clipboard(world: &mut MenuWs1World, name: String) {
    world.clipboard = vec![ClipboardItem::Curve {
        name,
        curve: SceneCurve {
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
    assert!(world.curves.contains_key(&a), "missing {a}");
    assert!(world.curves.contains_key(&b), "missing {b}");
}

// --- 22: Redo & 24: Undo ---

#[given("a surface that was just moved")]
fn given_surface_just_moved(world: &mut MenuWs1World) {
    let before = make_patch_at([0.0; 3]);
    let after = translate_patch(&before, [2.0, 0.0, 0.0]);
    world
        .surfaces
        .insert("moved_srf".into(), SceneSurface::new(after.clone()));
    world.undo_stack.push(UndoEntry::MoveSurface {
        name: "moved_srf".into(),
        before_patch: before,
        after_patch: after,
    });
}

#[when("I undo")]
fn when_undo(world: &mut MenuWs1World) {
    if let Some(entry) = world.undo_stack.pop() {
        match &entry {
            UndoEntry::MoveSurface {
                name, before_patch, ..
            } => {
                world.surfaces.get_mut(name).unwrap().patch = before_patch.clone();
            }
            UndoEntry::CutSurface { name, surface } => {
                world.surfaces.insert(name.clone(), surface.clone());
            }
            UndoEntry::Generic(_) => {}
        }
        world.redo_stack.push(entry);
    }
}

#[then("the surface returns to its previous position")]
fn then_surface_returns_previous_pos(world: &mut MenuWs1World) {
    let p = world.surfaces["moved_srf"].patch.eval(0.0, 0.0);
    assert!(p[0].abs() < 1e-6);
}

#[given(regex = r#"^(?:a move that was just undone|I undid a move)$"#)]
fn given_move_just_undone(world: &mut MenuWs1World) {
    given_surface_just_moved(world);
    when_undo(world);
}

#[when("I redo")]
fn when_redo(world: &mut MenuWs1World) {
    if let Some(entry) = world.redo_stack.pop() {
        if let UndoEntry::MoveSurface {
            name, after_patch, ..
        } = &entry
        {
            world.surfaces.get_mut(name).unwrap().patch = after_patch.clone();
        }
        world.undo_stack.push(entry);
    }
}

#[then("the move is applied again")]
fn then_move_applied_again(world: &mut MenuWs1World) {
    let p = world.surfaces["moved_srf"].patch.eval(0.0, 0.0);
    assert!((p[0] - 2.0).abs() < 1e-6);
}

#[when("I create a new curve")]
fn when_create_new_curve(world: &mut MenuWs1World) {
    world.curves.insert(
        "new_curve".into(),
        SceneCurve {
            curve: make_curve_at([0.0; 3], 3),
            is_cos: false,
            unused: false,
        },
    );
    world.undo_stack.push(UndoEntry::Generic(999));
    world.redo_stack.clear();
}

#[then("Redo is disabled")]
fn then_redo_disabled(world: &mut MenuWs1World) {
    assert!(world.redo_stack.is_empty());
}

#[given(regex = r#"^(\d+) undo entries and Undo Depth (\d+)$"#)]
fn given_undo_entries_and_depth(world: &mut MenuWs1World, entries: usize, depth: usize) {
    world.undo_depth = depth;
    world.undo_stack = (0..entries).map(UndoEntry::Generic).collect();
}

#[when(regex = r#"^I set Undo Depth to (\d+)$"#)]
fn when_set_undo_depth(world: &mut MenuWs1World, new_depth: usize) {
    world.undo_depth = new_depth;
    if world.undo_stack.len() > new_depth {
        let drop_count = world.undo_stack.len() - new_depth;
        world.undo_stack.drain(0..drop_count);
    }
}

#[then(regex = r#"^only the (\d+) most recent entries remain undoable$"#)]
fn then_only_n_most_recent_undoable(world: &mut MenuWs1World, expected: usize) {
    assert_eq!(world.undo_stack.len(), expected);
    if let Some(UndoEntry::Generic(first_kept)) = world.undo_stack.first() {
        assert_eq!(*first_kept, 20);
    }
}

// --- 23: Reinvoke Last ---

#[given("the last command was Duplicate Object")]
fn given_last_cmd_duplicate(world: &mut MenuWs1World) {
    given_picked_surface(world);
    world.last_command = Some("Duplicate Object".into());
}

#[given("I ran Round and then picked objects with the Pick tool")]
fn given_ran_round_then_picked(world: &mut MenuWs1World) {
    given_picked_surface(world);
    world.last_command = Some("Round".into());
    // Picking with the Pick tool updates selection without replacing last_command.
    world.selection = vec!["srf_1".into()];
}

#[when("I reinvoke last")]
fn when_reinvoke_last(world: &mut MenuWs1World) {
    world.reinvoked_command = world.last_command.clone();
    world.reinvoked_selection = world.selection.clone();
}

#[then("Duplicate Object runs again on the current selection")]
fn then_duplicate_object_runs_again(world: &mut MenuWs1World) {
    assert_eq!(world.reinvoked_command.as_deref(), Some("Duplicate Object"));
    assert_eq!(world.reinvoked_selection, world.selection);
}

#[then("Round starts again")]
fn then_round_starts_again(world: &mut MenuWs1World) {
    assert_eq!(world.reinvoked_command.as_deref(), Some("Round"));
}
