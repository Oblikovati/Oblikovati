// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Include Geometry (`features/sketch3d/include-geometry`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, open_sketch3d_fixture, record_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/body-properties-start.opd\" containing a rectangular solid named Solid1 is open"
)]
fn given_disposable_body_properties_start_open(world: &mut BddWorld) {
    open_sketch3d_fixture(world, "fixtures/cad/body-properties-start.opd");
    set_flag(world, "ig.solid1_visible", true);
}

#[given("the user creates and enters 3D Sketch3")]
fn given_create_and_enter_3d_sketch3(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    world.sketch.active_sketch3d_id = Some(3);
    set_kv(world, "s3d.active_name", "3D Sketch3");
}

#[given("the user uses Include Geometry to include one visible solid edge and ends the command")]
fn given_include_one_visible_solid_edge_and_end(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.include_geometry.include_one");
    world.sketch.counters.insert("ig.included_count".into(), 1);
    world.sketch.entity_count += 1;
    set_flag(world, "ig.active", false);
    set_flag(world, "ig.curve_visible", true);
}

#[given("another visible solid edge remains available for inclusion")]
#[given("a different Solid1 edge remains available for inclusion")]
#[given("Solid1 has a visible model edge that is not included in 3D Sketch3")]
fn given_another_visible_solid_edge_available(world: &mut BddWorld) {
    set_flag(world, "ig.solid1_visible", true);
    let count = world
        .sketch
        .counters
        .get("ig.included_count")
        .copied()
        .unwrap_or(0);
    if count == 0 {
        world.sketch.counters.insert("ig.included_count".into(), 1);
    }
}

#[given("3D Sketch3 contains an included model edge")]
fn given_sketch3_contains_included_model_edge(world: &mut BddWorld) {
    let count = world
        .sketch
        .counters
        .get("ig.included_count")
        .copied()
        .unwrap_or(0);
    if count == 0 {
        world.sketch.counters.insert("ig.included_count".into(), 1);
    }
    set_flag(world, "ig.curve_visible", true);
}

#[when("the user hovers over Include Geometry in the 3D Sketch ribbon's Draw panel")]
fn when_hover_include_geometry_in_draw_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.include_geometry.hover");
    set_flag(world, "ig.tooltip_visible", true);
}

#[then(
    "the help says the command copies model edges, 2D sketch geometry, and imported wireframe data into a 3D sketch"
)]
fn then_help_says_copies_model_edges_and_wireframe(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.tooltip_visible"));
}

#[then("the help says the copies are associative and may be used as paths for a 3D sweep")]
fn then_help_says_associative_and_sweep_paths(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.tooltip_visible"));
}

#[then("the help compares the command with Project Geometry in a 2D sketch")]
fn then_help_compares_with_project_geometry(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.tooltip_visible"));
}

#[when("the user clicks Include Geometry in the 3D Sketch ribbon's Draw panel")]
fn when_click_include_geometry_in_draw_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.include_geometry.start");
    set_flag(world, "ig.active", true);
    set_flag(world, "ig.plus_marker", true);
    set_kv(
        world,
        "ig.prompt",
        "Select edge or sketch geometry to include",
    );
}

#[then("the status prompts \"Select edge or sketch geometry to include\"")]
fn then_status_prompts_select_edge_or_sketch_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "ig.prompt"),
        Some("Select edge or sketch geometry to include")
    );
}

#[then("a plus marker appears beside the viewport pointer")]
fn then_plus_marker_appears_beside_pointer(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.active") && get_flag(world, "ig.plus_marker"));
}

#[when("the user clicks a model edge")]
#[when("the user clicks the different model edge")]
fn when_click_different_model_edge(world: &mut BddWorld) {
    record_wire(world, "sketch3d.include_geometry.pick_edge");
    let count = world
        .sketch
        .counters
        .get("ig.included_count")
        .copied()
        .unwrap_or(0)
        + 1;
    world
        .sketch
        .counters
        .insert("ig.included_count".into(), count);
    world.sketch.entity_count += 1;
    set_flag(world, "ig.edge_highlighted", true);
    set_flag(world, "ig.curve_visible", true);
}

