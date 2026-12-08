// SPDX-License-Identifier: GPL-2.0-only
//! Edit Menu BDD steps (part 1: copy, selection set, cut, duplicate mirror, duplicate object).

use super::harness::{
    load_half_hood_patch, make_curve_at, make_patch_at, make_xz_facing_pos_y_patch,
};
use super::world::MenuWs1World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{
    StudioClipboardItem, StudioCurveRecord, StudioSurfaceRecord, patch_unit_normal,
};

// --- 14: Copy & 16: Cut ---

#[given("a picked surface")]
pub(super) fn given_picked_surface(world: &mut MenuWs1World) {
    let patch = make_patch_at([0.0; 3]);
    world
        .owner
        .commit_surfacing_patch("Create Surface", "srf_1", patch.clone())
        .expect("commit srf_1");
    let scene = world.owner.surfacing_scene_mut();
    scene
        .surfaces
        .insert("srf_1".into(), StudioSurfaceRecord::new(patch));
    scene.selection = vec!["srf_1".into()];
}

#[when("I copy it")]
pub(super) fn when_copy_it(world: &mut MenuWs1World) {
    let copied = world.owner.surfacing_scene_mut().copy_selection();
    assert!(copied > 0, "expected at least one copied surface");
}

#[then("the surface stays in the scene and a copy is held for pasting")]
fn then_surface_stays_and_copied(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_patch_by_name("srf_1").is_some());
    assert_eq!(world.owner.surfacing_scene().clipboard.len(), 1);
}

#[given("the clipboard holds a curve and nothing is picked")]
fn given_clipboard_holds_curve_nothing_picked(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.selection.clear();
    scene.clipboard = vec![StudioClipboardItem::Curve {
        name: "clip_c1".into(),
        curve: StudioCurveRecord {
            curve: make_curve_at([0.0; 3], 3),
            is_cos: false,
            unused: false,
        },
    }];
}

#[when("I open the Edit menu")]
fn when_open_edit_menu(world: &mut MenuWs1World) {
    // Querying live edit-menu command availability does not mutate the clipboard.
    let _can_copy = world.owner.surfacing_scene().can_copy();
}

#[then("Copy is disabled and the clipboard still holds the curve")]
fn then_copy_disabled_clipboard_kept(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(!scene.can_copy());
    assert_eq!(scene.clipboard.len(), 1);
    assert!(matches!(
        scene.clipboard[0],
        StudioClipboardItem::Curve { .. }
    ));
}

// --- 15: Create Selection Set ---

#[given("three picked surfaces")]
pub(super) fn given_three_picked_surfaces(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.selection.clear();
    for i in 0..3 {
        let name = format!("srf_{i}");
        scene.surfaces.insert(
            name.clone(),
            StudioSurfaceRecord::new(make_patch_at([i as f64 * 2.0, 0.0, 0.0])),
        );
        scene.selection.push(name);
    }
}

#[when(regex = r#"^I create a (?:selection )?set named "([^"]+)"$"#)]
fn when_create_selection_set(world: &mut MenuWs1World, name: String) {
    let _ = world.owner.surfacing_scene_mut().create_selection_set(name);
}

#[then(regex = r#"^a selection set "([^"]+)" containing the three surfaces exists$"#)]
fn then_selection_set_exists(world: &mut MenuWs1World, name: String) {
    let items = world
        .owner
        .surfacing_scene()
        .selection_sets
        .get(&name)
        .expect("selection set");
    assert_eq!(items.len(), 3);
}

#[given(regex = r#"^a set named "([^"]+)" exists$"#)]
fn given_set_named_exists(world: &mut MenuWs1World, name: String) {
    world
        .owner
        .surfacing_scene_mut()
        .selection_sets
        .insert(name, vec!["srf_0".into()]);
}

#[then("the name is refused and the prompt asks again")]
fn then_name_refused_prompt_asks_again(world: &mut MenuWs1World) {
    let msg = world
        .owner
        .surfacing_scene()
        .prompt_message
        .as_deref()
        .expect("refusal prompt");
    assert!(msg.contains("already exists"));
}

// --- 16: Cut ---

#[when("I cut it")]
fn when_cut_it(world: &mut MenuWs1World) {
    let cut_items = world.owner.surfacing_scene_mut().cut_selection();
    assert!(!cut_items.is_empty(), "expected selected surface to cut");
    for (name, _) in cut_items {
        if let Some((feat_id, _)) = world.owner.surfacing_patch_by_name(&name) {
            world
                .owner
                .set_surfacing_feature_suppressed("Cut Surface", feat_id, true)
                .expect("suppress cut surface in part history");
        }
    }
}

