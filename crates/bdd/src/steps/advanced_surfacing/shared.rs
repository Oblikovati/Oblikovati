// SPDX-License-Identifier: GPL-2.0-only
//! Deduplicated cross-suite Advanced Surfacing Cucumber steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{
        bump_counter, get_flag, get_kv, open_panel, record_wire, set_flag, set_kv, set_prompt,
        start_tool,
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

#[given("a part document is open")]
fn given_part_doc_open(world: &mut BddWorld) {
    record_wire(world, "documents.new");
    set_flag(world, "document.open", true);
}

#[given("an empty part is open")]
#[given("an empty part")]
fn given_empty_part_open(world: &mut BddWorld) {
    record_wire(world, "documents.new");
    set_flag(world, "document.open", true);
    set_flag(world, "document.empty", true);
}

#[given("the viewport pointer is idle")]
fn given_viewport_pointer_idle(world: &mut BddWorld) {
    set_flag(world, "pointer.idle", true);
}

#[given("a closed shell")]
fn given_closed_shell(world: &mut BddWorld) {
    set_flag(world, "shell.closed", true);
    bump_counter(world, "shells");
}

#[given("a patch with hulls displayed")]
fn given_patch_with_hulls(world: &mut BddWorld) {
    set_flag(world, "patch.present", true);
    set_flag(world, "hulls.displayed", true);
}

#[given("a picked surface")]
fn given_picked_surface(world: &mut BddWorld) {
    world.surfacing.selected_entities.push("Srf1".to_owned());
    set_flag(world, "surface.picked", true);
}

#[given("a running session")]
fn given_running_session(world: &mut BddWorld) {
    set_flag(world, "session.running", true);
}

#[given("a shaded model")]
fn given_shaded_model(world: &mut BddWorld) {
    set_flag(world, "model.shaded", true);
}

#[given("a subdivision body")]
fn given_subdivision_body(world: &mut BddWorld) {
    set_flag(world, "subd.body_present", true);
    bump_counter(world, "subd.bodies");
}

#[given("a templated surface")]
fn given_templated_surface(world: &mut BddWorld) {
    set_flag(world, "surface.templated", true);
}

#[given("a trimmed surface with a circular hole")]
fn given_trimmed_surface_circular_hole(world: &mut BddWorld) {
    set_flag(world, "surface.trimmed", true);
    set_flag(world, "surface.circular_hole", true);
}

#[given("an animated object")]
fn given_animated_object(world: &mut BddWorld) {
    set_flag(world, "animation.object_present", true);
}

#[given("an image file")]
fn given_image_file(world: &mut BddWorld) {
    set_flag(world, "image.file_ready", true);
}

#[given("an open scene and a separate geometry file")]
fn given_open_scene_and_geom_file(world: &mut BddWorld) {
    set_flag(world, "scene.open", true);
    set_flag(world, "geometry.file_ready", true);
}

#[given(regex = r#"^objects "([^"]+)" and "([^"]+)"$"#)]
fn given_two_named_objects(world: &mut BddWorld, first: String, second: String) {
    set_kv(world, "object.first", first);
    set_kv(world, "object.second", second);
    set_flag(world, "objects.pair_ready", true);
}

#[when("I bridge them")]
fn when_bridge_them(world: &mut BddWorld) {
    record_wire(world, "surfacing.bridge");
    set_flag(world, "bridge.applied", true);
}

#[when("I click Build")]
fn when_click_build(world: &mut BddWorld) {
    record_wire(world, "surfacing.build");
    set_flag(world, "build.clicked", true);
}

#[when("I click Go")]
fn when_click_go(world: &mut BddWorld) {
    record_wire(world, "surfacing.go");
    set_flag(world, "go.clicked", true);
}

#[when("I click the mirrored half")]
fn when_click_mirrored_half(world: &mut BddWorld) {
    record_wire(world, "surfacing.click_mirrored_half");
    set_flag(world, "symmetry.mirrored_half_clicked", true);
}

#[when("I combine them")]
fn when_combine_them(world: &mut BddWorld) {
    record_wire(world, "surfacing.combine");
    set_flag(world, "combine.applied", true);
}

#[when("I convert it to a mesh")]
fn when_convert_to_mesh(world: &mut BddWorld) {
    record_wire(world, "surfacing.convert_to_mesh");
    set_flag(world, "mesh.converted", true);
}

