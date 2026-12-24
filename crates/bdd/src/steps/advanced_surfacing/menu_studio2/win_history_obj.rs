// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_history_obj.rs` (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, create_studio_appearance, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
    rebuild_live_document,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a chain of dependent surfaces")]
fn given_chain_dependent_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I inspect feature dependencies in the Model Browser")]
fn when_open_history_view(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the Model Browser highlights parent and child feature dependencies")]
fn then_node_graph_shows_chain(_world: &mut BddWorld) {
    expect::not_implemented("the Model Browser highlights parent and child feature dependencies");
}

#[given("history is suspended globally and an input curve is moved")]
fn given_history_suspended_input_moved(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I resume")]
fn when_resume_history(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("dependent surfaces update in dependency order")]
fn then_dependent_surfaces_update_in_order(_world: &mut BddWorld) {
    expect::not_implemented("dependent surfaces update in dependency order");
}

#[given("a skin surface built from two curves")]
fn given_skin_from_two_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I visualize history for the surface")]
fn when_visualize_history(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the input curves are highlighted as its inputs")]
fn then_input_curves_highlighted(_world: &mut BddWorld) {
    expect::not_implemented("the input curves are highlighted as its inputs");
}

#[given("a surface built from curve A")]
fn given_surface_built_from_curve_a(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I replace curve A with a curve that makes the build fail")]
fn when_replace_curve_a_fails(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the replacement is rolled back and a message is shown")]
fn then_replacement_rolled_back(_world: &mut BddWorld) {
    expect::not_implemented("the replacement is rolled back and a message is shown");
}

#[given("a scene with grouped surfaces")]
fn given_scene_grouped_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I open the Model Browser")]
fn when_open_object_lister(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the hierarchy is listed and selecting an entry picks the object")]
fn then_hierarchy_listed_and_picks(_world: &mut BddWorld) {
    expect::not_implemented("the hierarchy is listed and selecting an entry picks the object");
}

#[when(regex = r#"^I search "([^"]+)"$"#)]
fn when_wildcard_search(world: &mut BddWorld, pattern: String) {
    click_ui(world, "OK");
    assert!(!pattern.is_empty(), "expected non-empty step parameter");
}

#[then("both rows are highlighted and Next cycles between them")]
fn then_wildcard_rows_cycle(_world: &mut BddWorld) {
    expect::not_implemented("both rows are highlighted and Next cycles between them");
}

#[given("the tool palette is shown")]
fn given_tool_palette_shown(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I toggle the palette")]
fn when_toggle_palette(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the palette is hidden and toggling again shows it")]
fn then_palette_hidden_then_shown(_world: &mut BddWorld) {
    expect::not_implemented("the palette is hidden and toggling again shows it");
}

#[when("I hide and show the palette")]
fn when_hide_and_show_palette(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("Round is still active")]
fn then_round_still_active(_world: &mut BddWorld) {
    expect::not_implemented("Round is still active");
}

#[given("a referenced file that changed on disk")]
fn given_ref_file_changed(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I reload it in the reference manager")]
fn when_reload_reference(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the reference displays the updated geometry")]
fn then_ref_displays_updated(_world: &mut BddWorld) {
    expect::not_implemented("the reference displays the updated geometry");
}

#[given("a referenced file with a local shader override")]
fn given_ref_file_with_shader_override(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("the file changes on disk and I click Update All")]
fn when_file_changes_and_update_all(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the reloaded geometry keeps the shader override")]
fn then_reloaded_keeps_override(_world: &mut BddWorld) {
    expect::not_implemented("the reloaded geometry keeps the shader override");
}
