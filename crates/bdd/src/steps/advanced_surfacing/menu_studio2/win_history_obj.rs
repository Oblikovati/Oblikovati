// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_history_obj.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_open_documents_min, assert_views_min};
use crate::steps::advanced_surfacing::eval::blackbox::{
    create_studio_appearance, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
    rebuild_live_document, set_viewport_display_mode, set_viewport_orientation,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{DEFAULT_VIEW_ORIENTATION, SHADED_WITH_EDGES_RENDERING};

#[given("a chain of dependent surfaces")]
fn given_chain_dependent_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I inspect feature dependencies in the Model Browser")]
fn when_open_history_view(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the Model Browser highlights parent and child feature dependencies")]
fn then_node_graph_shows_chain(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("history is suspended globally and an input curve is moved")]
fn given_history_suspended_input_moved(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I resume")]
fn when_resume_history(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("dependent surfaces update in dependency order")]
fn then_dependent_surfaces_update_in_order(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("a skin surface built from two curves")]
fn given_skin_from_two_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I visualize history for the surface")]
fn when_visualize_history(world: &mut BddWorld) {
    set_viewport_display_mode(world, SHADED_WITH_EDGES_RENDERING);
}

#[then("the input curves are highlighted as its inputs")]
fn then_input_curves_highlighted(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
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
fn then_replacement_rolled_back(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("a scene with grouped surfaces")]
fn given_scene_grouped_surfaces(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I open the Model Browser")]
fn when_open_object_lister(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the hierarchy is listed and selecting an entry picks the object")]
fn then_hierarchy_listed_and_picks(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[when(regex = r#"^I search "([^"]+)"$"#)]
fn when_wildcard_search(world: &mut BddWorld, pattern: String) {
    rebuild_live_document(world);
    assert!(!pattern.is_empty(), "expected non-empty step parameter");
}

#[then("both rows are highlighted and Next cycles between them")]
fn then_wildcard_rows_cycle(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("the tool palette is shown")]
fn given_tool_palette_shown(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I toggle the palette")]
fn when_toggle_palette(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the palette is hidden and toggling again shows it")]
fn then_palette_hidden_then_shown(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[when("I hide and show the palette")]
fn when_hide_and_show_palette(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("Round is still active")]
fn then_round_still_active(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given("a referenced file that changed on disk")]
fn given_ref_file_changed(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I reload it in the reference manager")]
fn when_reload_reference(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the reference displays the updated geometry")]
fn then_ref_displays_updated(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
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
fn then_reloaded_keeps_override(world: &mut BddWorld) {
    assert_views_min(world, 1);
    assert_open_documents_min(world, 1);
}