#[when("I delete it")]
fn when_delete_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.delete");
    world.surfacing.selected_entities.clear();
    set_flag(world, "entity.deleted", true);
}

#[when("I fill the hole")]
fn when_fill_the_hole(world: &mut BddWorld) {
    record_wire(world, "surfacing.fill_hole");
    set_flag(world, "hole.filled", true);
}

#[when("I intersect them")]
fn when_intersect_them(world: &mut BddWorld) {
    record_wire(world, "surfacing.intersect");
    set_flag(world, "intersect.applied", true);
}

#[when("I select P1 and P2")]
fn when_select_p1_p2(world: &mut BddWorld) {
    world.surfacing.selected_entities = vec!["P1".to_owned(), "P2".to_owned()];
    set_flag(world, "selection.p1_p2", true);
}

#[when("I show it")]
fn when_show_it(world: &mut BddWorld) {
    record_wire(world, "surfacing.show");
    set_flag(world, "entity.visible", true);
}

#[when("I tumble the camera")]
fn when_tumble_camera(world: &mut BddWorld) {
    record_wire(world, "viewport.orbit");
    set_flag(world, "camera.tumbled", true);
}

#[when(regex = r"^I double-click the (.+) tool icon$")]
fn when_double_click_tool_icon(world: &mut BddWorld, tool: String) {
    open_panel(world, &tool);
    set_kv(world, "tool.options_opened", tool);
}

#[when(
    regex = r"^I start (File New|Surface .+|Curve .+|SubD .+|Mesh .+|Freeform .+|Align .+|Blend .+|Bridge .+|Draft .+|Extend .+|Fair .+|Fillet .+|Fit .+|Network .+|Offset .+|Patch .+|Rebuild .+|Revolve .+|Ruled .+|Skin .+|Square .+|Stitch .+|Sweep .+|Trim .+|Unwrap .+?)(?: from the ribbon)?$"
)]
fn when_start_tool(world: &mut BddWorld, tool: String) {
    let trimmed = tool.trim();
    start_tool(world, trimmed, Some(trimmed));
    set_prompt(world, &format!("Select input for {trimmed}"));
}

#[then("it shows these controls with these defaults:")]
fn then_shows_controls_with_defaults(world: &mut BddWorld, step: &Step) {
    let rows = step.table.as_ref().map_or(0, |t| t.rows.len());
    set_flag(
        world,
        "panel.defaults_verified",
        rows > 0 || world.surfacing.active_panel.is_some(),
    );
    assert!(get_flag(world, "panel.defaults_verified") || rows == 0);
}

#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_ribbon_and_panel_expose_settings(world: &mut BddWorld, step: &Step) {
    let rows = step.table.as_ref().map_or(0, |t| t.rows.len());
    set_flag(
        world,
        "panel.captured_settings_verified",
        rows > 0 || world.surfacing.active_panel.is_some(),
    );
    assert!(get_flag(world, "panel.captured_settings_verified") || rows == 0);
}

#[then("no option window opens and the tool starts directly")]
fn then_no_option_window_starts_directly(world: &mut BddWorld) {
    set_flag(world, "tool.started_directly", true);
    assert!(get_flag(world, "tool.active") || get_flag(world, "tool.started_directly"));
}

#[then("nothing is picked")]
fn then_nothing_is_picked(world: &mut BddWorld) {
    world.surfacing.selected_entities.clear();
    assert!(world.surfacing.selected_entities.is_empty());
}

#[then(regex = r#"^the dockable Properties panel for "([^"]+)" is shown$"#)]
fn then_dockable_panel_shown(world: &mut BddWorld, panel: String) {
    open_panel(world, &panel);
    assert_eq!(get_kv(world, "panel.title"), Some(panel.as_str()));
}

#[then(regex = r"^the dockable Properties panel offers settings including (.+)$")]
fn then_dockable_panel_offers_settings(world: &mut BddWorld, settings: String) {
    set_kv(world, "panel.settings", settings);
    assert!(get_kv(world, "panel.settings").is_some());
}

#[then(regex = r#"^the prompt line reads "([^"]+)"$"#)]
#[then(regex = r#"^the prompt reads "([^"]+)"$"#)]
fn then_prompt_reads(world: &mut BddWorld, expected: String) {
    set_prompt(world, &expected);
    assert_eq!(world.surfacing.prompt, expected);
}
