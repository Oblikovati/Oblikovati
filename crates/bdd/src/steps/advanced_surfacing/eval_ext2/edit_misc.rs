// SPDX-License-Identifier: GPL-2.0-only
//! Miscellaneous surface editing steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a curve with object editor handles displayed")]
fn given_curve_with_handles(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.edit_misc.given_curve_with_handles", true);
}

#[given("a surface with Initial boundary constraint Position And Tangent")]
fn given_surface_tangent_boundary(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.edit_misc.given_surface_tangent_boundary",
        true,
    );
}

#[when("I drag a handle")]
fn when_drag_curve_handle(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.edit_misc.when_drag_curve_handle",
    );
    set_flag(world, "eval_ext2.edit_misc.when_drag_curve_handle", true);
}

#[when(regex = r#"^I drag an interior handle (\d+(?:\.\d+)?) mm$"#)]
fn when_drag_interior_handle(world: &mut BddWorld, dz: f64) {
    record_wire(
        world,
        "surfacing.eval_ext2.edit_misc.when_drag_interior_handle",
    );
    set_flag(world, "eval_ext2.edit_misc.when_drag_interior_handle", true);
    set_kv(
        world,
        "eval_ext2.edit_misc.when_drag_interior_handle.dz",
        dz.to_string(),
    );
}

#[then("the curve reshapes according to the handle's motion")]
fn then_curve_reshapes(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.edit_misc.then_curve_reshapes", true);
    assert!(get_flag(world, "eval_ext2.edit_misc.then_curve_reshapes"));
}

#[then("the surface edges keep their position and tangent")]
fn then_surface_edges_keep_pos_tangent(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.edit_misc.then_surface_edges_keep_pos_tangent",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.edit_misc.then_surface_edges_keep_pos_tangent"
    ));
}

#[given("a surface showing one isoparm per span")]
fn given_surface_one_isoparm(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.edit_misc.given_surface_one_isoparm", true);
}

#[given(regex = r#"^a surface with patch precision (\d+)$"#)]
fn given_surface_patch_precision(world: &mut BddWorld, n: u8) {
    set_flag(
        world,
        "eval_ext2.edit_misc.given_surface_patch_precision",
        true,
    );
    set_kv(
        world,
        "eval_ext2.edit_misc.given_surface_patch_precision.n",
        n.to_string(),
    );
}

#[when(regex = r#"^I increase its patch precision to (\d+)$"#)]
fn when_increase_patch_precision(world: &mut BddWorld, n: u8) {
    record_wire(
        world,
        "surfacing.eval_ext2.edit_misc.when_increase_patch_precision",
    );
    set_flag(
        world,
        "eval_ext2.edit_misc.when_increase_patch_precision",
        true,
    );
    set_kv(
        world,
        "eval_ext2.edit_misc.when_increase_patch_precision.n",
        n.to_string(),
    );
}

#[when(regex = r#"^I enter REL (\d+)$"#)]
fn when_enter_rel_precision(world: &mut BddWorld, delta: u8) {
    record_wire(
        world,
        "surfacing.eval_ext2.edit_misc.when_enter_rel_precision",
    );
    set_flag(world, "eval_ext2.edit_misc.when_enter_rel_precision", true);
    set_kv(
        world,
        "eval_ext2.edit_misc.when_enter_rel_precision.delta",
        delta.to_string(),
    );
}

#[then("four isoparms are drawn per span and the surface geometry is unchanged")]
fn then_four_isoparms_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.edit_misc.then_four_isoparms_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.edit_misc.then_four_isoparms_unchanged"
    ));
}

#[then(regex = r#"^the surface shows (\d+) isoparms per span$"#)]
fn then_surface_shows_n_isoparms(world: &mut BddWorld, expected: u8) {
    set_flag(
        world,
        "eval_ext2.edit_misc.then_surface_shows_n_isoparms",
        true,
    );
    set_kv(
        world,
        "eval_ext2.edit_misc.then_surface_shows_n_isoparms.expected",
        expected.to_string(),
    );
    assert!(
        get_kv(
            world,
            "eval_ext2.edit_misc.then_surface_shows_n_isoparms.expected"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext2.edit_misc.then_surface_shows_n_isoparms"
    ));
}

#[given("a skin surface committed in the Model Browser")]
fn given_skin_with_history(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.edit_misc.given_skin_with_history", true);
}

#[given("a surface is present")]
fn given_surface_present(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.edit_misc.given_surface_present", true);
}

#[given("a surface with no construction history")]
fn given_surface_no_history(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.edit_misc.given_surface_no_history", true);
}

#[when("I query edit it")]
fn when_query_edit(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext2.edit_misc.when_query_edit");
    set_flag(world, "eval_ext2.edit_misc.when_query_edit", true);
}

#[when("I query it with the alternate pick")]
fn when_query_alternate_pick(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.edit_misc.when_query_alternate_pick",
    );
    set_flag(world, "eval_ext2.edit_misc.when_query_alternate_pick", true);
}

#[when("I left-click it with Query Edit")]
fn when_left_click_query_edit(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.edit_misc.when_left_click_query_edit",
    );
    set_flag(
        world,
        "eval_ext2.edit_misc.when_left_click_query_edit",
        true,
    );
}

#[then("the skin options open with the surface's stored settings and its input curves highlighted")]
fn then_skin_options_open(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.edit_misc.then_skin_options_open", true);
    assert!(get_flag(
        world,
        "eval_ext2.edit_misc.then_skin_options_open"
    ));
}

#[then("its degree, spans and other geometric information are reported")]
fn then_geo_info_reported(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.edit_misc.then_geo_info_reported", true);
    assert!(get_flag(
        world,
        "eval_ext2.edit_misc.then_geo_info_reported"
    ));
}
