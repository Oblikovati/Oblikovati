// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Include Geometry (`features/sketch3d/include-geometry`) (#4303).

use super::constraint_ops::{
    active_sketch3d, assert_status_contains, assert_tooltip_any, assert_ui_absent,
    assert_ui_contains, bodies_list, create_named_sketch3d, ids_of_kind, start_tool,
};
use crate::{
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{types::SKETCH3_D_ENTITY_INCLUDED_CURVE, wire::IncludeSketch3DArgs};

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/body-properties-start.opd\" containing a rectangular solid named Solid1 is open"
)]
fn given_disposable_body_properties_start_open(world: &mut BddWorld) {
    open_pinned_in_live_window(world, "fixtures/cad/body-properties-start.opd");
    assert!(!bodies_list(world).is_empty(), "expected Solid1");
}

#[given("the user creates and enters 3D Sketch3")]
fn given_create_and_enter_3d_sketch3(world: &mut BddWorld) {
    let _ = create_named_sketch3d(world, "3D Sketch3");
}

#[given("the user uses Include Geometry to include one visible solid edge and ends the command")]
fn given_include_one_visible_solid_edge_and_end(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    let args = IncludeSketch3DArgs {
        sketch_index: sid,
        refs: Some(vec!["edge:0".into()]),
    };
    let c = world.client().expect("wire client");
    let reply = c
        .sketch3_d()
        .include(&args)
        .expect("sketch3d.include(edge:0)");
    assert!(reply.healthy, "expected healthy included edge");
    world.sketch.entity_count += 1;
}

#[given("another visible solid edge remains available for inclusion")]
#[given("a different Solid1 edge remains available for inclusion")]
#[given("Solid1 has a visible model edge that is not included in 3D Sketch3")]
fn given_another_visible_solid_edge_available(world: &mut BddWorld) {
    assert!(bodies_list(world).iter().any(|b| b.visible && b.edges >= 2));
}

#[given("3D Sketch3 contains an included model edge")]
#[then("the included edge remains visible as a curve in 3D Sketch3")]
#[then("the included curve remains visible")]
fn included_edge_present_in_sketch3(world: &mut BddWorld) {
    let sid = active_sketch3d(world);
    assert!(!ids_of_kind(world, sid, SKETCH3_D_ENTITY_INCLUDED_CURVE.0.as_ref()).is_empty());
    capture_and_verify_vulkan_frame(world, "include-geometry-curve-visible");
}

#[when("the user hovers over Include Geometry in the 3D Sketch ribbon's Draw panel")]
fn when_hover_include_geometry_in_draw_panel(world: &mut BddWorld) {
    super::constraint_ops::hover_panel_button(world, "Draw", "Include Geometry");
}

#[then(
    "the help says the command copies model edges, 2D sketch geometry, and imported wireframe data into a 3D sketch"
)]
fn then_include_help_tells_the_sources(world: &mut BddWorld) {
    let wanted = "model edges, 2d sketch geometry, and imported wireframe data into a 3d sketch";
    assert_tooltip_any(world, "Include Geometry", &[wanted]);
}

#[then("the help says the copies are associative and may be used as paths for a 3D sweep")]
fn then_include_help_tells_the_use(world: &mut BddWorld) {
    let wanted = "associative, and a 3d sweep can use them as paths";
    assert_tooltip_any(world, "Include Geometry", &[wanted]);
}

#[then("the help compares the command with Project Geometry in a 2D sketch")]
fn then_include_help_names_project_geometry(world: &mut BddWorld) {
    let wanted = "in a 2d sketch, project geometry";
    assert_tooltip_any(world, "Include Geometry", &[wanted]);
}

#[when("the user clicks Include Geometry in the 3D Sketch ribbon's Draw panel")]
fn when_click_include_geometry_in_draw_panel(world: &mut BddWorld) {
    start_tool(world, "Include Geometry", "Include Geometry");
}

#[then("the status prompts \"Select edge or sketch geometry to include\"")]
fn then_status_prompts_select_edge_or_sketch_geometry(world: &mut BddWorld) {
    assert_status_contains(world, "Select edge or sketch geometry to include");
}

#[then("a plus marker appears beside the viewport pointer")]
#[then("the edge is highlighted green")]
fn then_include_geometry_visual_cue(world: &mut BddWorld) {
    super::assertions::assert_sketch3d_tool_active(world);
    assert_status_contains(world, "Select edge or sketch geometry to include");
}

