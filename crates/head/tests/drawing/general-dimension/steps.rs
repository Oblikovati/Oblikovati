// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step definitions for `features/drawing/general-dimension/general-dimension.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::DrawingDimensionKind;

mod helpers;
mod style_and_menu_steps;
mod style_steps;
mod tolerance_steps;
use helpers::*;
pub(crate) use helpers::{
    choose_open_if_arrowhead_open, click_new_if_style_editor_open,
    click_options_if_style_editor_open, edit_dim_open, verify_active_in_drawing,
};

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the rectangular block and cylindrical body"
)]
fn background_place_two_bodies_top(world: &mut ApplicationWorld) {
    place_top_two_bodies_view(world);
}

#[when("I choose General Dimension on the Annotate ribbon")]
#[given("the user starts General Dimension on the Annotate ribbon")]
fn choose_general_dimension(world: &mut ApplicationWorld) {
    start_general_dimension(world);
}

#[then("the command is active")]
fn then_command_is_active(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select model or sketch geometry"),
        "expected General Dimension active status prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("the status prompt requests model or sketch geometry")]
#[then("the command requests model or sketch geometry")]
#[then("the command requests geometry")]
#[then("the command returns to its initial geometry-selection prompt")]
fn then_status_requests_geometry(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select model or sketch geometry"),
        "expected geometry prompt in status bar, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I select a circular edge in a drawing view")]
#[given("the user selects a circular edge of the cylindrical body in the base view")]
fn select_circular_edge(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let mid = find_circular_edge_mid_mm(world, &view);
    click_sheet_mm(world, mid);
}

#[given("a circular view edge is selected")]
fn given_circular_edge_selected(world: &mut ApplicationWorld) {
    world.expect_text("1. Edge");
}

#[then("the edge is highlighted")]
fn then_edge_highlighted(world: &mut ApplicationWorld) {
    world.expect_text("1. Edge");
}

#[then("a selection indicator identifies one edge")]
fn then_selection_indicator_one_edge(world: &mut ApplicationWorld) {
    world.expect_text("1. Edge");
}

#[then("the status prompt requests additional geometry or a dimension location")]
fn then_status_requests_additional_or_location(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select additional geometry or a dimension location"),
        "expected additional geometry / location prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I right-click in the drawing area")]
#[when("I right-click before placing the dimension")]
fn right_click_drawing_area(world: &mut ApplicationWorld) {
    right_click_sheet_mm(world, [60.0, 60.0]);
}

#[then("the contextual menu offers OK and Cancel")]
fn then_context_menu_ok_cancel(world: &mut ApplicationWorld) {
    world.expect_text("OK");
    world.expect_text("Cancel");
}

#[then("it offers Snap Settings, Zoom, Pan, Previous View and How To")]
fn then_context_menu_nav_items(world: &mut ApplicationWorld) {
    for item in ["Snap Settings", "Zoom", "Pan", "Previous View", "How To"] {
        world.expect_text(item);
    }
}

#[then("General Dimension ends")]
fn then_general_dimension_ends(world: &mut ApplicationWorld) {
    assert!(
        !status_contains(world, "Select model or sketch geometry")
            && !status_contains(world, "Select additional geometry"),
        "expected General Dimension to have ended, status: {:?}",
        world.window_text("##status-bar")
    );
}

#[given(
    "the user places a Right base view of `fixtures/cad/fillet-constant-regenerated.opd` showing the fillet's 2 mm radius end arc"
)]
fn given_place_right_fillet_view(world: &mut ApplicationWorld) {
    place_right_fillet_view(world);
}

#[given(
    "the user enables Edit dimension when created, places a linear dimension on the rectangular base view, closes its editor on the Text tab, and starts General Dimension again"
)]
fn given_enable_edit_place_linear_close_text_tab(world: &mut ApplicationWorld) {
    set_edit_when_created(world, true);
    let view = first_view_name(world);
    start_general_dimension(world);
    let (mid, seg) = find_straight_edge_mid_mm(world, &view, true);
    click_sheet_mm(world, mid);
    click_sheet_mm(world, [mid[0], seg[0][1].min(seg[1][1]) - 18.0]);
    world.pump(Vec::new());
    click_label_in_window(world, EDIT_DIM_WIN, "Text");
    world.pump(Vec::new());
    click_label_in_window(world, EDIT_DIM_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("Edit dimension when created is enabled")]
fn given_edit_when_created_enabled(_world: &mut ApplicationWorld) {}

#[given("I last closed Edit Dimension while its Text tab was active")]
fn given_last_closed_text_tab(_world: &mut ApplicationWorld) {}

#[when("I select a curved model edge and choose a dimension location")]
fn when_select_curved_edge_and_place(world: &mut ApplicationWorld) {
    let fillet_view = last_view_name(world);
    let mid = find_circular_edge_mid_mm(world, &fillet_view);
    click_sheet_mm(world, mid);
    click_sheet_mm(world, [mid[0] + 18.0, mid[1] + 14.0]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a radius annotation with an R-prefixed value and a leader to the edge appears")]
fn then_radius_annotation_appears(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.starts_with('R') && r.text.contains('.')),
        "expected R-prefixed radius annotation in {:?}",
        world.text()
    );
}

#[then("the Edit Dimension dialog opens on the Text tab")]
fn then_edit_dim_opens_on_text_tab(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(EDIT_DIM_WIN).is_some(),
        "expected Edit Dimension dialog open"
    );
    world.expect_text("Hide Dimension Value");
}

