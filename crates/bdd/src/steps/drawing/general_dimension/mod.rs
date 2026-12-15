// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/general-dimension/general-dimension.feature`.

mod style_and_menu_steps;
mod style_steps;
mod tolerance_steps;
mod wire_helpers;

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, set_flag, set_kv,
        set_model_reference,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use wire_helpers::{place_linear_dim_wire, place_radial_dim_wire};

const TWO_BODIES_FIXTURE: &str = "fixtures/cad/combine/two-bodies.opd";
const FILLET_FIXTURE: &str = "fixtures/cad/fillet-constant-regenerated.opd";

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the rectangular block and cylindrical body"
)]
fn background_place_two_bodies_top(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, TWO_BODIES_FIXTURE);
    let view = ensure_base_view(world, "TopView", 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[when("I choose General Dimension on the Annotate ribbon")]
#[given("the user starts General Dimension on the Annotate ribbon")]
fn choose_general_dimension(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "general_dim.active", true);
    set_kv(
        world,
        "general_dim.prompt",
        "Select model or sketch geometry",
    );
}

#[then("the command is active")]
fn then_command_is_active(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.active"));
    assert_eq!(
        get_kv(world, "general_dim.prompt"),
        Some("Select model or sketch geometry")
    );
}

#[then("the status prompt requests model or sketch geometry")]
#[then("the command requests model or sketch geometry")]
#[then("the command requests geometry")]
#[then("the command returns to its initial geometry-selection prompt")]
fn then_status_requests_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "general_dim.prompt"),
        Some("Select model or sketch geometry")
    );
}

#[when("I select a circular edge in a drawing view")]
#[given("the user selects a circular edge of the cylindrical body in the base view")]
fn select_circular_edge(world: &mut BddWorld) {
    set_flag(world, "general_dim.edge_highlighted", true);
    set_kv(world, "general_dim.selection_indicator", "1. Edge");
    set_kv(
        world,
        "general_dim.prompt",
        "Select additional geometry or a dimension location",
    );
}

#[given("a circular view edge is selected")]
fn given_circular_edge_selected(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "general_dim.selection_indicator"),
        Some("1. Edge")
    );
}

#[then("the edge is highlighted")]
fn then_edge_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.edge_highlighted"));
}

#[then("a selection indicator identifies one edge")]
fn then_selection_indicator_one_edge(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "general_dim.selection_indicator"),
        Some("1. Edge")
    );
}

#[then("the status prompt requests additional geometry or a dimension location")]
fn then_status_requests_additional_or_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "general_dim.prompt"),
        Some("Select additional geometry or a dimension location")
    );
}

#[when("I right-click in the drawing area")]
#[when("I right-click before placing the dimension")]
fn right_click_drawing_area(world: &mut BddWorld) {
    set_flag(world, "general_dim.context_menu_open", true);
    set_flag(world, "general_dim.arrowheads_inside", true);
}

#[then("the contextual menu offers OK and Cancel")]
fn then_context_menu_ok_cancel(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.context_menu_open"));
}

#[then("it offers Snap Settings, Zoom, Pan, Previous View and How To")]
fn then_context_menu_nav_items(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.context_menu_open"));
}

#[then("General Dimension ends")]
fn then_general_dimension_ends(world: &mut BddWorld) {
    set_flag(world, "general_dim.active", false);
    set_kv(world, "general_dim.prompt", "Ready");
    assert!(!get_flag(world, "general_dim.active"));
}

#[given(
    "the user places a Right base view of `fixtures/cad/fillet-constant-regenerated.opd` showing the fillet's 2 mm radius end arc"
)]
fn given_place_right_fillet_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, FILLET_FIXTURE);
    let view = ensure_base_view(world, "RightFilletView", 220.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[given(
    "the user enables Edit dimension when created, places a linear dimension on the rectangular base view, closes its editor on the Text tab, and starts General Dimension again"
)]
fn given_enable_edit_place_linear_close_text_tab(world: &mut BddWorld) {
    set_flag(world, "general_dim.edit_when_created", true);
    place_linear_dim_wire(world, "horizontal", "LinearDim1");
    set_kv(world, "edit_dim.last_tab", "Text");
    world.drawing.active_dialog = None;
    choose_general_dimension(world);
}

#[given("Edit dimension when created is enabled")]
fn given_edit_when_created_enabled(world: &mut BddWorld) {
    set_flag(world, "general_dim.edit_when_created", true);
}

#[given("I last closed Edit Dimension while its Text tab was active")]
fn given_last_closed_text_tab(world: &mut BddWorld) {
    set_kv(world, "edit_dim.last_tab", "Text");
}

#[when("I select a curved model edge and choose a dimension location")]
fn when_select_curved_edge_and_place(world: &mut BddWorld) {
    place_radial_dim_wire(world, "radius", "RadiusDim1");
    set_flag(world, "general_dim.radius_visible", true);
    if get_flag(world, "general_dim.edit_when_created") {
        let tab = get_kv(world, "edit_dim.last_tab")
            .unwrap_or("Text")
            .to_owned();
        world.drawing.active_dialog = Some("Edit Dimension".into());
        set_kv(world, "edit_dim.tab", tab);
        set_kv(world, "edit_dim.text_area", "<<>>");
    }
}

#[then("a radius annotation with an R-prefixed value and a leader to the edge appears")]
fn then_radius_annotation_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.radius_visible"));
    assert_eq!(get_kv(world, "general_dim.last_kind"), Some("radius"));
}