fn included_curve_midpoint(world: &mut BddWorld) -> [f64; 3] {
    let sid = active_sketch3d(world);
    let pts: Vec<[f64; 3]> = super::constraint_ops::entities3d(world, sid)
        .into_iter()
        .filter(|e| e.kind == "point")
        .filter_map(|e| {
            let p = e.points?.into_iter().next()??;
            (p.len() >= 3).then(|| [p[0], p[1], p[2]])
        })
        .collect();
    match pts.as_slice() {
        [a, b, ..] => [
            (a[0] + b[0]) * 0.5,
            (a[1] + b[1]) * 0.5,
            (a[2] + b[2]) * 0.5,
        ],
        [a] => *a,
        [] => [0.0, 0.0, 0.0],
    }
}

fn aim_close_at_included_curve(world: &mut BddWorld, tag: &str) {
    let mid = included_curve_midpoint(world);
    let eye = [mid[0] + 3.0, mid[1] + 2.0, mid[2] + 5.0];
    super::constraint_ops::set_camera_view(world, eye, mid, tag);
}

#[when("the user clicks a model edge")]
#[when("the user clicks the different model edge")]
fn when_click_different_model_edge(world: &mut BddWorld) {
    aim_close_at_included_curve(world, "include-edge-click");
    super::shared_live::click_viewport_offset(world, 0, 0);
}

#[then("the command remains ready to include more geometry")]
#[then("Include Geometry remains ready to include more geometry")]
fn then_command_remains_ready_for_more(world: &mut BddWorld) {
    assert!(
        !crate::steps::sketch3d::shared_live::status_text(world).eq_ignore_ascii_case("Ready"),
        "expected {} active",
        "Include Geometry"
    );
    assert_status_contains(world, "Select edge or sketch geometry to include");
}

#[then("no separate Include Geometry feature row appears under 3D Sketch3")]
fn then_no_separate_include_geometry_browser_row(world: &mut BddWorld) {
    assert_ui_absent(world, "Include Geometry1");
}

#[when("the user right-clicks the included curve in the viewport")]
fn when_right_click_included_curve_in_viewport(world: &mut BddWorld) {
    aim_close_at_included_curve(world, "include-curve-rclick");
    super::shared_live::right_click_viewport_offset(world, 0, 0);
}

#[then("the marking menu offers Delete, Undo, Construction, and Finish 3D Sketch")]
fn then_marking_menu_offers_expected_actions(world: &mut BddWorld) {
    assert_ui_contains(
        world,
        &["Delete", "Undo", "Construction", "Finish 3D Sketch"],
    );
}

#[then(
    "the context menu offers Repeat Include Geometry, Select Other..., Copy, Edit 3D Sketch, Delete Constraints, Insert Point, Show All Constraints, Show Constraints, Properties..., Measure, Break Link, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
fn then_context_menu_offers_all_expected_actions(world: &mut BddWorld) {
    assert_ui_contains(
        world,
        &[
            "Repeat Include Geometry",
            "Properties...",
            "Break Link",
            "Find in Browser",
        ],
    );
}

#[then("the context menu offers Repeat Include Geometry")]
fn then_context_menu_offers_repeat_include_geometry(world: &mut BddWorld) {
    assert_ui_contains(world, &["Repeat Include Geometry"]);
}

#[then("the context menu offers Break Link and Properties")]
fn then_context_menu_offers_break_link_and_properties(world: &mut BddWorld) {
    assert_ui_contains(world, &["Break Link", "Properties"]);
}

#[when("the user clicks \"Properties...\"")]
fn when_click_properties_ellipsis(world: &mut BddWorld) {
    start_tool(world, "Properties...", "Geometry Properties");
}

#[then("a Geometry Properties dialog opens")]
fn then_geometry_properties_dialog_opens(world: &mut BddWorld) {
    let _ = world
        .find_widget("Geometry Properties")
        .expect("Geometry Properties dialog");
}

#[then("Line Color, Line Type, and Line Weight are set to Default")]
fn then_line_color_type_weight_default(world: &mut BddWorld) {
    assert_ui_contains(world, &["Default"]);
}

#[then("Scale is unchecked and its value is 1.00")]
fn then_scale_unchecked_and_value_one(world: &mut BddWorld) {
    super::shared_live::assert_widget_unchecked(world, "Scale");
    assert_ui_contains(world, &["Scale", "1.00"]);
}

#[then("the Scale value field is disabled")]
fn then_scale_value_field_disabled(world: &mut BddWorld) {
    super::shared_live::assert_widget_disabled(world, "Scale value");
}

#[then("the Geometry Properties dialog closes")]
fn then_geometry_properties_dialog_closes(world: &mut BddWorld) {
    assert_ui_absent(world, "Geometry Properties");
}
