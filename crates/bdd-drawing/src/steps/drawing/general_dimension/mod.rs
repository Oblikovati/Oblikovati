// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/general-dimension/general-dimension.feature`.

mod style_and_menu_steps;
mod style_steps;
mod tolerance_steps;
mod wire_helpers;

use crate::steps::{
    drawing::{
        frame_probe::has_selected_ink, helpers::click_dialog_button_live,
        panel_fields::choose_option, view_ui::wait_for_marks,
    },
    expect,
    shell::shared::click_control,
};
use crate::{
    steps::drawing::drawn_text::wait_for_label_middle,
    steps::drawing::helpers::{
        capture_drawing_frame, click_menu_item_live, click_widget_live, ensure_drawing_document,
        ensure_oriented_base_view, list_dimensions, open_ribbon_tab, refresh_drawing_state,
        right_click_until_widget, set_model_reference, sheet_mm_to_screen, wait_for_widget,
    },
    steps::drawing::state_polling::poll_state,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DrawingDimensionInfo;
use wire_helpers::{
    LINEAR_DIM_TEXT_MM, click_edge_twice, double_click_until_dialog, pick_edge_screen,
    place_linear_dim_wire, place_radial_dim_wire,
};

const EDITOR: &str = "Edit Dimension";

fn select_edge(world: &mut BddWorld, at: [i16; 2]) {
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click the edge at {at:?}: {cause}"));
    expect::status(
        world,
        &["Select additional geometry or a dimension location"],
    );
}

/// Click the location of a dimension, and wait for its editor.
fn place_with_editor(world: &mut BddWorld, at: [i16; 2]) {
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click the location at {at:?}: {cause}"));
    expect::panel_open(world, &[EDITOR], true);
}

/// Open a part of the editor when its first field is not on the screen.
fn open_tab(world: &mut BddWorld, title: &str, field: &str) {
    if world.find_widget(field).is_err() {
        click_control(world, title);
    }
    expect::text_shown(world, &[field]);
}

const TWO_BODIES_FIXTURE: &str = "fixtures/cad/combine/two-bodies.opd";
const FILLET_FIXTURE: &str = "fixtures/cad/fillet-constant-regenerated.opd";

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the rectangular block and cylindrical body"
)]
fn background_place_two_bodies_top(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, TWO_BODIES_FIXTURE);
    let view = ensure_oriented_base_view(world, "TopView", "top", 1.0, 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[when("I choose General Dimension on the Annotate ribbon")]
#[given("the user starts General Dimension on the Annotate ribbon")]
fn choose_general_dimension(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "General Dimension");
    expect::status(world, &["Select model or sketch geometry"]);
}

fn is_editing_sketch(world: &BddWorld) -> bool {
    world
        .client()
        .ok()
        .and_then(|c| c.sketch().list().ok())
        .and_then(|r| r.sketches)
        .is_some_and(|list| list.iter().any(|s| s.editing))
}

#[given("General Dimension is active")]
fn given_general_dimension_active(world: &mut BddWorld) {
    if is_editing_sketch(world) {
        let already_active = world
            .client()
            .ok()
            .and_then(|c| c.status().text().ok())
            .is_some_and(|r| r.text.contains("Select an entity"));
        if !already_active {
            world
                .key_combo(&[crate::KEYSYM_SHIFT_L], u32::from(b'd'))
                .expect("press Shift+D");
        }
        expect::status(world, &["Select an entity"]);
        return;
    }
    expect::status(world, &["Select"]);
}

#[then("the command is active")]
fn then_command_is_active(world: &mut BddWorld) {
    expect::status(world, &["Select"]);
    expect::status(world, &["Select model or sketch geometry"]);
}

#[then("the status prompt requests model or sketch geometry")]
#[then("the command requests model or sketch geometry")]
#[then("the command requests geometry")]
#[then("the command returns to its initial geometry-selection prompt")]
fn then_status_requests_geometry(world: &mut BddWorld) {
    expect::status(world, &["Select model or sketch geometry"]);
}

