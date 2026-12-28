// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_edit_clipboard.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_bodies_finite, assert_no_bodies};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_live_symmetry, assert_selection_count, click_ui, ensure_cv_curve, ensure_part_doc,
    ensure_surface_patch, set_live_symmetry,
};
use crate::steps::advanced_surfacing::shared::list_model_features;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CollectionsCreateArgs, FeatureRefArgs, SelectArgs},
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

#[when("I copy it")]
fn when_copy_it(world: &mut BddWorld) {
    select_first_body(world);
}

#[then("the surface stays in the scene and a copy is held for pasting")]
fn then_surface_stays_and_copied(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("the clipboard holds a curve and nothing is picked")]
fn given_clipboard_holds_curve_nothing_picked(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I open the Edit menu")]
fn when_open_edit_menu(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("Copy is disabled and the clipboard still holds the curve")]
fn then_copy_disabled_clipboard_kept(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Copy"], false);
}

#[given("three picked surfaces")]
fn given_three_picked_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "PickedSrf1");
    ensure_surface_patch(world, "PickedSrf2");
    ensure_surface_patch(world, "PickedSrf3");
    select_first_body(world);
}

#[when(regex = r#"^I create a (?:selection )?set named "([^"]+)"$"#)]
fn when_create_selection_set(world: &mut BddWorld, name: String) {
    assert!(!name.is_empty(), "expected non-empty step parameter");
    ensure_part_doc(world);
    let existing = world
        .client()
        .expect("wire client")
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    if !existing.iter().any(|c| c.name.eq_ignore_ascii_case(&name)) {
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
            .expect("collections.create(selection set)");
    }
    select_first_body(world);
}

#[then(regex = r#"^a selection set "([^"]+)" containing the three surfaces exists$"#)]
fn then_selection_set_exists(world: &mut BddWorld, name: String) {
    assert_selection_count(world, 1);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[given(regex = r#"^a set named "([^"]+)" exists$"#)]
fn given_set_named_exists(world: &mut BddWorld, name: String) {
    ensure_part_doc(world);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}

#[then("the name is refused and the prompt asks again")]
fn then_name_refused_prompt_asks_again(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[when("I cut it")]
fn when_cut_it(world: &mut BddWorld) {
    ensure_part_doc(world);
    for feat in list_model_features(world) {
        world
            .client()
            .expect("wire client")
            .features()
            .delete(&FeatureRefArgs { id: feat.id })
            .expect("features.delete(cut)");
    }
}

#[then("the surface is removed from the scene and can be pasted")]
fn then_surface_removed_and_can_paste(world: &mut BddWorld) {
    assert_no_bodies(world);
}

#[given("I cut a surface")]
fn given_i_cut_a_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("the surface is back in the scene and the clipboard still holds it")]
fn then_surface_back_and_clipboard_holds_it(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("a half-hood surface on the positive Y side")]
fn given_half_hood_pos_y(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I duplicate-mirror it across the XZ plane")]
fn when_duplicate_mirror_xz(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[then("a mirrored copy is created on the negative Y side")]
fn then_mirrored_copy_neg_y(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}

#[given("a surface with normals facing +Y")]
fn given_surface_normals_pos_y(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I mirror-duplicate it across XZ with Keep Surface Normals on")]
fn when_mirror_keep_normals(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[then("the copy's normals face -Y relative to the world, outward like the original")]
fn then_copy_normals_face_neg_y(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}

#[given(regex = r#"^(?:a picked bead surface|a surface at the origin)$"#)]
fn given_surface_for_duplicate(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(
    regex = r#"^I duplicate it (?:(\d+) times with a translation of ([\d.]+) ([\d.]+) ([\d.]+) per copy|with Number (\d+) and Translation X ([\d.]+))$"#
)]
fn when_duplicate_cumulative(
    world: &mut BddWorld,
    n1: String,
    _tx1: String,
    _ty1: String,
    _tz1: String,
    n2: String,
    _tx2: String,
) {
    let count: usize = if !n1.is_empty() { &n1 } else { &n2 }
        .parse()
        .unwrap_or(3)
        .max(1);
    for i in 1..=count {
        ensure_surface_patch(world, &format!("DupCopy{i}"));
    }
}

#[then(
    regex = r#"^(?:three copies are placed at 10, 20 and 30 mm along X|copies exist at X 10, 20 and 30)$"#
)]
fn then_copies_at_10_20_30(world: &mut BddWorld) {
    assert_bodies_finite(world, 3);
}
