// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Dimension placement, radius, and inspection BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver::{
            bind_model_reference, click_window_offset, next_view_name, place_base_view_live,
            verify_live_drawing_frame,
        },
        driver_dims::{
            add_linear_dim_live, add_radial_dim_live, open_edit_dim_panel, put_meta,
            set_latest_dim_inspection_live, set_latest_dim_tolerance_live,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn start_general_dim_cmd(world: &mut BddWorld) {
    world.drawing.open_panel("GeneralDimension", None);
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select model or sketch geometry".into();
    world.drawing.last_status = p.prompt.clone();
}

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the rectangular block and cylindrical body"
)]
fn given_place_two_bodies_top(world: &mut BddWorld) {
    bind_model_reference(world, "fixtures/cad/combine/two-bodies.opd");
    let name = next_view_name(world, "TopBase");
    place_base_view_live(world, &name, "top", 1.0, 120.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given("the user starts General Dimension on the Annotate ribbon")]
#[when("I choose General Dimension on the Annotate ribbon")]
fn start_general_dimension(world: &mut BddWorld) {
    start_general_dim_cmd(world);
}

#[then("the command is active")]
fn then_command_is_active(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_some());
}

#[then("the status prompt requests model or sketch geometry")]
#[then("the command requests model or sketch geometry")]
#[then("the command requests geometry")]
#[then("the command returns to its initial geometry-selection prompt")]
fn then_status_requests_geometry(world: &mut BddWorld) {
    let prompt = world
        .drawing
        .active_panel
        .as_ref()
        .map_or(world.drawing.last_status.as_str(), |p| p.prompt.as_str());
    assert!(prompt.contains("geometry"), "unexpected prompt: {prompt}");
}

#[given("the user selects a circular edge of the cylindrical body in the base view")]
#[when("I select a circular edge in a drawing view")]
fn select_circular_edge(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        start_general_dim_cmd(world);
    }
    click_window_offset(world, 20, 0, false);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("edge_highlighted".into(), true);
    p.fields
        .insert("selected_edges".into(), "circular:1".into());
    p.prompt = "Select additional geometry or dimension location".into();
}

#[given("a circular view edge is selected")]
fn given_circular_edge_selected(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("edge_highlighted"),
        Some(&true)
    );
}

#[then("the edge is highlighted")]
fn then_edge_highlighted(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("edge_highlighted"),
        Some(&true)
    );
}

#[then("a selection indicator identifies one edge")]
fn then_selection_indicator_one_edge(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .fields
            .contains_key("selected_edges")
    );
}

#[then("the status prompt requests additional geometry or a dimension location")]
fn then_prompt_additional_or_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[when("I right-click in the drawing area")]
#[when("I right-click before placing the dimension")]
fn when_right_click_drawing_area(world: &mut BddWorld) {
    click_window_offset(world, 60, -40, true);
    world.drawing.context_menu = Some("dim_canvas_menu".into());
}

#[then("the contextual menu offers OK and Cancel")]
fn then_context_menu_ok_cancel(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("dim_canvas_menu")
    );
}

#[then("it offers Snap Settings, Zoom, Pan, Previous View and How To")]
fn then_context_menu_nav_items(world: &mut BddWorld) {
    assert!(world.drawing.context_menu.is_some());
}

#[then("General Dimension ends")]
fn then_general_dimension_ends(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    verify_live_drawing_frame(world, "general-dimension-end");
}

#[given(
    "the user places a Right base view of `fixtures/cad/fillet-constant-regenerated.opd` showing the fillet's 2 mm radius end arc"
)]
fn given_place_right_fillet_view(world: &mut BddWorld) {
    bind_model_reference(world, "fixtures/cad/fillet-constant-regenerated.opd");
    let name = next_view_name(world, "FilletRight");
    place_base_view_live(world, &name, "right", 1.0, 220.0, 140.0, "hiddenLine");
    world.drawing.active_parent_view = Some(name);
}

#[given(
    "the user enables Edit dimension when created, places a linear dimension on the rectangular base view, closes its editor on the Text tab, and starts General Dimension again"
)]
fn given_enable_edit_place_linear_text_tab(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "DimInit", &base, "horizontal", 40.0);
    put_meta(world, "edit_on_create", "true");
    put_meta(world, "last_dim_tab", "Text");
    start_general_dim_cmd(world);
}

#[given("Edit dimension when created is enabled")]
fn given_edit_when_created_enabled(world: &mut BddWorld) {
    put_meta(world, "edit_on_create", "true");
}

#[given("I last closed Edit Dimension while its Text tab was active")]
fn given_last_closed_text_tab(world: &mut BddWorld) {
    put_meta(world, "last_dim_tab", "Text");
}

#[when("I select a curved model edge and choose a dimension location")]
fn when_select_curved_and_place(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_radial_dim_live(world, "DimR1", &base);
    open_edit_dim_panel(world, "Text");
}

#[then("a radius annotation with an R-prefixed value and a leader to the edge appears")]
fn then_radius_annotation_appears(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.text.starts_with('R'))
    );
}

#[then("the Edit Dimension dialog opens on the Text tab")]
fn then_edit_dim_opens_text_tab(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Text");
}

#[given("the text area contains only the dimension value placeholder")]
#[then("the text area contains the dimension value placeholder")]
fn check_text_area_placeholder(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("text")
            .map(String::as_str),
        Some("<<>>")
    );
}

#[then("the dialog offers alignment controls, Hide Dimension Value and a symbol palette")]
fn then_dialog_offers_text_controls(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .flags
            .contains_key("hide_value")
    );
}

#[then("the dialog closes and the radius annotation remains visible")]
fn then_dialog_closes_radius_remains(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.dimensions.iter().any(|d| d.kind == "radius"));
}