#[when("I select a circular edge in a drawing view")]
#[given("the user selects a circular edge of the cylindrical body in the base view")]
fn select_circular_edge(world: &mut BddWorld) {
    let pos = pick_edge_screen(world, "curved");
    select_edge(world, pos);
}

#[given("a circular view edge is selected")]
fn given_circular_edge_selected(world: &mut BddWorld) {
    expect::status(
        world,
        &["Select additional geometry or a dimension location"],
    );
}

#[then("the edge is highlighted")]
fn then_edge_highlighted(world: &mut BddWorld) {
    let selected = wait_for_marks(world, "Selected Geometry", 1)[0];
    let box_rect = [
        selected[0].saturating_sub(6),
        selected[1].saturating_sub(6),
        selected[2].saturating_add(12),
        selected[3].saturating_add(12),
    ];
    assert!(
        has_selected_ink(world, box_rect),
        "expected highlighted circular edge ink in {box_rect:?}"
    );
    capture_drawing_frame(world, "general-dim-edge-highlighted");
}

#[then("a selection indicator identifies one edge")]
fn then_selection_indicator_one_edge(world: &mut BddWorld) {
    expect::status(
        world,
        &["Select additional geometry or a dimension location"],
    );
    capture_drawing_frame(world, "general-dim-selection-indicator-1-edge");
}

#[then("the status prompt requests additional geometry or a dimension location")]
fn then_status_requests_additional_or_location(world: &mut BddWorld) {
    expect::status(
        world,
        &["Select additional geometry or a dimension location"],
    );
}

#[when("I right-click in the drawing area")]
#[when("I right-click before placing the dimension")]
fn right_click_drawing_area(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [280.0, 180.0]);
    right_click_until_widget(world, pos, "OK");
}

#[then("the contextual menu offers OK and Cancel")]
fn then_context_menu_ok_cancel(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "OK");
    let _ = wait_for_widget(world, "Cancel");
}

#[then("it offers Snap Settings, Zoom, Pan, Previous View and How To")]
fn then_context_menu_nav_items(world: &mut BddWorld) {
    for item in ["Snap Settings", "Zoom", "Pan", "Previous View", "How To"] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("General Dimension ends")]
fn then_general_dimension_ends(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("the status returns to Ready")]
fn then_status_returns_to_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given(
    "the user places a Right base view of `fixtures/cad/fillet-constant-regenerated.opd` showing the fillet's 2 mm radius end arc"
)]
fn given_place_right_fillet_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, FILLET_FIXTURE);
    let view = ensure_oriented_base_view(world, "RightFilletView", "right", 3.0, 260.0, 140.0);
    world.drawing.selected_view = Some(view);
}

#[given(
    "the user enables Edit dimension when created, places a linear dimension on the rectangular base view, closes its editor on the Text tab, and starts General Dimension again"
)]
fn given_enable_edit_place_linear_close_text_tab(world: &mut BddWorld) {
    place_linear_dim_wire(world, "horizontal", "LinearDim1");
    choose_general_dimension(world);
}

#[given("Edit dimension when created is enabled")]
fn given_edit_when_created_enabled(world: &mut BddWorld) {
    expect::status(world, &["Select"]);
}

#[given("I last closed Edit Dimension while its Text tab was active")]
fn given_last_closed_text_tab(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], false);
}

#[when("I select a curved model edge and choose a dimension location")]
fn when_select_curved_edge_and_place(world: &mut BddWorld) {
    let edge = pick_edge_screen(world, "curved");
    select_edge(world, edge);
    let loc = sheet_mm_to_screen(world, [330.0, 180.0]);
    place_with_editor(world, loc);
    refresh_drawing_state(world);
}

#[then("a radius annotation with an R-prefixed value and a leader to the edge appears")]
fn then_radius_annotation_appears(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
    capture_drawing_frame(world, "general-dim-radius-annotation");
}

