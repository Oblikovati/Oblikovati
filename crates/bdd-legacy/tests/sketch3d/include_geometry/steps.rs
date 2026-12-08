// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Include Geometry (`sketch3d/include-geometry`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;

const GEOMETRY_PROPERTIES_TITLE: &str = "Geometry Properties";

#[given(
    "a disposable copy of the native fixture \"fixtures/cad/body-properties-start.opd\" containing a rectangular solid named Solid1 is open"
)]
fn disposable_body_properties_start_open(world: &mut ApplicationWorld) {
    let source = scenario_root().join("fixtures/cad/body-properties-start.opd");
    assert!(source.is_file(), "expected published fixture at {source:?}");
    let copy = world.scratch_folder().join("include-geometry-solid1.opd");
    fs::copy(&source, &copy).expect("copy body-properties-start.opd");
    world.open_fixture(&copy);
    world.pump(Vec::new());
    frame_solid_isometric(world);
    let browser = world.state().browser.expect("expected part model browser");
    assert!(
        browser
            .bodies
            .iter()
            .any(|b| b.name == "Solid1" && b.visible && b.faces > 0),
        "expected visible Solid1, saw {:?}",
        browser.bodies
    );
}

#[given("the user creates and finishes empty 3D Sketch1 and 3D Sketch2")]
fn create_and_finish_empty_sketch1_and_sketch2(world: &mut ApplicationWorld) {
    for expected in ["3D Sketch1", "3D Sketch2"] {
        dispatch_spatial(world, GuiSpatialSketchAction::Start);
        let sketch = active_spatial_sketch(world);
        assert_eq!(sketch.name(), Some(expected));
        assert!(sketch.points().is_empty() && sketch.included_curves().is_empty());
        dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    }
}

#[given("the user creates and enters 3D Sketch3")]
fn create_and_enter_3d_sketch3(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
}

#[given("the user uses Include Geometry to include one visible solid edge and ends the command")]
fn include_one_visible_solid_edge_and_end(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    click_ribbon_include_geometry(world);
    assert!(
        spatial_state(world).include_geometry.active,
        "expected Include Geometry active"
    );
    click_model_point(world, EDGE_1_MID_CM);
    assert_eq!(
        active_spatial_sketch(world).included_curves().len(),
        1,
        "expected 1 included curve in 3D Sketch3"
    );
    press_escape(world);
    assert!(
        !spatial_state(world).include_geometry.active,
        "expected Include Geometry ended after Escape"
    );
}

#[given("another visible solid edge remains available for inclusion")]
#[given("a different Solid1 edge remains available for inclusion")]
#[given("Solid1 has a visible model edge that is not included in 3D Sketch3")]
fn another_visible_solid_edge_available(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    let browser = world.state().browser.expect("expected model browser");
    assert!(
        browser
            .bodies
            .iter()
            .any(|b| b.name == "Solid1" && b.visible && b.faces > 0),
        "expected visible Solid1"
    );
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
    assert_eq!(sketch.included_curves().len(), 1);
}

#[given("3D Sketch3 contains an included model edge")]
fn sketch3_contains_included_model_edge(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
    assert!(
        !sketch.included_curves().is_empty(),
        "expected at least one included model edge in 3D Sketch3"
    );
}

#[when("the user hovers over Include Geometry in the 3D Sketch ribbon's Draw panel")]
fn hover_include_geometry_in_draw_panel(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("##application-ribbon", "IncludeGeometry")
        .center();
    let pixel = diagnostics::pointer_pixels(center);
    hover_pixel(world, pixel);
    hover_pixel(world, pixel);
}

#[then(
    "the help says the command copies model edges, 2D sketch geometry, and imported wireframe data into a 3D sketch"
)]
fn help_says_copies_model_edges_and_wireframe(world: &mut ApplicationWorld) {
    world.expect_text(
        "Copies model edges, 2D sketch geometry, and imported wireframe data into a 3D sketch.",
    );
}

#[then("the help says the copies are associative and may be used as paths for a 3D sweep")]
fn help_says_associative_and_sweep_paths(world: &mut ApplicationWorld) {
    world.expect_text("The copies are associative and may be used as paths for a 3D sweep.");
}

#[then("the help compares the command with Project Geometry in a 2D sketch")]
fn help_compares_with_project_geometry(world: &mut ApplicationWorld) {
    world.expect_text("Project Geometry in a 2D sketch");
}

#[when("the user clicks Include Geometry in the 3D Sketch ribbon's Draw panel")]
fn click_include_geometry_in_draw_panel(world: &mut ApplicationWorld) {
    click_ribbon_include_geometry(world);
    assert!(
        spatial_state(world).include_geometry.active,
        "expected Include Geometry active after clicking ribbon button"
    );
}

#[then("the status prompts \"Select edge or sketch geometry to include\"")]
fn status_prompts_select_edge_or_sketch_geometry(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).status_prompt.as_deref(),
        Some("Select edge or sketch geometry to include")
    );
    world.expect_text("Select edge or sketch geometry to include");
}

#[then("a plus marker appears beside the viewport pointer")]
fn plus_marker_appears_beside_pointer(world: &mut ApplicationWorld) {
    let st = spatial_state(world).include_geometry;
    assert!(
        st.active && st.plus_marker,
        "expected plus marker active beside viewport pointer, saw {st:?}"
    );
    world.expect_text("+");
}

#[when("the user clicks a model edge")]
#[when("the user clicks the different model edge")]
fn click_different_model_edge(world: &mut ApplicationWorld) {
    click_model_point(world, EDGE_2_MID_CM);
}

#[then("the edge is highlighted green")]
fn edge_is_highlighted_green(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).include_geometry.edge_highlighted,
        "expected included model edge to be highlighted green"
    );
}

