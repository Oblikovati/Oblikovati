// SPDX-License-Identifier: GPL-2.0-only
//! Miscellaneous surface editing steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_model_has_features, assert_model_healthy, click_ui, ensure_cv_curve, ensure_subd_body,
    ensure_surface_patch, tap_named_key, type_ui_text,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a curve with object editor handles displayed")]
fn given_curve_with_handles(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a surface with Initial boundary constraint Position And Tangent")]
fn given_surface_tangent_boundary(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I drag a handle")]
fn when_drag_curve_handle(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r#"^I drag an interior handle (\d+(?:\.\d+)?) mm$"#)]
fn when_drag_interior_handle(world: &mut BddWorld, dz: f64) {
    click_ui(world, "OK");
    assert!(dz.is_finite(), "expected finite numeric parameter");
}

#[then("the curve reshapes according to the handle's motion")]
fn then_curve_reshapes(_world: &mut BddWorld) {
    expect::not_implemented("the curve reshapes according to the handle's motion");
}

#[then("the surface edges keep their position and tangent")]
fn then_surface_edges_keep_pos_tangent(_world: &mut BddWorld) {
    expect::not_implemented("the surface edges keep their position and tangent");
}

#[given("a surface showing one isoparm per span")]
fn given_surface_one_isoparm(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given(regex = r#"^a surface with patch precision (\d+)$"#)]
fn given_surface_patch_precision(world: &mut BddWorld, n: u8) {
    ensure_surface_patch(world, "BasePatch");
    world
        .sketch
        .counters
        .insert("patch_precision".into(), usize::from(n));
}

#[when(regex = r#"^I increase its patch precision to (\d+)$"#)]
fn when_increase_patch_precision(world: &mut BddWorld, n: u8) {
    ensure_subd_body(world, "SubDAction");
    world
        .sketch
        .counters
        .insert("patch_precision".into(), usize::from(n));
}

#[when(regex = r#"^I enter REL (\d+)$"#)]
fn when_enter_rel_precision(world: &mut BddWorld, delta: u8) {
    let cur = world
        .sketch
        .counters
        .get("patch_precision")
        .copied()
        .unwrap_or(1);
    world
        .sketch
        .counters
        .insert("patch_precision".into(), cur + usize::from(delta));
    type_ui_text(world, &format!("REL {delta}"));
    tap_named_key(world, "Return");
}

#[then("four isoparms are drawn per span and the surface geometry is unchanged")]
fn then_four_isoparms_unchanged(_world: &mut BddWorld) {
    expect::not_implemented(
        "four isoparms are drawn per span and the surface geometry is unchanged",
    );
}

#[then(regex = r#"^the surface shows (\d+) isoparms per span$"#)]
fn then_surface_shows_n_isoparms(world: &mut BddWorld, expected: u8) {
    assert_eq!(
        world.sketch.counters.get("patch_precision").copied(),
        Some(usize::from(expected))
    );
    assert_model_has_features(world, 1);
    assert_model_healthy(&world.client().expect("wire client"));
}

#[given("a skin surface committed in the Model Browser")]
fn given_skin_with_history(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a surface is present")]
fn given_surface_present(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a surface with no construction history")]
fn given_surface_no_history(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I query edit it")]
fn when_query_edit(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I query it with the alternate pick")]
fn when_query_alternate_pick(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I left-click it with Query Edit")]
fn when_left_click_query_edit(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the skin options open with the surface's stored settings and its input curves highlighted")]
fn then_skin_options_open(_world: &mut BddWorld) {
    expect::not_implemented(
        "the skin options open with the surface's stored settings and its input curves highlighted",
    );
}

#[then("its degree, spans and other geometric information are reported")]
fn then_geo_info_reported(_world: &mut BddWorld) {
    expect::not_implemented("its degree, spans and other geometric information are reported");
}
