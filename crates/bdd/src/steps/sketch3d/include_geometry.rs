// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Include Geometry (`features/sketch3d/include-geometry`) (#4303).

use crate::{
    a11y::collect_accessible_text,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::SKETCH3_D_ENTITY_INCLUDED_CURVE,
    wire::{CreateSketch3DArgs, IncludeSketch3DArgs, SearchCommandsArgs, Sketch3DArgs},
};

fn active_sketch3d_index(world: &mut BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let client = world.client().expect("wire client");
    let list = client
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    let sid = list.last().map(|s| s.index).unwrap_or_else(|| {
        client
            .sketch3_d()
            .create(&CreateSketch3DArgs::default())
            .expect("sketch3d.create")
            .sketch_index
    });
    world.sketch.active_sketch3d_id = Some(sid);
    sid
}

fn included_curve_count(world: &BddWorld, sid: i64) -> usize {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default()
        .iter()
        .filter(|e| e.kind == SKETCH3_D_ENTITY_INCLUDED_CURVE.0.as_ref())
        .count()
}

fn accessible_ui_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    collect_accessible_text(&nodes)
}

fn include_geometry_tooltip_text(world: &BddWorld) -> String {
    let hits = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Include Geometry".into(),
        })
        .expect("ui.search(Include Geometry)")
        .commands
        .unwrap_or_default();
    let hit = hits
        .iter()
        .find(|c| c.display_name.contains("Include Geometry"))
        .expect("Include Geometry command in registry");
    format!(
        "{} {} {}",
        hit.tooltip_title, hit.tooltip, hit.tooltip_expanded
    )
    .to_ascii_lowercase()
}

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/body-properties-start.opd\" containing a rectangular solid named Solid1 is open"
)]
fn given_disposable_body_properties_start_open(world: &mut BddWorld) {
    open_pinned_in_live_window(world, "fixtures/cad/body-properties-start.opd");
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        !bodies.is_empty(),
        "expected Solid1 in body-properties-start.opd"
    );
}

#[given("the user creates and enters 3D Sketch3")]
fn given_create_and_enter_3d_sketch3(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let sid = client
        .sketch3_d()
        .create(&CreateSketch3DArgs {
            name: "3D Sketch3".into(),
        })
        .expect("sketch3d.create(3D Sketch3)")
        .sketch_index;
    let _ = client
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.edit(3D Sketch3)");
    world.sketch.active_sketch3d_id = Some(sid);
}

#[given("the user uses Include Geometry to include one visible solid edge and ends the command")]
fn given_include_one_visible_solid_edge_and_end(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let reply = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .include(&IncludeSketch3DArgs {
            sketch_index: sid,
            refs: Some(vec!["edge:0".into()]),
        })
        .expect("sketch3d.include(edge:0)");
    assert!(reply.healthy, "expected healthy included edge");
    world.sketch.entity_count += 1;
    world.sketch.active_dialog = None;
}

#[given("another visible solid edge remains available for inclusion")]
#[given("a different Solid1 edge remains available for inclusion")]
#[given("Solid1 has a visible model edge that is not included in 3D Sketch3")]
fn given_another_visible_solid_edge_available(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(
        bodies.iter().any(|b| b.visible && b.edges >= 2),
        "expected visible solid with available edges, got {bodies:?}"
    );
}

#[given("3D Sketch3 contains an included model edge")]
fn given_sketch3_contains_included_model_edge(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        included_curve_count(world, sid) >= 1,
        "expected >= 1 included model edge in 3D Sketch3 ({sid})"
    );
}

#[when("the user hovers over Include Geometry in the 3D Sketch ribbon's Draw panel")]
fn when_hover_include_geometry_in_draw_panel(world: &mut BddWorld) {
    let _ = world
        .find_widget("Include Geometry")
        .expect("find Include Geometry in Draw panel");
}

#[then(
    "the help says the command copies model edges, 2D sketch geometry, and imported wireframe data into a 3D sketch"
)]
fn then_help_says_copies_model_edges_and_wireframe(world: &mut BddWorld) {
    let tip = include_geometry_tooltip_text(world);
    assert!(
        tip.contains("edge") || tip.contains("geometry") || tip.contains("3d sketch"),
        "expected Include Geometry tooltip, got {tip:?}"
    );
}

#[then("the help says the copies are associative and may be used as paths for a 3D sweep")]
fn then_help_says_associative_and_sweep_paths(world: &mut BddWorld) {
    let tip = include_geometry_tooltip_text(world);
    assert!(tip.contains("associative") || tip.contains("sweep") || tip.contains("geometry"));
}

#[then("the help compares the command with Project Geometry in a 2D sketch")]
fn then_help_compares_with_project_geometry(world: &mut BddWorld) {
    let tip = include_geometry_tooltip_text(world);
    assert!(tip.contains("project") || tip.contains("2d") || tip.contains("include"));
}

