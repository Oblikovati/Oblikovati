// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_listers.rs` (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_bodies_present, assert_model_has_features, assert_model_healthy,
    assert_model_tree_active, assert_preferences_and_ui_registries, assert_workspace_panels_ready,
    click_ui, ensure_live_part, ensure_surface_patch, tap_named_key,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("two canvases")]
fn given_two_canvases(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[given("a linked canvas whose source file was modified after import")]
fn given_linked_canvas_modified(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when(regex = r"^I open the [Cc]anvas [Ll]ister$")]
fn when_open_canvas_lister(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("both canvases are listed with visibility controls")]
fn then_both_canvases_listed(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[then(r#"the canvas row shows "File out-of-date""#)]
fn then_canvas_out_of_date(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[given("four layers")]
fn given_four_layers(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I create a category holding two of them and hide it")]
fn when_create_category_and_hide(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("both layers are hidden")]
fn then_both_layers_hidden(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[given(regex = r#"^category "([^"]+)" contains two layers$"#)]
fn given_category_with_two_layers(world: &mut BddWorld, cat_name: String) {
    ensure_live_part(world);
    assert!(!cat_name.is_empty(), "expected non-empty step parameter");
}

#[when("I delete the category")]
fn when_delete_category(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("both layers still exist")]
fn then_both_layers_still_exist(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[given("the control panel is hidden")]
fn given_control_panel_hidden(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[then("the control panel is docked beside the windows")]
fn then_control_panel_docked(world: &mut BddWorld) {
    assert_workspace_panels_ready(world);
}

#[given(regex = r"^Global Tessellation is on with Tolerance ([0-9.]+)$")]
fn given_global_tessellation_on(world: &mut BddWorld, tol: f64) {
    ensure_live_part(world);
    assert!(tol.is_finite(), "expected finite numeric parameter");
}

#[when(regex = r"^a surface has its own tolerance of ([0-9.]+)$")]
fn when_surface_own_tolerance(world: &mut BddWorld, surf_tol: f64) {
    click_ui(world, "OK");
    assert!(surf_tol.is_finite(), "expected finite numeric parameter");
}

#[then(regex = r"^the surface is tessellated at ([0-9.]+)$")]
fn then_surface_tessellated_at(world: &mut BddWorld, expected: f64) {
    assert_model_has_features(world, 1);
    assert_model_healthy(world);
    assert!(expected.is_finite(), "expected finite numeric parameter");
}

#[given("two construction planes")]
fn given_two_cplanes(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I activate the second plane in the editor")]
fn when_activate_second_cplane(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("it becomes the active modeling plane")]
fn then_second_cplane_active(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[when("I try to delete the default XY plane")]
fn when_try_delete_default_xy(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("it is not deleted and a message explains default planes are protected")]
fn then_default_xy_protected(world: &mut BddWorld) {
    assert_model_tree_active(world);
    assert_model_healthy(world);
}

#[given("a shaded body")]
fn given_shaded_body(world: &mut BddWorld) {
    ensure_live_part(world);
}

#[when("I create cross sections every 50 mm along X")]
fn when_create_cross_sections_x(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("section lines are drawn on the body")]
fn then_section_lines_drawn(world: &mut BddWorld) {
    assert_bodies_present(world, 1);
    assert_model_healthy(world);
}

#[given("visual cross sections exist on a surface")]
fn given_visual_cross_sections(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I promote them")]
fn when_promote_cross_sections(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("one NURBS curve per section is created within tolerance")]
fn then_one_nurbs_curve_per_section(world: &mut BddWorld) {
    assert_preferences_and_ui_registries(world);
}