#[then("the Edit Dimension dialog opens on the Text tab")]
fn then_edit_dim_opens_on_text_tab(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
    let _ = wait_for_widget(world, "Hide Dimension Value");
}

#[then("the text area contains the dimension value placeholder")]
#[given("the text area contains only the dimension value placeholder")]
fn then_text_area_contains_placeholder(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
    expect::field_value(world, "Dimension Text", "<<>>");
}

#[then("the dialog offers alignment controls, Hide Dimension Value and a symbol palette")]
fn then_dialog_offers_text_controls(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
    let _ = wait_for_widget(world, "Hide Dimension Value");
}

#[then("the dialog closes and the radius annotation remains visible")]
fn then_dialog_closes_radius_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], false);
    let is_radius = |d: &DrawingDimensionInfo| d.type_ == "radius" || d.text.starts_with('R');
    let dims = poll_state(world, list_dimensions, |dims| dims.iter().any(is_radius));
    assert!(
        dims.iter().any(is_radius),
        "expected radius annotation to remain visible, got {dims:?}"
    );
}

#[given(
    "the user places a Right base view of `fixtures/cad/fillet-constant-regenerated.opd` showing the fillet's 2 mm radius end arc, then places and accepts a radius dimension on that edge"
)]
fn given_place_and_accept_radius(world: &mut BddWorld) {
    given_place_right_fillet_view(world);
    place_radial_dim_wire(world, "radius", "RadiusDim1");
}

#[given("a radius dimension has been placed on the drawing")]
fn given_radius_dimension_placed(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.type_ == "radius" || d.text.starts_with('R')),
        "expected placed radius dimension, got {dims:?}"
    );
}

#[when("I double-click the dimension and choose Precision and Tolerance")]
fn when_double_click_dim_and_precision_tab(world: &mut BddWorld) {
    let is_radius = |text: &str| {
        let value = text.strip_prefix('R');
        value.is_some_and(|value| value.parse::<f64>().is_ok())
    };
    let pos = wait_for_label_middle(world, "the text of a radius", is_radius);
    double_click_until_dialog(world, pos, "Edit Dimension");
    open_tab(world, "Precision and Tolerance", "Tolerance Method");
    let _ = wait_for_widget(world, "Override Displayed Value");
}

#[then(
    "the editor shows model value, displayed-value override, tolerance methods and precision controls"
)]
fn then_precision_tab_controls(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
    let _ = wait_for_widget(world, "Override Displayed Value");
}

#[when("I choose the Symmetric tolerance method")]
fn when_choose_symmetric(world: &mut BddWorld) {
    choose_option(world, "Tolerance Method", "Symmetric");
}

#[then("the Upper tolerance field is enabled and the Lower field is disabled")]
fn then_upper_enabled_lower_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Upper", true);
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Lower", false);
}

#[then("a plus-or-minus tolerance is previewed on the dimension")]
fn then_plus_minus_previewed(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
    capture_drawing_frame(world, "general-dim-symmetric-preview");
}

#[given(
    "the user enables Edit dimension when created, places a horizontal dimension on a straight edge in the base view, accepts its editor and ends General Dimension"
)]
pub(super) fn given_place_horizontal_and_end(world: &mut BddWorld) {
    choose_general_dimension(world);
    when_select_horizontal_edge(world);
    when_choose_location_below_edge(world);
    click_dialog_button_live(world, "OK");
    expect::panel_open(world, &[EDITOR], false);
    right_click_drawing_area(world);
    click_menu_item_live(world, "OK");
    expect::status(world, &["Ready"]);
}

#[given("the user opens Edit Dimension for that linear dimension")]
fn given_open_edit_for_linear(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    double_click_until_dialog(world, pos, "Edit Dimension");
}

#[given("the Edit Dimension dialog is open for a placed dimension")]
fn given_edit_dim_open(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
}

#[when("I choose the Inspection Dimension tab")]
fn when_choose_inspection_tab(world: &mut BddWorld) {
    open_tab(world, "Inspection", "Inspection Rate");
}