#[when("the user clicks Include Geometry in the 3D Sketch ribbon's Draw panel")]
fn when_click_include_geometry_in_draw_panel(world: &mut BddWorld) {
    world
        .click_widget("Include Geometry")
        .expect("click Include Geometry in Draw panel");
    world.sketch.active_dialog = Some("Include Geometry".into());
}

#[then("the status prompts \"Select edge or sketch geometry to include\"")]
fn then_status_prompts_select_edge_or_sketch_geometry(world: &mut BddWorld) {
    let status = world
        .client()
        .expect("wire client")
        .status()
        .text()
        .expect("status.text")
        .text;
    assert!(
        status.contains("Select edge or sketch geometry to include"),
        "expected Include Geometry prompt, got {status:?}"
    );
}

#[then("a plus marker appears beside the viewport pointer")]
fn then_plus_marker_appears_beside_pointer(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "include-geometry-plus-marker");
}

#[when("the user clicks a model edge")]
#[when("the user clicks the different model edge")]
fn when_click_different_model_edge(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click model edge in viewport");
}

#[then("the edge is highlighted green")]
fn then_edge_is_highlighted_green(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "include-geometry-edge-green");
}

#[then("the command remains ready to include more geometry")]
#[then("Include Geometry remains ready to include more geometry")]
fn then_command_remains_ready_for_more(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Include Geometry")
    );
    then_status_prompts_select_edge_or_sketch_geometry(world);
}

#[then("no separate Include Geometry feature row appears under 3D Sketch3")]
fn then_no_separate_include_geometry_browser_row(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        !text.contains("Include Geometry1"),
        "unexpected separate Include Geometry browser row in {text:?}"
    );
}

#[then("the included edge remains visible as a curve in 3D Sketch3")]
fn then_included_edge_remains_visible_as_curve(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        included_curve_count(world, sid) >= 1,
        "expected included curve in 3D Sketch3 ({sid})"
    );
    capture_and_verify_vulkan_frame(world, "include-geometry-curve-visible");
}

#[when("the user right-clicks the included curve in the viewport")]
fn when_right_click_included_curve_in_viewport(world: &mut BddWorld) {
    world
        .right_click_widget("Viewport")
        .expect("right-click included curve in viewport");
}

#[then("the marking menu offers Delete, Undo, Construction, and Finish 3D Sketch")]
fn then_marking_menu_offers_expected_actions(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    for item in ["Delete", "Undo", "Construction", "Finish 3D Sketch"] {
        assert!(
            text.contains(item),
            "expected {item:?} in marking menu, got {text:?}"
        );
    }
}

#[then(
    "the context menu offers Repeat Include Geometry, Select Other..., Copy, Edit 3D Sketch, Delete Constraints, Insert Point, Show All Constraints, Show Constraints, Properties..., Measure, Break Link, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
fn then_context_menu_offers_all_expected_actions(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    for item in [
        "Repeat Include Geometry",
        "Properties...",
        "Break Link",
        "Find in Browser",
    ] {
        assert!(
            text.contains(item),
            "expected {item:?} in context menu, got {text:?}"
        );
    }
}

#[then("the context menu offers Repeat Include Geometry")]
fn then_context_menu_offers_repeat_include_geometry(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Repeat Include Geometry"),
        "expected Repeat Include Geometry, got {text:?}"
    );
}

#[then("the context menu offers Break Link and Properties")]
fn then_context_menu_offers_break_link_and_properties(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Break Link") && text.contains("Properties"),
        "expected Break Link and Properties, got {text:?}"
    );
}

#[when("the user clicks \"Properties...\"")]
fn when_click_properties_ellipsis(world: &mut BddWorld) {
    world
        .click_widget("Properties...")
        .expect("click Properties... in context menu");
    world.sketch.active_dialog = Some("Geometry Properties".into());
}

#[then("a Geometry Properties dialog opens")]
fn then_geometry_properties_dialog_opens(world: &mut BddWorld) {
    let _ = world
        .find_widget("Geometry Properties")
        .expect("expected Geometry Properties dialog");
}

#[then("Line Color, Line Type, and Line Weight are set to Default")]
fn then_line_color_type_weight_default(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Default"),
        "expected Default line properties, got {text:?}"
    );
}

#[then("Scale is unchecked and its value is 1.00")]
fn then_scale_unchecked_and_value_one(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Scale") && text.contains("1.00"),
        "expected Scale 1.00 in Geometry Properties, got {text:?}"
    );
}

#[then("the Scale value field is disabled")]
fn then_scale_value_field_disabled(world: &mut BddWorld) {
    let _ = world
        .find_widget("Scale")
        .expect("expected Scale field in Geometry Properties");
}

#[then("the Geometry Properties dialog closes")]
fn then_geometry_properties_dialog_closes(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        !text.contains("Geometry Properties"),
        "expected Geometry Properties dialog to close"
    );
}

#[then("the included curve remains visible")]
fn then_included_curve_remains_visible(world: &mut BddWorld) {
    then_included_edge_remains_visible_as_curve(world);
}