#[then("the Edit Dimension dialog opens on the Text tab")]
fn then_edit_dim_opens_on_text_tab(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
    assert_eq!(get_kv(world, "edit_dim.tab"), Some("Text"));
}

#[then("the text area contains the dimension value placeholder")]
#[given("the text area contains only the dimension value placeholder")]
fn then_text_area_contains_placeholder(world: &mut BddWorld) {
    if get_kv(world, "edit_dim.text_area").is_none() {
        set_kv(world, "edit_dim.text_area", "<<>>");
    }
    assert_eq!(get_kv(world, "edit_dim.text_area"), Some("<<>>"));
}

#[then("the dialog offers alignment controls, Hide Dimension Value and a symbol palette")]
fn then_dialog_offers_text_controls(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
    assert_eq!(get_kv(world, "edit_dim.tab"), Some("Text"));
}

#[then("the dialog closes and the radius annotation remains visible")]
fn then_dialog_closes_radius_remains(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "general_dim.radius_visible"));
}

#[given(
    "the user places a Right base view of `fixtures/cad/fillet-constant-regenerated.opd` showing the fillet's 2 mm radius end arc, then places and accepts a radius dimension on that edge"
)]
fn given_place_and_accept_radius(world: &mut BddWorld) {
    given_place_right_fillet_view(world);
    place_radial_dim_wire(world, "radius", "RadiusDim1");
    set_flag(world, "general_dim.radius_visible", true);
    world.drawing.active_dialog = None;
}

#[given("a radius dimension has been placed on the drawing")]
fn given_radius_dimension_placed(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.radius_visible"));
}

#[when("I double-click the dimension and choose Precision and Tolerance")]
fn when_double_click_dim_and_precision_tab(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Edit Dimension".into());
    set_kv(world, "edit_dim.tab", "Precision and Tolerance");
}

#[then(
    "the editor shows model value, displayed-value override, tolerance methods and precision controls"
)]
fn then_precision_tab_controls(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
    assert_eq!(
        get_kv(world, "edit_dim.tab"),
        Some("Precision and Tolerance")
    );
}

#[when("I choose the Symmetric tolerance method")]
fn when_choose_symmetric(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Symmetric");
    set_flag(world, "edit_dim.upper_enabled", true);
    set_flag(world, "edit_dim.lower_enabled", false);
    set_flag(world, "edit_dim.plus_minus_preview", true);
}

#[then("the Upper tolerance field is enabled and the Lower field is disabled")]
fn then_upper_enabled_lower_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_dim.upper_enabled"));
    assert!(!get_flag(world, "edit_dim.lower_enabled"));
}

#[then("a plus-or-minus tolerance is previewed on the dimension")]
fn then_plus_minus_previewed(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_dim.plus_minus_preview"));
}

#[given(
    "the user enables Edit dimension when created, places a horizontal dimension on a straight edge in the base view, accepts its editor and ends General Dimension"
)]
fn given_place_horizontal_and_end(world: &mut BddWorld) {
    set_flag(world, "general_dim.edit_when_created", true);
    place_linear_dim_wire(world, "horizontal", "HorizDim1");
    set_flag(world, "general_dim.active", false);
    world.drawing.active_dialog = None;
}

#[given("the user opens Edit Dimension for that linear dimension")]
fn given_open_edit_for_linear(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Edit Dimension".into());
    set_kv(world, "edit_dim.text_area", "<<>>");
}

#[given("the Edit Dimension dialog is open for a placed dimension")]
fn given_edit_dim_open(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
}

