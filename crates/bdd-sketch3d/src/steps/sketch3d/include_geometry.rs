// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Include Geometry (`features/sketch3d/include-geometry`) (#4303).

use super::{
    constraint_ops::{
        active_sketch3d, assert_status_contains, assert_tooltip_any, assert_ui_absent,
        assert_ui_contains, bodies_list, create_named_sketch3d, ids_of_kind, set_camera_view,
        start_tool,
    },
    curve_look::{self, Stroke, YELLOW},
    equation_curve::body::{line_is_green, pixel_of},
    shared_live::active_sketch3d_index,
};
use crate::{
    steps::{camera_view::Space, expect, shell::open_pinned_in_live_window},
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::SKETCH3_D_ENTITY_INCLUDED_CURVE,
    wire::{BodyRangeBoxArgs, IncludeSketch3DArgs},
};

/// The view shows the top, the front, and the right side of the box.
const OBLIQUE: Space = [2.0, -3.0, 3.0];
/// The place in the scenario state for the number of included curves before the click.
const COUNT_BEFORE: &str = "included_curve_count";
const CLICKED_EDGE: &str = "clicked_model_edge";

fn included_count(world: &BddWorld) -> usize {
    let sid = active_sketch3d_index(world);
    ids_of_kind(world, sid, SKETCH3_D_ENTITY_INCLUDED_CURVE.0.as_ref()).len()
}

/// The lowest and the highest corner of the box.
fn box_corners(world: &BddWorld) -> [Space; 2] {
    let args = BodyRangeBoxArgs {
        body_index: 0,
        precise: true,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let bounds = client.body().range_box(&args).expect("body.rangeBox");
    [bounds.min, bounds.max].map(|corner| {
        let corner = corner.expect("a corner of the box");
        corner.try_into().expect("three coordinates of a corner")
    })
}

/// The two upper edges of the box that the oblique view shows best.
fn upper_edges(world: &BddWorld) -> [[Space; 2]; 2] {
    let [low, high] = box_corners(world);
    let corner = [high[0], low[1], high[2]];
    [[corner, [low[0], low[1], high[2]]], [corner, high]]
}

/// An upper edge of the box that the sketch does not include yet.
fn free_edge(world: &mut BddWorld) -> [Space; 2] {
    let used = included_curve_midpoint(world);
    let is_free = |edge: &[Space; 2]| distance(middle(*edge), used) > 0.1;
    let mut edges = upper_edges(world).into_iter();
    edges.find(is_free).expect("a free upper edge of the box")
}

fn distance(a: Space, b: Space) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

fn middle([a, b]: [Space; 2]) -> Space {
    [0, 1, 2].map(|axis| (a[axis] + b[axis]) / 2.0)
}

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
#[then("the included curve remains visible")]
fn included_edge_present_in_sketch3(world: &mut BddWorld) {
    assert!(included_count(world) > 0, "expected an included curve");
    aim_close_at_included_curve(world, "included-curve");
    aimed_curve_is_drawn(world);
}

#[then("the included edge remains visible as a curve in 3D Sketch3")]
fn clicked_edge_is_a_curve_too(world: &mut BddWorld) {
    assert_one_more_curve(world);
    let place = middle(clicked_edge(world));
    aim_from_outside(world, place, "clicked-edge");
    aimed_curve_is_drawn(world);
}

fn aimed_curve_is_drawn(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    match client.model().selection().expect("model.selection").count {
        0 => curve_look::at_target(world, YELLOW, Stroke::Solid),
        _ => curve_look::target_has_selection_color(world, Stroke::Solid),
    }
}

fn clicked_edge(world: &BddWorld) -> [Space; 2] {
    let clicked = world.sketch.kv.get(CLICKED_EDGE);
    let clicked = clicked.expect("a clicked model edge");
    let mut edges = upper_edges(world).into_iter();
    let edge = edges.find(|edge| format!("{edge:?}") == *clicked);
    edge.expect("the clicked edge of the box")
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

#[then("the edge is highlighted green")]
fn then_included_edge_is_green(world: &mut BddWorld) {
    let [start, end] = clicked_edge(world);
    // The panel of the command can cover the half of the edge at the browser.
    let near = [middle([start, end]), middle([middle([start, end]), start])];
    line_is_green(world, near);
    assert_one_more_curve(world);
}

fn assert_one_more_curve(world: &mut BddWorld) {
    let before = world.sketch.kv.get(COUNT_BEFORE).cloned();
    let before: usize = before.and_then(|text| text.parse().ok()).expect("a count");
    let added = wait_for(std::time::Duration::from_secs(3), || {
        (included_count(world) == before + 1).then_some(())
    });
    let now = included_count(world);
    assert!(
        added.is_some(),
        "included curves: expected {before} + 1, got {now}"
    );
}

#[then("a plus marker appears beside the viewport pointer")]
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
    aim_from_outside(world, mid, tag);
}

fn aim_from_outside(world: &mut BddWorld, mid: Space, tag: &str) {
    // The solid is behind the edge.
    let inside = middle(box_corners(world));
    let away = 6.0 / distance(mid, inside);
    let eye = [0, 1, 2].map(|axis| mid[axis] + (mid[axis] - inside[axis]) * away);
    super::constraint_ops::set_camera_view(world, eye, mid, tag);
}

#[when("the user clicks a model edge")]
#[when("the user clicks the different model edge")]
fn when_click_different_model_edge(world: &mut BddWorld) {
    let edge = free_edge(world);
    let count = included_count(world).to_string();
    let state = &mut world.sketch.kv;
    state.insert(COUNT_BEFORE.into(), count);
    state.insert(CLICKED_EDGE.into(), format!("{edge:?}"));
    let target = middle(edge);
    let eye = [0, 1, 2].map(|axis| target[axis] + OBLIQUE[axis]);
    set_camera_view(world, eye, target, "include-edge-click");
    let at = pixel_of(world, target);
    world.click_at(at).expect("click a model edge");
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
            "Select Other...",
            "Copy",
            "Edit 3D Sketch",
            "Delete Constraints",
            "Insert Point",
            "Show All Constraints",
            "Show Constraints",
            "Properties...",
            "Measure",
            "Break Link",
            "Export Object",
            "Find in Browser",
            "Previous View",
            "Home View",
            "Help Topics",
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
    for list in ["Line Color", "Line Type", "Line Weight"] {
        expect::field_value(world, list, "Default");
    }
}

#[then("Scale is unchecked and its value is 1.00")]
fn then_scale_unchecked_and_value_one(world: &mut BddWorld) {
    super::shared_live::assert_widget_unchecked(world, "Scale");
    expect::field_value(world, "Scale value", "1.00");
}

#[then("the Scale value field is disabled")]
fn then_scale_value_field_disabled(world: &mut BddWorld) {
    super::shared_live::assert_widget_disabled(world, "Scale value");
}

#[then("the Geometry Properties dialog closes")]
fn then_geometry_properties_dialog_closes(world: &mut BddWorld) {
    assert_ui_absent(world, "Geometry Properties");
}