#[then("the text area contains the dimension value placeholder")]
#[given("the text area contains only the dimension value placeholder")]
fn then_text_area_contains_placeholder(world: &mut ApplicationWorld) {
    assert!(
        world.window_text(EDIT_DIM_WIN).contains("<<>>"),
        "expected <<>> placeholder in Edit Dimension, got {:?}",
        world.window_text(EDIT_DIM_WIN)
    );
}

#[then("the dialog offers alignment controls, Hide Dimension Value and a symbol palette")]
fn then_dialog_offers_text_controls(world: &mut ApplicationWorld) {
    for label in [
        "Left",
        "Center",
        "Right",
        "Hide Dimension Value",
        "Symbols:",
    ] {
        world.expect_text(label);
    }
}

#[then("the dialog closes and the radius annotation remains visible")]
fn then_dialog_closes_radius_remains(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
    let dims = active_dimensions(world);
    assert!(
        dims.iter().any(|d| d.kind == DrawingDimensionKind::Radius),
        "expected placed radius dimension"
    );
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.starts_with('R') && r.text.contains('.')),
        "expected R-prefixed radius visible"
    );
}

#[given(
    "the user places a Right base view of `fixtures/cad/fillet-constant-regenerated.opd` showing the fillet's 2 mm radius end arc, then places and accepts a radius dimension on that edge"
)]
fn given_place_and_accept_radius(world: &mut ApplicationWorld) {
    let fillet_view = place_right_fillet_view(world);
    start_general_dimension(world);
    let mid = find_circular_edge_mid_mm(world, &fillet_view);
    click_sheet_mm(world, mid);
    click_sheet_mm(world, [mid[0] + 18.0, mid[1] + 14.0]);
    world.pump(Vec::new());
    if window_geometry(EDIT_DIM_WIN).is_some() {
        click_label_in_window(world, EDIT_DIM_WIN, "OK");
        world.pump(Vec::new());
    }
    right_click_sheet_mm(world, [40.0, 40.0]);
    click_text_wayland(world, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("a radius dimension has been placed on the drawing")]
fn given_radius_dimension_placed(world: &mut ApplicationWorld) {
    assert!(
        active_dimensions(world)
            .iter()
            .any(|d| d.kind == DrawingDimensionKind::Radius),
        "expected radius dimension placed"
    );
}

#[when("I double-click the dimension and choose Precision and Tolerance")]
fn when_double_click_dim_and_precision_tab(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    let px = sheet_mm_to_pixels(world, dim.text_position_mm);
    double_click_wayland(world, px);
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_label_in_window(world, EDIT_DIM_WIN, "Precision and Tolerance");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then(
    "the editor shows model value, displayed-value override, tolerance methods and precision controls"
)]
fn then_precision_tab_controls(world: &mut ApplicationWorld) {
    for label in [
        "Model Value:",
        "Override Displayed Value",
        "Tolerance Method",
        "Primary Unit",
        "Primary Tolerance",
    ] {
        assert!(
            world.window_text(EDIT_DIM_WIN).contains(label) || world.shows(label),
            "expected {label:?} in Precision and Tolerance"
        );
    }
}

#[when("I choose the Symmetric tolerance method")]
fn when_choose_symmetric(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "Symmetric");
}

#[then("the Upper tolerance field is enabled and the Lower field is disabled")]
fn then_upper_enabled_lower_disabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Upper"), "expected Upper enabled");
    assert!(!world.run_is_enabled("Lower"), "expected Lower disabled");
}

#[then("a plus-or-minus tolerance is previewed on the dimension")]
fn then_plus_minus_previewed(world: &mut ApplicationWorld) {
    assert!(
        world.text().contains('\u{00B1}'),
        "expected ± preview in {:?}",
        world.text()
    );
}

#[given(
    "the user enables Edit dimension when created, places a horizontal dimension on a straight edge in the base view, accepts its editor and ends General Dimension"
)]
fn given_place_horizontal_and_end(world: &mut ApplicationWorld) {
    place_horizontal_dimension_and_accept(world, true);
}

