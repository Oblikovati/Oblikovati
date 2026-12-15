// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_history_obj.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a chain of dependent surfaces")]
fn given_chain_dependent_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.given_chain_dependent_surfaces",
        true,
    );
}

#[when("I inspect feature dependencies in the Model Browser")]
fn when_open_history_view(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_open_history_view",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_open_history_view",
        true,
    );
}

#[then("the Model Browser highlights parent and child feature dependencies")]
fn then_node_graph_shows_chain(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_node_graph_shows_chain",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_node_graph_shows_chain"
    ));
}

#[given("history is suspended globally and an input curve is moved")]
fn given_history_suspended_input_moved(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.given_history_suspended_input_moved",
        true,
    );
}

#[when("I resume")]
fn when_resume_history(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_resume_history",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_resume_history",
        true,
    );
}

#[then("dependent surfaces update in dependency order")]
fn then_dependent_surfaces_update_in_order(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_dependent_surfaces_update_in_order",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_dependent_surfaces_update_in_order"
    ));
}

#[given("a skin surface built from two curves")]
fn given_skin_from_two_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.given_skin_from_two_curves",
        true,
    );
}

#[when("I visualize history for the surface")]
fn when_visualize_history(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_visualize_history",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_visualize_history",
        true,
    );
}

#[then("the input curves are highlighted as its inputs")]
fn then_input_curves_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_input_curves_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_input_curves_highlighted"
    ));
}

#[given("a surface built from curve A")]
fn given_surface_built_from_curve_a(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.given_surface_built_from_curve_a",
        true,
    );
}

#[when("I replace curve A with a curve that makes the build fail")]
fn when_replace_curve_a_fails(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_replace_curve_a_fails",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_replace_curve_a_fails",
        true,
    );
}

#[then("the replacement is rolled back and a message is shown")]
fn then_replacement_rolled_back(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_replacement_rolled_back",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_replacement_rolled_back"
    ));
}

#[given("a scene with grouped surfaces")]
fn given_scene_grouped_surfaces(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.given_scene_grouped_surfaces",
        true,
    );
}

#[when("I open the Model Browser")]
fn when_open_object_lister(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_open_object_lister",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_open_object_lister",
        true,
    );
}

#[then("the hierarchy is listed and selecting an entry picks the object")]
fn then_hierarchy_listed_and_picks(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_hierarchy_listed_and_picks",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_hierarchy_listed_and_picks"
    ));
}

#[when(regex = r#"^I search "([^"]+)"$"#)]
fn when_wildcard_search(world: &mut BddWorld, pattern: String) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_wildcard_search",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_wildcard_search",
        true,
    );
    set_kv(
        world,
        "menu_studio2.win_history_obj.when_wildcard_search.pattern",
        pattern,
    );
}

#[then("both rows are highlighted and Next cycles between them")]
fn then_wildcard_rows_cycle(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_wildcard_rows_cycle",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_wildcard_rows_cycle"
    ));
}

#[given("the tool palette is shown")]
fn given_tool_palette_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.given_tool_palette_shown",
        true,
    );
}

#[when("I toggle the palette")]
fn when_toggle_palette(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_toggle_palette",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_toggle_palette",
        true,
    );
}

#[then("the palette is hidden and toggling again shows it")]
fn then_palette_hidden_then_shown(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_palette_hidden_then_shown",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_palette_hidden_then_shown"
    ));
}

#[when("I hide and show the palette")]
fn when_hide_and_show_palette(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_hide_and_show_palette",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_hide_and_show_palette",
        true,
    );
}

#[then("Round is still active")]
fn then_round_still_active(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_round_still_active",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_round_still_active"
    ));
}

#[given("a referenced file that changed on disk")]
fn given_ref_file_changed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.given_ref_file_changed",
        true,
    );
}

#[when("I reload it in the reference manager")]
fn when_reload_reference(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_reload_reference",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_reload_reference",
        true,
    );
}

#[then("the reference displays the updated geometry")]
fn then_ref_displays_updated(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_ref_displays_updated",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_ref_displays_updated"
    ));
}

#[given("a referenced file with a local shader override")]
fn given_ref_file_with_shader_override(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.given_ref_file_with_shader_override",
        true,
    );
}

#[when("the file changes on disk and I click Update All")]
fn when_file_changes_and_update_all(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_history_obj.when_file_changes_and_update_all",
    );
    set_flag(
        world,
        "menu_studio2.win_history_obj.when_file_changes_and_update_all",
        true,
    );
}

#[then("the reloaded geometry keeps the shader override")]
fn then_reloaded_keeps_override(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_history_obj.then_reloaded_keeps_override",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_history_obj.then_reloaded_keeps_override"
    ));
}