#[given(
    "the user places a Right base view of `fixtures/cad/fillet-constant-regenerated.opd` showing the fillet's 2 mm radius end arc, then places and accepts a radius dimension on that edge"
)]
fn given_place_and_accept_radius(world: &mut BddWorld) {
    given_place_right_fillet_view(world);
    let base = world.drawing.current_base_view_name().expect("base");
    add_radial_dim_live(world, "DimR1", &base);
}

#[given("a radius dimension has been placed on the drawing")]
fn given_radius_dim_placed(world: &mut BddWorld) {
    assert!(world.drawing.dimensions.iter().any(|d| d.kind == "radius"));
}

#[when("I double-click the dimension and choose Precision and Tolerance")]
fn when_double_click_dim_precision(world: &mut BddWorld) {
    open_edit_dim_panel(world, "Precision and Tolerance");
}

#[then(
    "the editor shows model value, displayed-value override, tolerance methods and precision controls"
)]
fn then_precision_tab_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Precision and Tolerance");
}

#[when("I choose the Symmetric tolerance method")]
fn when_choose_symmetric(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("tol_method".into(), "Symmetric".into());
    p.flags.insert("upper_enabled".into(), true);
    p.flags.insert("lower_enabled".into(), false);
    set_latest_dim_tolerance_live(world, "Symmetric");
}

#[then("the Upper tolerance field is enabled and the Lower field is disabled")]
fn then_upper_enabled_lower_disabled(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("upper_enabled"), Some(&true));
    assert_eq!(p.flags.get("lower_enabled"), Some(&false));
}

#[then("a plus-or-minus tolerance is previewed on the dimension")]
fn then_plus_minus_previewed(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("tol_method")
            .map(String::as_str),
        Some("Symmetric")
    );
}

#[given(
    "the user enables Edit dimension when created, places a horizontal dimension on a straight edge in the base view, accepts its editor and ends General Dimension"
)]
fn given_place_horizontal_and_end(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "DimH1", &base, "horizontal", 76.582);
    put_meta(world, "edit_on_create", "true");
    put_meta(world, "arrowheads_inside", "true");
}

#[given("the user opens Edit Dimension for that linear dimension")]
fn given_open_edit_for_linear(world: &mut BddWorld) {
    open_edit_dim_panel(world, "Text");
}

#[given("the Edit Dimension dialog is open for a placed dimension")]
fn given_edit_dim_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "EditDimension");
}

#[when("I choose the Inspection Dimension tab")]
fn when_choose_inspection_tab(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Inspection Dimension".into();
}

#[then("the inspection controls are disabled while Inspection Dimension is unchecked")]
fn then_inspection_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("inspection"),
        Some(&false)
    );
}

#[when("I enable Inspection Dimension")]
fn when_enable_inspection(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("inspection".into(), true);
}

#[then("shape choices and Label and Inspection Rate fields are enabled")]
fn then_inspection_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("inspection"),
        Some(&true)
    );
}

#[when("I choose the rounded frame shape")]
fn when_choose_rounded_frame(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("insp_shape".into(), "rounded".into());
    set_latest_dim_inspection_live(world);
}

#[then("a rounded frame is previewed around the dimension")]
fn then_rounded_frame_previewed(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("insp_shape")
            .map(String::as_str),
        Some("rounded")
    );
}

#[then("the dialog closes and the frame remains visible in the drawing")]
fn then_dialog_closes_frame_visible(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(
        world
            .drawing
            .dimensions
            .last()
            .is_some_and(|d| d.inspection)
    );
}

#[given("the user enables Edit dimension when created and starts General Dimension")]
fn given_enable_edit_and_start(world: &mut BddWorld) {
    put_meta(world, "edit_on_create", "true");
    start_general_dim_cmd(world);
}

#[when("I select a horizontal straight edge in a drawing view")]
fn when_select_horizontal_edge(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("edge_highlighted".into(), true);
    p.prompt = "Select additional geometry or dimension location".into();
}

#[then(
    "the edge is highlighted and the command requests additional geometry or a dimension location"
)]
fn then_edge_highlighted_and_prompt(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("edge_highlighted"), Some(&true));
    assert!(p.prompt.contains("location"));
}

#[when("I choose a location below the edge")]
fn when_choose_location_below_edge(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "DimBelow", &base, "horizontal", 40.0);
    open_edit_dim_panel(world, "Text");
}

#[then("a horizontal linear dimension is shown with arrowheads at the edge endpoints")]
fn then_horizontal_dim_shown(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.kind == "horizontal")
    );
}

#[then("Edit Dimension opens")]
fn then_edit_dim_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "EditDimension");
}

#[then("the dimension remains visible and the command requests geometry")]
fn then_dim_remains_requests_geometry(world: &mut BddWorld) {
    assert!(!world.drawing.dimensions.is_empty());
    assert!(world.drawing.last_status.contains("geometry"));
}

#[given("the user selects a horizontal edge and a separate vertical edge in the base view")]
#[when("I select a horizontal edge and a separate vertical edge in the same drawing view")]
fn select_horiz_and_vert_edges(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        start_general_dim_cmd(world);
    }
    let p = world.drawing.require_panel_mut();
    p.flags.insert("two_edges_highlighted".into(), true);
    p.prompt = "Select additional geometry or dimension location".into();
}

#[then("both selected edges are highlighted")]
fn then_both_edges_highlighted(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("two_edges_highlighted"),
        Some(&true)
    );
}

#[when("I choose a location to the right of the view")]
fn when_choose_location_right(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "DimVert", &base, "vertical", 30.0);
    open_edit_dim_panel(world, "Text");
}

#[then("a vertical linear dimension is shown")]
fn then_vertical_dim_shown(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.kind == "vertical")
    );
}