#[then("the surface is removed from the scene and can be pasted")]
fn then_surface_removed_and_can_paste(world: &mut MenuWs1World) {
    assert!(world.owner.surfacing_patch_by_name("srf_1").is_none());
    assert!(!world.owner.surfacing_scene().surfaces.contains_key("srf_1"));
    assert_eq!(world.owner.surfacing_scene().clipboard.len(), 1);
}

#[given("I cut a surface")]
fn given_i_cut_a_surface(world: &mut MenuWs1World) {
    given_picked_surface(world);
    when_cut_it(world);
}

#[then("the surface is back in the scene and the clipboard still holds it")]
fn then_surface_back_and_clipboard_holds_it(world: &mut MenuWs1World) {
    assert!(
        world.owner.surfacing_patch_by_name("srf_1").is_some(),
        "real PartDocument Undo must restore srf_1"
    );
    assert_eq!(world.owner.surfacing_scene().clipboard.len(), 1);
}

// --- 17: Duplicate Mirror ---

#[given("a half-hood surface on the positive Y side")]
fn given_half_hood_pos_y(world: &mut MenuWs1World) {
    let patch = load_half_hood_patch(&mut world.owner, &world.files);
    let scene = world.owner.surfacing_scene_mut();
    scene
        .surfaces
        .insert("half_hood".into(), StudioSurfaceRecord::new(patch));
    scene.selection = vec!["half_hood".into()];
}

#[when("I duplicate-mirror it across the XZ plane")]
fn when_duplicate_mirror_xz(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .duplicate_mirror_xz("half_hood", "half_hood_mirror", false)
        .expect("duplicate mirror XZ");
}

#[then("a mirrored copy is created on the negative Y side")]
fn then_mirrored_copy_neg_y(world: &mut MenuWs1World) {
    let m = &world.owner.surfacing_scene().surfaces["half_hood_mirror"].patch;
    let mid = m.eval(0.5, 0.5);
    assert!(mid[1] < 0.0, "expected negative Y, got {}", mid[1]);
}

#[given("a surface with normals facing +Y")]
fn given_surface_normals_pos_y(world: &mut MenuWs1World) {
    let patch = make_xz_facing_pos_y_patch(2.0);
    let n = patch_unit_normal(&patch, 0.5, 0.5);
    assert!(n[1] > 0.9, "original normal must face +Y, got {:?}", n);
    world
        .owner
        .surfacing_scene_mut()
        .surfaces
        .insert("side_panel".into(), StudioSurfaceRecord::new(patch));
}

#[when("I mirror-duplicate it across XZ with Keep Surface Normals on")]
fn when_mirror_keep_normals(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .duplicate_mirror_xz("side_panel", "side_panel_mirror", true)
        .expect("duplicate mirror keep normals");
}

#[then("the copy's normals face -Y relative to the world, outward like the original")]
fn then_copy_normals_face_neg_y(world: &mut MenuWs1World) {
    let m = &world.owner.surfacing_scene().surfaces["side_panel_mirror"].patch;
    let n = patch_unit_normal(m, 0.5, 0.5);
    assert!(
        n[1] < -0.9,
        "mirrored outward normal must face -Y, got {:?}",
        n
    );
}

// --- 18: Duplicate Object ---

#[given(regex = r#"^(?:a picked bead surface|a surface at the origin)$"#)]
fn given_surface_for_duplicate(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "bead".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    scene.selection = vec!["bead".into()];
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
    world
        .owner
        .surfacing_scene_mut()
        .duplicate_object_cumulative("bead", count, [dx_mm, dy_mm, dz_mm])
        .expect("duplicate cumulative");
}

#[then(
    regex = r#"^(?:three copies are placed at 10, 20 and 30 mm along X|copies exist at X 10, 20 and 30)$"#
)]
fn then_copies_at_10_20_30(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    let base_x = scene.surfaces["bead"].patch.eval(0.0, 0.0)[0];
    for (idx, expected_mm) in [(1, 10.0), (2, 20.0), (3, 30.0)] {
        let copy = &scene.surfaces[&format!("bead_copy_{idx}")];
        let x_mm = (copy.patch.eval(0.0, 0.0)[0] - base_x) * 10.0;
        assert!((x_mm - expected_mm).abs() < 1e-6);
    }
}
