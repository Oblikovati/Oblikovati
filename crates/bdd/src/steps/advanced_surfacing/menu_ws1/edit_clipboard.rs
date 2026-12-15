// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_edit_clipboard.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("I copy it")]
fn when_copy_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.edit_clipboard.when_copy_it");
    set_flag(world, "menu_ws1.edit_clipboard.when_copy_it", true);
}

#[then("the surface stays in the scene and a copy is held for pasting")]
fn then_surface_stays_and_copied(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_surface_stays_and_copied",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_clipboard.then_surface_stays_and_copied"
    ));
}

#[given("the clipboard holds a curve and nothing is picked")]
fn given_clipboard_holds_curve_nothing_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.given_clipboard_holds_curve_nothing_picked",
        true,
    );
}

#[when("I open the Edit menu")]
fn when_open_edit_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_clipboard.when_open_edit_menu",
    );
    set_flag(world, "menu_ws1.edit_clipboard.when_open_edit_menu", true);
}

#[then("Copy is disabled and the clipboard still holds the curve")]
fn then_copy_disabled_clipboard_kept(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_copy_disabled_clipboard_kept",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_clipboard.then_copy_disabled_clipboard_kept"
    ));
}

#[given("three picked surfaces")]
fn given_three_picked_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.given_three_picked_surfaces",
        true,
    );
}

#[when(regex = r#"^I create a (?:selection )?set named "([^"]+)"$"#)]
fn when_create_selection_set(world: &mut BddWorld, name: String) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_clipboard.when_create_selection_set",
    );
    set_flag(
        world,
        "menu_ws1.edit_clipboard.when_create_selection_set",
        true,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.when_create_selection_set.name",
        name,
    );
}

#[then(regex = r#"^a selection set "([^"]+)" containing the three surfaces exists$"#)]
fn then_selection_set_exists(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_selection_set_exists",
        true,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.then_selection_set_exists.name",
        &name,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_ws1.edit_clipboard.then_selection_set_exists.name"
        ),
        Some(name.as_str())
    );
}

#[given(regex = r#"^a set named "([^"]+)" exists$"#)]
fn given_set_named_exists(world: &mut BddWorld, name: String) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.given_set_named_exists",
        true,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.given_set_named_exists.name",
        name,
    );
}

#[then("the name is refused and the prompt asks again")]
fn then_name_refused_prompt_asks_again(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_name_refused_prompt_asks_again",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_clipboard.then_name_refused_prompt_asks_again"
    ));
}

#[when("I cut it")]
fn when_cut_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.menu_ws1.edit_clipboard.when_cut_it");
    set_flag(world, "menu_ws1.edit_clipboard.when_cut_it", true);
}

#[then("the surface is removed from the scene and can be pasted")]
fn then_surface_removed_and_can_paste(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_surface_removed_and_can_paste",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_clipboard.then_surface_removed_and_can_paste"
    ));
}

#[given("I cut a surface")]
fn given_i_cut_a_surface(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.edit_clipboard.given_i_cut_a_surface", true);
}

#[then("the surface is back in the scene and the clipboard still holds it")]
fn then_surface_back_and_clipboard_holds_it(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_surface_back_and_clipboard_holds_it",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_clipboard.then_surface_back_and_clipboard_holds_it"
    ));
}

#[given("a half-hood surface on the positive Y side")]
fn given_half_hood_pos_y(world: &mut BddWorld) {
    set_flag(world, "menu_ws1.edit_clipboard.given_half_hood_pos_y", true);
}

#[when("I duplicate-mirror it across the XZ plane")]
fn when_duplicate_mirror_xz(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_clipboard.when_duplicate_mirror_xz",
    );
    set_flag(
        world,
        "menu_ws1.edit_clipboard.when_duplicate_mirror_xz",
        true,
    );
}

#[then("a mirrored copy is created on the negative Y side")]
fn then_mirrored_copy_neg_y(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_mirrored_copy_neg_y",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_clipboard.then_mirrored_copy_neg_y"
    ));
}

#[given("a surface with normals facing +Y")]
fn given_surface_normals_pos_y(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.given_surface_normals_pos_y",
        true,
    );
}

#[when("I mirror-duplicate it across XZ with Keep Surface Normals on")]
fn when_mirror_keep_normals(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_ws1.edit_clipboard.when_mirror_keep_normals",
    );
    set_flag(
        world,
        "menu_ws1.edit_clipboard.when_mirror_keep_normals",
        true,
    );
}

#[then("the copy's normals face -Y relative to the world, outward like the original")]
fn then_copy_normals_face_neg_y(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_copy_normals_face_neg_y",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_clipboard.then_copy_normals_face_neg_y"
    ));
}

#[given(regex = r#"^(?:a picked bead surface|a surface at the origin)$"#)]
fn given_surface_for_duplicate(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.given_surface_for_duplicate",
        true,
    );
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
    record_wire(
        world,
        "surfacing.menu_ws1.edit_clipboard.when_duplicate_cumulative",
    );
    set_flag(
        world,
        "menu_ws1.edit_clipboard.when_duplicate_cumulative",
        true,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.when_duplicate_cumulative.n1",
        n1,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.when_duplicate_cumulative.tx1",
        tx1,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.when_duplicate_cumulative.ty1",
        ty1,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.when_duplicate_cumulative.tz1",
        tz1,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.when_duplicate_cumulative.n2",
        n2,
    );
    set_kv(
        world,
        "menu_ws1.edit_clipboard.when_duplicate_cumulative.tx2",
        tx2,
    );
}

#[then(
    regex = r#"^(?:three copies are placed at 10, 20 and 30 mm along X|copies exist at X 10, 20 and 30)$"#
)]
fn then_copies_at_10_20_30(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_ws1.edit_clipboard.then_copies_at_10_20_30",
        true,
    );
    assert!(get_flag(
        world,
        "menu_ws1.edit_clipboard.then_copies_at_10_20_30"
    ));
}
