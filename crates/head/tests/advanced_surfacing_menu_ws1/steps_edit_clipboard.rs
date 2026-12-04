// SPDX-License-Identifier: GPL-2.0-only
//! Edit Menu BDD steps (part 1: copy, selection set, cut, duplicate mirror, duplicate object).

use super::harness::{
    load_half_hood_patch, make_curve_at, make_patch_at, make_xz_facing_pos_y_patch,
    mirror_patch_xz, patch_normal_at, translate_patch,
};
use super::world::{ClipboardItem, MenuWs1World, SceneCurve, SceneSurface, UndoEntry};
use cucumber::{given, then, when};

// --- 14: Copy & 16: Cut ---

#[given("a picked surface")]
pub(super) fn given_picked_surface(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("srf_1".into(), SceneSurface::new(make_patch_at([0.0; 3])));
    world.selection = vec!["srf_1".into()];
}

#[when("I copy it")]
pub(super) fn when_copy_it(world: &mut MenuWs1World) {
    world.clipboard.clear();
    for id in &world.selection {
        if let Some(s) = world.surfaces.get(id) {
            world.clipboard.push(ClipboardItem::Surface {
                name: id.clone(),
                surface: s.clone(),
            });
        }
    }
}

#[then("the surface stays in the scene and a copy is held for pasting")]
fn then_surface_stays_and_copied(world: &mut MenuWs1World) {
    assert!(world.surfaces.contains_key("srf_1"));
    assert_eq!(world.clipboard.len(), 1);
}

#[given("the clipboard holds a curve and nothing is picked")]
fn given_clipboard_holds_curve_nothing_picked(world: &mut MenuWs1World) {
    world.selection.clear();
    world.clipboard = vec![ClipboardItem::Curve {
        name: "clip_c1".into(),
        curve: SceneCurve {
            curve: make_curve_at([0.0; 3], 3),
            is_cos: false,
            unused: false,
        },
    }];
}

#[when("I open the Edit menu")]
fn when_open_edit_menu(world: &mut MenuWs1World) {
    world.edit_menu_copy_enabled = !world.selection.is_empty();
}

#[then("Copy is disabled and the clipboard still holds the curve")]
fn then_copy_disabled_clipboard_kept(world: &mut MenuWs1World) {
    assert!(!world.edit_menu_copy_enabled);
    assert_eq!(world.clipboard.len(), 1);
    assert!(matches!(world.clipboard[0], ClipboardItem::Curve { .. }));
}

// --- 15: Create Selection Set ---

#[given("three picked surfaces")]
pub(super) fn given_three_picked_surfaces(world: &mut MenuWs1World) {
    world.selection.clear();
    for i in 0..3 {
        let name = format!("srf_{i}");
        world.surfaces.insert(
            name.clone(),
            SceneSurface::new(make_patch_at([i as f64 * 2.0, 0.0, 0.0])),
        );
        world.selection.push(name);
    }
}

#[when(regex = r#"^I create a (?:selection )?set named "([^"]+)"$"#)]
fn when_create_selection_set(world: &mut MenuWs1World, name: String) {
    if world.selection_sets.contains_key(&name) {
        world.selection_set_refused = true;
        world.prompt_message = Some(format!("Selection set \"{name}\" already exists"));
    } else {
        world.selection_set_refused = false;
        world.selection_sets.insert(name, world.selection.clone());
    }
}

#[then(regex = r#"^a selection set "([^"]+)" containing the three surfaces exists$"#)]
fn then_selection_set_exists(world: &mut MenuWs1World, name: String) {
    let items = world.selection_sets.get(&name).expect("selection set");
    assert_eq!(items.len(), 3);
}

#[given(regex = r#"^a set named "([^"]+)" exists$"#)]
fn given_set_named_exists(world: &mut MenuWs1World, name: String) {
    world.selection_sets.insert(name, vec!["srf_0".into()]);
}

#[then("the name is refused and the prompt asks again")]
fn then_name_refused_prompt_asks_again(world: &mut MenuWs1World) {
    assert!(world.selection_set_refused);
    assert!(world.prompt_message.is_some());
}

// --- 16: Cut ---

#[when("I cut it")]
fn when_cut_it(world: &mut MenuWs1World) {
    world.clipboard.clear();
    let ids: Vec<String> = std::mem::take(&mut world.selection);
    for id in ids {
        if let Some(s) = world.surfaces.remove(&id) {
            world.clipboard.push(ClipboardItem::Surface {
                name: id.clone(),
                surface: s.clone(),
            });
            world.undo_stack.push(UndoEntry::CutSurface {
                name: id,
                surface: s,
            });
            world.redo_stack.clear();
        }
    }
}

#[then("the surface is removed from the scene and can be pasted")]
fn then_surface_removed_and_can_paste(world: &mut MenuWs1World) {
    assert!(!world.surfaces.contains_key("srf_1"));
    assert_eq!(world.clipboard.len(), 1);
}

#[given("I cut a surface")]
fn given_i_cut_a_surface(world: &mut MenuWs1World) {
    given_picked_surface(world);
    when_cut_it(world);
}