#[then("the command remains ready to include more geometry")]
#[then("Include Geometry remains ready to include more geometry")]
fn command_remains_ready_for_more(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(
        st.include_geometry.active,
        "expected Include Geometry to remain active"
    );
    assert_eq!(
        st.status_prompt.as_deref(),
        Some("Select edge or sketch geometry to include")
    );
}

#[then("no separate Include Geometry feature row appears under 3D Sketch3")]
fn no_separate_include_geometry_browser_row(world: &mut ApplicationWorld) {
    let model_text = world.window_text("Model");
    assert!(
        !model_text.contains("Include Geometry"),
        "expected no separate Include Geometry row in Model browser, saw {model_text:?}"
    );
}

#[then("the included edge remains visible as a curve in 3D Sketch3")]
fn included_edge_remains_visible_as_curve(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch3"));
    assert!(sketch.visible(), "expected 3D Sketch3 visible");
    assert!(
        sketch.included_curves().len() >= 2,
        "expected newly included edge curve in 3D Sketch3, saw {} curves",
        sketch.included_curves().len()
    );
}

#[when("the user right-clicks the included curve in the viewport")]
fn right_click_included_curve_in_viewport(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    right_click_model_point(world, EDGE_1_MID_CM);
}

#[then("the marking menu offers Delete, Undo, Construction, and Finish 3D Sketch")]
fn marking_menu_offers_expected_actions(world: &mut ApplicationWorld) {
    for label in ["Delete", "Undo", "Construction", "Finish 3D Sketch"] {
        world.expect_text(label);
    }
}

#[then(
    "the context menu offers Repeat Include Geometry, Select Other..., Copy, Edit 3D Sketch, Delete Constraints, Insert Point, Show All Constraints, Show Constraints, Properties..., Measure, Break Link, Export Object, Find in Browser, Previous View, Home View, and Help Topics"
)]
fn context_menu_offers_all_expected_actions(world: &mut ApplicationWorld) {
    for label in [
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
    ] {
        world.expect_text(label);
    }
}

#[then("the context menu offers Repeat Include Geometry")]
fn context_menu_offers_repeat_include_geometry(world: &mut ApplicationWorld) {
    world.expect_text("Repeat Include Geometry");
}

#[then("the context menu offers Break Link and Properties")]
fn context_menu_offers_break_link_and_properties(world: &mut ApplicationWorld) {
    world.expect_text("Break Link");
    world.expect_text("Properties...");
}

#[when("the user clicks \"Properties...\"")]
fn click_properties_ellipsis(world: &mut ApplicationWorld) {
    let run = world.run("Properties...").clone();
    wayland_click(world, diagnostics::pointer_pixels(run.center()));
    world.pump(Vec::new());
}

#[then("a Geometry Properties dialog opens")]
fn geometry_properties_dialog_opens(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(GEOMETRY_PROPERTIES_TITLE).is_some(),
        "expected Geometry Properties dialog to open"
    );
    world.expect_text(GEOMETRY_PROPERTIES_TITLE);
}

#[then("Line Color, Line Type, and Line Weight are set to Default")]
fn line_color_type_weight_default(world: &mut ApplicationWorld) {
    let text = world.window_text(GEOMETRY_PROPERTIES_TITLE);
    for label in ["Line Color", "Line Type", "Line Weight", "Default"] {
        assert!(
            text.contains(&world::squeezed(label)),
            "expected {label:?} in Geometry Properties, saw {text:?}"
        );
    }
    let default_count = text.matches("Default").count();
    assert!(
        default_count >= 3,
        "expected Default for Line Color, Line Type, and Line Weight, saw {default_count} in {text:?}"
    );
}

#[then("Scale is unchecked and its value is 1.00")]
fn scale_unchecked_and_value_one(world: &mut ApplicationWorld) {
    assert!(
        !world.checked("Scale"),
        "expected Scale checkbox to be unchecked"
    );
    let text = world.window_text(GEOMETRY_PROPERTIES_TITLE);
    assert!(
        text.contains("1.00"),
        "expected Scale value 1.00 in Geometry Properties, saw {text:?}"
    );
}

#[then("the Scale value field is disabled")]
fn scale_value_field_disabled(world: &mut ApplicationWorld) {
    let scale_run = world.run_in_window(GEOMETRY_PROPERTIES_TITLE, "1.00");
    assert!(
        scale_run.alpha < u8::MAX,
        "expected Scale value field 1.00 to be disabled, saw alpha={}",
        scale_run.alpha
    );
}

#[then("OK and Cancel are enabled while Apply is disabled")]
fn ok_and_cancel_enabled_apply_disabled(world: &mut ApplicationWorld) {
    assert_eq!(
        world.run_in_window(GEOMETRY_PROPERTIES_TITLE, "OK").alpha,
        u8::MAX,
        "expected OK enabled"
    );
    assert_eq!(
        world
            .run_in_window(GEOMETRY_PROPERTIES_TITLE, "Cancel")
            .alpha,
        u8::MAX,
        "expected Cancel enabled"
    );
    assert!(
        world
            .run_in_window(GEOMETRY_PROPERTIES_TITLE, "Apply")
            .alpha
            < u8::MAX,
        "expected Apply disabled"
    );
}

#[then("the Geometry Properties dialog closes")]
fn geometry_properties_dialog_closes(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(GEOMETRY_PROPERTIES_TITLE).is_none(),
        "expected Geometry Properties dialog to close"
    );
}

#[then("the included curve remains visible")]
fn included_curve_remains_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.visible(), "expected 3D Sketch3 visible");
    assert!(
        !sketch.included_curves().is_empty(),
        "expected included curve to remain visible in 3D Sketch3"
    );
}