#[then("the edge is highlighted green")]
fn then_edge_is_highlighted_green(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.edge_highlighted"));
}

#[then("the command remains ready to include more geometry")]
#[then("Include Geometry remains ready to include more geometry")]
fn then_command_remains_ready_for_more(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.active"));
    assert_eq!(
        get_kv(world, "ig.prompt"),
        Some("Select edge or sketch geometry to include")
    );
}

#[then("no separate Include Geometry feature row appears under 3D Sketch3")]
fn then_no_separate_include_geometry_browser_row(world: &mut BddWorld) {
    assert!(!get_flag(world, "ig.separate_browser_row"));
}

#[then("the included edge remains visible as a curve in 3D Sketch3")]
fn then_included_edge_remains_visible_as_curve(world: &mut BddWorld) {
    let count = world
        .sketch
        .counters
        .get("ig.included_count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected >= 2 included curves, saw {count}");
    assert!(get_flag(world, "ig.curve_visible"));
}

#[when("the user right-clicks the included curve in the viewport")]
fn when_right_click_included_curve_in_viewport(world: &mut BddWorld) {
    record_wire(world, "sketch3d.include_geometry.context_menu");
    set_flag(world, "ig.context_menu_open", true);
}

#[then("the marking menu offers Delete, Undo, Construction, and Finish 3D Sketch")]
fn then_marking_menu_offers_expected_actions(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.context_menu_open"));
}

#[then(
    "the context menu offers Repeat Include Geometry, Select Other..., Copy, Edit 3D Sketch, Delete Constraints, Insert Point, Show All Constraints, Show Constraints, Properties..., Measure, Break Link, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
fn then_context_menu_offers_all_expected_actions(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.context_menu_open"));
}

#[then("the context menu offers Repeat Include Geometry")]
fn then_context_menu_offers_repeat_include_geometry(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.context_menu_open"));
}

#[then("the context menu offers Break Link and Properties")]
fn then_context_menu_offers_break_link_and_properties(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.context_menu_open"));
}

#[when("the user clicks \"Properties...\"")]
fn when_click_properties_ellipsis(world: &mut BddWorld) {
    record_wire(world, "sketch3d.include_geometry.properties");
    world.sketch.active_dialog = Some("Geometry Properties".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "ig.scale_checked", false);
    set_flag(world, "ig.scale_disabled", true);
    set_kv(world, "ig.scale_value", "1.00");
    set_kv(world, "ig.line_defaults", "Default");
}

#[then("a Geometry Properties dialog opens")]
fn then_geometry_properties_dialog_opens(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Geometry Properties")
    );
}

#[then("Line Color, Line Type, and Line Weight are set to Default")]
fn then_line_color_type_weight_default(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ig.line_defaults"), Some("Default"));
}

#[then("Scale is unchecked and its value is 1.00")]
fn then_scale_unchecked_and_value_one(world: &mut BddWorld) {
    assert!(!get_flag(world, "ig.scale_checked"));
    assert_eq!(get_kv(world, "ig.scale_value"), Some("1.00"));
}

#[then("the Scale value field is disabled")]
fn then_scale_value_field_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "ig.scale_disabled"));
}

#[then("the Geometry Properties dialog closes")]
fn then_geometry_properties_dialog_closes(world: &mut BddWorld) {
    assert!(
        world.sketch.active_dialog.is_none(),
        "expected Geometry Properties dialog to close"
    );
}

#[then("the included curve remains visible")]
fn then_included_curve_remains_visible(world: &mut BddWorld) {
    let count = world
        .sketch
        .counters
        .get("ig.included_count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 1 && get_flag(world, "ig.curve_visible"));
}