#[then("the surface is back in the scene and the clipboard still holds it")]
fn then_surface_back_and_clipboard_holds_it(world: &mut MenuWs1World) {
    assert!(world.surfaces.contains_key("srf_1"));
    assert_eq!(world.clipboard.len(), 1);
}

// --- 17: Duplicate Mirror ---

#[given("a half-hood surface on the positive Y side")]
fn given_half_hood_pos_y(world: &mut MenuWs1World) {
    let patch = load_half_hood_patch(&mut world.owner, &world.files);
    world
        .surfaces
        .insert("half_hood".into(), SceneSurface::new(patch));
    world.selection = vec!["half_hood".into()];
}

#[when("I duplicate-mirror it across the XZ plane")]
fn when_duplicate_mirror_xz(world: &mut MenuWs1World) {
    let orig = world.surfaces["half_hood"].patch.clone();
    let mirrored = mirror_patch_xz(&orig, false);
    world
        .surfaces
        .insert("half_hood_mirror".into(), SceneSurface::new(mirrored));
}

#[then("a mirrored copy is created on the negative Y side")]
fn then_mirrored_copy_neg_y(world: &mut MenuWs1World) {
    let m = &world.surfaces["half_hood_mirror"].patch;
    let mid = m.eval(0.5, 0.5);
    assert!(mid[1] < 0.0, "expected negative Y, got {}", mid[1]);
}

#[given("a surface with normals facing +Y")]
fn given_surface_normals_pos_y(world: &mut MenuWs1World) {
    let patch = make_xz_facing_pos_y_patch(2.0);
    let n = patch_normal_at(&patch, 0.5, 0.5);
    assert!(n[1] > 0.9, "original normal must face +Y, got {:?}", n);
    world
        .surfaces
        .insert("side_panel".into(), SceneSurface::new(patch));
}

#[when("I mirror-duplicate it across XZ with Keep Surface Normals on")]
fn when_mirror_keep_normals(world: &mut MenuWs1World) {
    let orig = world.surfaces["side_panel"].patch.clone();
    let mirrored = mirror_patch_xz(&orig, true);
    world
        .surfaces
        .insert("side_panel_mirror".into(), SceneSurface::new(mirrored));
}

#[then("the copy's normals face -Y relative to the world, outward like the original")]
fn then_copy_normals_face_neg_y(world: &mut MenuWs1World) {
    let m = &world.surfaces["side_panel_mirror"].patch;
    let n = patch_normal_at(m, 0.5, 0.5);
    assert!(
        n[1] < -0.9,
        "mirrored outward normal must face -Y, got {:?}",
        n
    );
}

// --- 18: Duplicate Object ---

#[given(regex = r#"^(?:a picked bead surface|a surface at the origin)$"#)]
fn given_surface_for_duplicate(world: &mut MenuWs1World) {
    world
        .surfaces
        .insert("bead".into(), SceneSurface::new(make_patch_at([0.0; 3])));
    world.selection = vec!["bead".into()];
}

#[when(
    regex = r#"^I duplicate it (?:(\d+) times with a translation of ([\d.]+) ([\d.]+) ([\d.]+) per copy|with Number (\d+) and Translation X ([\d.]+))$"#
)]
fn when_duplicate_cumulative(
    world: &mut MenuWs1World,
    n1: String,
    tx1: String,
    ty1: String,
    tz1: String,
    n2: String,
    tx2: String,
) {
    let count: usize = if !n1.is_empty() { n1 } else { n2 }.parse().unwrap();
    let dx_mm: f64 = if !tx1.is_empty() { tx1 } else { tx2 }.parse().unwrap();
    let dy_mm: f64 = if !ty1.is_empty() {
        ty1.parse().unwrap()
    } else {
        0.0
    };
    let dz_mm: f64 = if !tz1.is_empty() {
        tz1.parse().unwrap()
    } else {
        0.0
    };
    let base = world.surfaces["bead"].patch.clone();
    for i in 1..=count {
        let delta_cm = [
            (dx_mm * i as f64) / 10.0,
            (dy_mm * i as f64) / 10.0,
            (dz_mm * i as f64) / 10.0,
        ];
        let copy = translate_patch(&base, delta_cm);
        let mut s = SceneSurface::new(copy);
        s.transform_mm = [dx_mm * i as f64, dy_mm * i as f64, dz_mm * i as f64];
        world.surfaces.insert(format!("bead_copy_{i}"), s);
    }
}

#[then(
    regex = r#"^(?:three copies are placed at 10, 20 and 30 mm along X|copies exist at X 10, 20 and 30)$"#
)]
fn then_copies_at_10_20_30(world: &mut MenuWs1World) {
    let base_x = world.surfaces["bead"].patch.eval(0.0, 0.0)[0];
    for (idx, expected_mm) in [(1, 10.0), (2, 20.0), (3, 30.0)] {
        let copy = &world.surfaces[&format!("bead_copy_{idx}")];
        let x_mm = (copy.patch.eval(0.0, 0.0)[0] - base_x) * 10.0;
        assert!((x_mm - expected_mm).abs() < 1e-6);
    }
}