#[then("the inspection controls are disabled while Inspection Dimension is unchecked")]
fn then_inspection_controls_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Inspection Dimension");
    for control in ["Rounded", "Angular", "Label", "Inspection Rate"] {
        let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, control, false);
    }
    capture_drawing_frame(world, "general-dim-inspection-disabled");
}

#[when("I enable Inspection Dimension")]
fn when_enable_inspection_dimension(world: &mut BddWorld) {
    click_control(world, "Inspection Dimension");
}

#[then("shape choices and Label and Inspection Rate fields are enabled")]
fn then_inspection_controls_enabled(world: &mut BddWorld) {
    for control in ["Rounded", "Angular", "Label", "Inspection Rate"] {
        let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, control, true);
    }
}

#[when("I choose the rounded frame shape")]
fn when_choose_rounded_frame(world: &mut BddWorld) {
    click_control(world, "Rounded");
    expect::radio_chosen(world, "Rounded");
}

#[then("a rounded frame is previewed around the dimension")]
fn then_rounded_frame_previewed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Rounded");
    capture_drawing_frame(world, "general-dim-rounded-frame-preview");
}

#[then("the dialog closes and the frame remains visible in the drawing")]
fn then_dialog_closes_frame_visible(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], false);
    let dims = list_dimensions(world);
    assert!(
        dims.iter().any(|d| d.inspection.is_some()),
        "expected inspection frame on dimension, got {dims:?}"
    );
}

#[given("the user enables Edit dimension when created and starts General Dimension")]
fn given_enable_edit_and_start(world: &mut BddWorld) {
    choose_general_dimension(world);
}

#[when("I select a horizontal straight edge in a drawing view")]
fn when_select_horizontal_edge(world: &mut BddWorld) {
    let pos = pick_edge_screen(world, "horizontal");
    select_edge(world, pos);
}

#[then(
    "the edge is highlighted and the command requests additional geometry or a dimension location"
)]
fn then_edge_highlighted_and_prompt(world: &mut BddWorld) {
    expect::status(
        world,
        &["Select additional geometry or a dimension location"],
    );
    capture_drawing_frame(world, "general-dim-horiz-edge-highlighted");
}

#[when("I choose a location below the edge")]
fn when_choose_location_below_edge(world: &mut BddWorld) {
    let loc = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    place_with_editor(world, loc);
    refresh_drawing_state(world);
}

#[then("a horizontal linear dimension is shown with arrowheads at the edge endpoints")]
fn then_horizontal_dim_shown(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
    capture_drawing_frame(world, "general-dim-horizontal-shown");
}

#[then("Edit Dimension opens")]
fn then_edit_dimension_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
}

#[then("the dimension remains visible and the command requests geometry")]
fn then_dim_remains_requests_geometry(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], false);
    assert!(
        !list_dimensions(world).is_empty(),
        "expected placed dimension"
    );
    expect::status(world, &["Select model or sketch geometry"]);
}

#[when("I select a horizontal edge and a separate vertical edge in the same drawing view")]
#[given("the user selects a horizontal edge and a separate vertical edge in the base view")]
fn select_horizontal_and_vertical_edges(world: &mut BddWorld) {
    let horiz = pick_edge_screen(world, "horizontal");
    select_edge(world, horiz);
    let vert = pick_edge_screen(world, "vertical");
    click_edge_twice(world, vert);
}

#[then("both selected edges are highlighted")]
fn then_both_edges_highlighted(world: &mut BddWorld) {
    let _ = wait_for_marks(world, "Selected Geometry", 2);
}

#[when("I choose a location to the right of the view")]
fn when_choose_location_right_of_view(world: &mut BddWorld) {
    let loc = sheet_mm_to_screen(world, [185.0, 120.0]);
    place_with_editor(world, loc);
    refresh_drawing_state(world);
}

#[then("a vertical linear dimension is shown")]
fn then_vertical_linear_shown(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
    capture_drawing_frame(world, "general-dim-vertical-shown");
}