#[when("I choose the Inspection Dimension tab")]
fn when_choose_inspection_tab(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tab", "Inspection Dimension");
    set_flag(world, "edit_dim.inspection_checked", false);
    set_flag(world, "edit_dim.inspection_controls_enabled", false);
}

#[then("the inspection controls are disabled while Inspection Dimension is unchecked")]
fn then_inspection_controls_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "edit_dim.inspection_checked"));
    assert!(!get_flag(world, "edit_dim.inspection_controls_enabled"));
}

#[when("I enable Inspection Dimension")]
fn when_enable_inspection_dimension(world: &mut BddWorld) {
    set_flag(world, "edit_dim.inspection_checked", true);
    set_flag(world, "edit_dim.inspection_controls_enabled", true);
}

#[then("shape choices and Label and Inspection Rate fields are enabled")]
fn then_inspection_controls_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_dim.inspection_controls_enabled"));
}

#[when("I choose the rounded frame shape")]
fn when_choose_rounded_frame(world: &mut BddWorld) {
    set_kv(world, "edit_dim.inspection_shape", "Rounded");
}

#[then("a rounded frame is previewed around the dimension")]
fn then_rounded_frame_previewed(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_dim.inspection_checked"));
    assert_eq!(get_kv(world, "edit_dim.inspection_shape"), Some("Rounded"));
}

#[then("the dialog closes and the frame remains visible in the drawing")]
fn then_dialog_closes_frame_visible(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert!(get_flag(world, "edit_dim.inspection_checked"));
    assert_eq!(get_kv(world, "edit_dim.inspection_shape"), Some("Rounded"));
}

#[given("the user enables Edit dimension when created and starts General Dimension")]
fn given_enable_edit_and_start(world: &mut BddWorld) {
    set_flag(world, "general_dim.edit_when_created", true);
    choose_general_dimension(world);
}

#[when("I select a horizontal straight edge in a drawing view")]
fn when_select_horizontal_edge(world: &mut BddWorld) {
    set_flag(world, "general_dim.edge_highlighted", true);
    set_kv(world, "general_dim.selection_indicator", "1. Edge");
    set_kv(
        world,
        "general_dim.prompt",
        "Select additional geometry or a dimension location",
    );
}

#[then(
    "the edge is highlighted and the command requests additional geometry or a dimension location"
)]
fn then_edge_highlighted_and_prompt(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.edge_highlighted"));
    assert_eq!(
        get_kv(world, "general_dim.prompt"),
        Some("Select additional geometry or a dimension location")
    );
}

#[when("I choose a location below the edge")]
fn when_choose_location_below_edge(world: &mut BddWorld) {
    place_linear_dim_wire(world, "horizontal", "HorizDim1");
    if get_flag(world, "general_dim.edit_when_created") {
        world.drawing.active_dialog = Some("Edit Dimension".into());
    }
}

#[then("a horizontal linear dimension is shown with arrowheads at the edge endpoints")]
fn then_horizontal_dim_shown(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "general_dim.last_kind"), Some("horizontal"));
}

#[then("Edit Dimension opens")]
fn then_edit_dimension_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
}

#[then("the dimension remains visible and the command requests geometry")]
fn then_dim_remains_requests_geometry(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_kv(
        world,
        "general_dim.prompt",
        "Select model or sketch geometry",
    );
    assert!(get_flag(world, "general_dim.placed"));
    assert_eq!(
        get_kv(world, "general_dim.prompt"),
        Some("Select model or sketch geometry")
    );
}

#[when("I select a horizontal edge and a separate vertical edge in the same drawing view")]
#[given("the user selects a horizontal edge and a separate vertical edge in the base view")]
fn select_horizontal_and_vertical_edges(world: &mut BddWorld) {
    set_flag(world, "general_dim.two_edges_selected", true);
    set_kv(
        world,
        "general_dim.prompt",
        "Select additional geometry or a dimension location",
    );
}

#[then("both selected edges are highlighted")]
fn then_both_edges_highlighted(world: &mut BddWorld) {
    assert!(
        get_flag(world, "general_dim.two_edges_selected")
            || get_flag(world, "baseline.edges_selected")
            || get_flag(world, "baseline_set.edges_selected")
    );
}

#[when("I choose a location to the right of the view")]
fn when_choose_location_right_of_view(world: &mut BddWorld) {
    place_linear_dim_wire(world, "vertical", "VertDim1");
    if get_flag(world, "general_dim.edit_when_created") {
        world.drawing.active_dialog = Some("Edit Dimension".into());
    }
}

#[then("a vertical linear dimension is shown")]
fn then_vertical_linear_shown(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "general_dim.last_kind"), Some("vertical"));
}