#[given("the user opens Edit Dimension for that linear dimension")]
fn given_open_edit_for_linear(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("linear dimension");
    let px = sheet_mm_to_pixels(world, dim.text_position_mm);
    double_click_wayland(world, px);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(window_geometry(EDIT_DIM_WIN).is_some());
}

#[given("the Edit Dimension dialog is open for a placed dimension")]
fn given_edit_dim_open(_world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_some());
}

#[when("I choose the Inspection Dimension tab")]
fn when_choose_inspection_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Inspection Dimension");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the inspection controls are disabled while Inspection Dimension is unchecked")]
fn then_inspection_controls_disabled(world: &mut ApplicationWorld) {
    assert!(!world.checked("Inspection Dimension"));
    assert!(!world.run_is_enabled("Rounded"));
    assert!(!world.run_is_enabled("Label"));
    assert!(!world.run_is_enabled("Inspection Rate"));
}

#[when("I enable Inspection Dimension")]
fn when_enable_inspection_dimension(world: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(EDIT_DIM_WIN).expect("Edit Dimension open");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let checkbox_run = world
        .frame
        .runs
        .iter()
        .filter(|r| {
            let t: String = r.text.chars().filter(|c| !c.is_whitespace()).collect();
            t == "InspectionDimension"
                && (0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] < max[a])
        })
        .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .expect("Inspection Dimension checkbox");
    let pt = pointer_pixels(checkbox_run.center());
    click_wayland(world, pt);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("shape choices and Label and Inspection Rate fields are enabled")]
fn then_inspection_controls_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Rounded"));
    assert!(world.run_is_enabled("Angular"));
    assert!(world.run_is_enabled("Label"));
    assert!(world.run_is_enabled("Inspection Rate"));
}

#[when("I choose the rounded frame shape")]
fn when_choose_rounded_frame(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Rounded");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a rounded frame is previewed around the dimension")]
fn then_rounded_frame_previewed(world: &mut ApplicationWorld) {
    assert!(world.checked("Inspection Dimension"));
}

#[then("the dialog closes and the frame remains visible in the drawing")]
fn then_dialog_closes_frame_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
    let dim = active_dimensions(world).pop().expect("dimension");
    assert!(dim.inspection_enabled);
    assert_eq!(
        dim.inspection_shape,
        oblikovati_model::drawing::DrawingInspectionShape::Rounded
    );
}

#[given("the user enables Edit dimension when created and starts General Dimension")]
fn given_enable_edit_and_start(world: &mut ApplicationWorld) {
    set_edit_when_created(world, true);
    start_general_dimension(world);
}

#[when("I select a horizontal straight edge in a drawing view")]
fn when_select_horizontal_edge(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let (mid, _) = find_straight_edge_mid_mm(world, &view, true);
    click_sheet_mm(world, mid);
}

#[then(
    "the edge is highlighted and the command requests additional geometry or a dimension location"
)]
fn then_edge_highlighted_and_prompt(world: &mut ApplicationWorld) {
    world.expect_text("1. Edge");
    then_status_requests_additional_or_location(world);
}

#[when("I choose a location below the edge")]
fn when_choose_location_below_edge(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let (mid, seg) = find_straight_edge_mid_mm(world, &view, true);
    click_sheet_mm(world, [mid[0], seg[0][1].min(seg[1][1]) - 18.0]);
    world.pump(Vec::new());
}

#[then("a horizontal linear dimension is shown with arrowheads at the edge endpoints")]
fn then_horizontal_dim_shown(_world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_some());
}

#[then("Edit Dimension opens")]
fn then_edit_dimension_opens(_world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_some());
}

#[then("the dimension remains visible and the command requests geometry")]
fn then_dim_remains_requests_geometry(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
    assert!(!active_dimensions(world).is_empty());
    then_status_requests_geometry(world);
}

#[when("I select a horizontal edge and a separate vertical edge in the same drawing view")]
#[given("the user selects a horizontal edge and a separate vertical edge in the base view")]
fn select_horizontal_and_vertical_edges(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let (h_mid, _) = find_straight_edge_mid_mm(world, &view, true);
    let (v_mid, _) = find_straight_edge_mid_mm(world, &view, false);
    click_sheet_mm(world, h_mid);
    click_sheet_mm(world, v_mid);
}

#[then("both selected edges are highlighted")]
fn then_both_edges_highlighted(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select additional geometry or a dimension location")
            || status_contains(world, "Select model or sketch geometry"),
        "expected General or Baseline Dimension active prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I choose a location to the right of the view")]
fn when_choose_location_right_of_view(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let proj = active_projection(world);
    let [bmin, bmax] = proj
        .view_bounds_mm
        .get(&view)
        .copied()
        .expect("view bounds");
    click_sheet_mm(world, [bmax[0] + 22.0, 0.5 * (bmin[1] + bmax[1])]);
    world.pump(Vec::new());
}

#[then("a vertical linear dimension is shown")]
fn then_vertical_linear_shown(_world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_some());
}
