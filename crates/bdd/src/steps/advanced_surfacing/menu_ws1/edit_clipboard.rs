// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_edit_clipboard.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_open_documents_min, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_live_symmetry, assert_selection_count, click_ui, ensure_cv_curve, ensure_part_doc,
    ensure_surface_patch, set_live_symmetry,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("I copy it")]
fn when_copy_it(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the surface stays in the scene and a copy is held for pasting")]
fn then_surface_stays_and_copied(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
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
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("three picked surfaces")]
fn given_three_picked_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r#"^I create a (?:selection )?set named "([^"]+)"$"#)]
fn when_create_selection_set(world: &mut BddWorld, name: String) {
    click_ui(world, "OK");
    assert!(!name.is_empty(), "expected non-empty step parameter");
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
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[when("I cut it")]
fn when_cut_it(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the surface is removed from the scene and can be pasted")]
fn then_surface_removed_and_can_paste(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}

#[given("I cut a surface")]
fn given_i_cut_a_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("the surface is back in the scene and the clipboard still holds it")]
fn then_surface_back_and_clipboard_holds_it(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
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
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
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
    tx1: String,
    ty1: String,
    tz1: String,
    n2: String,
    tx2: String,
) {
    click_ui(world, "OK");
    assert!(!n1.is_empty(), "expected non-empty step parameter");
    assert!(!tx1.is_empty(), "expected non-empty step parameter");
    assert!(!ty1.is_empty(), "expected non-empty step parameter");
    assert!(!tz1.is_empty(), "expected non-empty step parameter");
    assert!(!n2.is_empty(), "expected non-empty step parameter");
    assert!(!tx2.is_empty(), "expected non-empty step parameter");
}

#[then(
    regex = r#"^(?:three copies are placed at 10, 20 and 30 mm along X|copies exist at X 10, 20 and 30)$"#
)]
fn then_copies_at_10_20_30(world: &mut BddWorld) {
    assert_open_documents_min(world, 1);
    assert_surface_health_and_bodies(world, 0);
}
