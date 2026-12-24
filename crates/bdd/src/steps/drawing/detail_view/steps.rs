// SPDX-License-Identifier: GPL-2.0-only
//! The steps that make a detail view (#4434).

use super::{
    BELOW_RIGHT_MM, CENTER, ENLARGEMENT, FENCE_MM, LOCATION, PANEL, PARENT, RIGHT_MM, assert_drawn,
    assert_fence_letters, beside_parent, click_at_mm, click_fence, details, last_detail, open_form,
    place_detail, place_top_base,
};
use crate::{
    steps::{
        drawing::{
            frame_probe::upright_line_part,
            helpers::refresh_drawing_state,
            panel_fields::choose_option,
            view_ui::{
                VIEW_PANEL, assert_nested, browser_row, cancel_view_panel, click_button_of,
                panel_offers, start_view_command, view_of_kind,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// Outside the right edge of the paper, in millimetres from the middle of the parent.
const OFF_SHEET_MM: [f64; 2] = [222.0, 0.0];
/// The part of a fence that has ink; an arrowhead is a part of the line.
const SHOWN_PART: f64 = 0.5;

#[given(
    "the user places a top base view of `fixtures/cad/combine/two-bodies.opd` showing the block and cylindrical body"
)]
fn place_top_two_bodies(world: &mut BddWorld) {
    let model = "fixtures/cad/combine/two-bodies.opd";
    place_top_base(world, model, 1.0, [210.0, 148.5]);
}

#[when("I start Detail from Place Views")]
fn start_detail(world: &mut BddWorld) {
    start_view_command(world, "Detail");
}

#[then("the status requests a view")]
fn status_requests_view(world: &mut BddWorld) {
    expect::status(world, &[PARENT]);
}

#[when("I select the base view")]
fn select_base_view(world: &mut BddWorld) {
    let base = view_of_kind(world, "base").name;
    click_at_mm(world, [0.0, 0.0]);
    world.drawing.selected_view = Some(base);
}

#[then("the Detail View form opens and the status requests the fence center")]
fn form_requests_center(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    expect::status(world, &[CENTER]);
}

#[then("the form shows identifier, scale, style, fence shape and cutout shape controls")]
fn form_has_shape_controls(world: &mut BddWorld) {
    let labels = [
        "View Identifier",
        "Scale",
        "Style",
        "Fence Shape",
        "Cutout Shape",
    ];
    panel_offers(world, &labels);
}

#[then("it offers Attach Fence, Display Full Detail Boundary and Display Connection Line")]
fn form_has_line_controls(world: &mut BddWorld) {
    let labels = [
        "Attach Fence",
        "Display Full Detail Boundary",
        "Display Connection Line",
    ];
    panel_offers(world, &labels);
}

#[when("I click a center and an endpoint for the circular fence")]
fn click_circular_fence(world: &mut BddWorld) {
    click_fence(world, 0.0);
}

#[when("I click a center and an endpoint for the fence")]
fn click_rectangular_fence(world: &mut BddWorld) {
    click_fence(world, FENCE_MM);
}

#[then("the status requests a location for the detail view")]
fn status_requests_location(world: &mut BddWorld) {
    expect::status(world, &[LOCATION]);
}

#[when("I click a location outside the sheet")]
fn click_outside_sheet(world: &mut BddWorld) {
    click_at_mm(world, OFF_SHEET_MM);
}

#[then("the Detail View form closes and the enlarged detail is placed there")]
fn detail_is_placed(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    refresh_drawing_state(world);
    let (base, detail) = (view_of_kind(world, "base"), last_detail(world));
    assert_eq!(detail.scale, ENLARGEMENT * base.scale);
    let from_base = detail.center_xmm - base.center_xmm;
    let is_there = (from_base - OFF_SHEET_MM[0]).abs() < 1.0;
    assert!(is_there, "the detail is {from_base} mm from its parent");
}

#[then("the parent shows a lettered circular detail indicator with arrows")]
fn parent_has_circular_fence(world: &mut BddWorld) {
    assert_fence_letters(world, "A", 1);
    let left = beside_parent(world, [-FENCE_MM, 1.0]);
    let bottom = beside_parent(world, [-FENCE_MM, -1.0])[1];
    let part = upright_line_part(world, left, bottom);
    assert!(
        part >= SHOWN_PART,
        "the left of the fence: {part:.2} is shown"
    );
}

#[then("the detail shows its identifier and scale label")]
fn detail_has_label(world: &mut BddWorld) {
    expect::label_shown(world, "DETAIL A  SCALE 2:1");
}

#[then("a detail view entry appears under the parent in the browser")]
fn detail_is_in_browser(world: &mut BddWorld) {
    let parent = view_of_kind(world, "base").name;
    assert_nested(world, "A", &parent);
}

#[given(
    "the user starts Detail, selects the base view, chooses a circular fence around the visible curved region and places the detail to the right of the parent"
)]
fn place_circular_detail(world: &mut BddWorld) {
    place_detail(world, "Circular", RIGHT_MM);
}

#[given(
    "the user starts Detail, selects the base view, chooses a rectangular fence around part of the parent geometry and places the detail to the right of the parent"
)]
fn place_rectangular_detail(world: &mut BddWorld) {
    place_detail(world, "Rectangular", RIGHT_MM);
}

#[given("the user creates a second detail on the parent with a rectangular fence")]
fn place_second_detail(world: &mut BddWorld) {
    place_detail(world, "Rectangular", BELOW_RIGHT_MM);
}

#[given("a detail view is placed on the drawing")]
#[given("a base view already has a circular detail view")]
fn one_detail_is_placed(world: &mut BddWorld) {
    assert_eq!(details(world).len(), 1, "the details of the sheet");
    assert_drawn(world, &last_detail(world));
}

#[when("I double-click its browser entry")]
fn open_from_browser(world: &mut BddWorld) {
    let row = browser_row(world, "A")
        .center()
        .expect("the row has a place");
    let clicked = world.double_click_at(row);
    clicked.unwrap_or_else(|cause| panic!("browser row at {row:?}: {cause}"));
}

#[when("I cancel the editor")]
fn cancel_editor(world: &mut BddWorld) {
    cancel_view_panel(world);
}

#[then("the detail view remains visible")]
fn detail_stays(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], false);
    assert_drawn(world, &last_detail(world));
    expect::label_shown(world, "DETAIL A  SCALE 2:1");
}

#[when("I start another Detail and select the same base view")]
#[when("I start Detail and select the base view")]
fn start_detail_of_base(world: &mut BddWorld) {
    open_form(world);
}

#[when("I select the rectangular fence shape")]
fn select_rectangle(world: &mut BddWorld) {
    choose_option(world, "Fence Shape", "Rectangular");
}

#[when("I click a location for the new detail")]
fn click_new_location(world: &mut BddWorld) {
    click_at_mm(world, BELOW_RIGHT_MM);
    expect::panel_open(world, &[PANEL], false);
    refresh_drawing_state(world);
}

#[then("a rectangular indicator with a distinct identifier and arrowheads appears on the parent")]
fn parent_has_rectangular_fence(world: &mut BddWorld) {
    for letter in ["A", "B"] {
        assert_fence_letters(world, letter, 1);
    }
    // Only a rectangle is upright along its whole side.
    let left = beside_parent(world, [-FENCE_MM, FENCE_MM - 1.0]);
    let bottom = beside_parent(world, [-FENCE_MM, 1.0 - FENCE_MM])[1];
    let part = upright_line_part(world, left, bottom);
    assert!(part >= SHOWN_PART, "the left side: {part:.2} is shown");
}

#[then("a second enlarged detail and its label are placed")]
fn second_detail_is_placed(world: &mut BddWorld) {
    assert_eq!(details(world).len(), 2, "the details of the sheet");
    assert_drawn(world, &last_detail(world));
    expect::label_shown(world, "DETAIL B  SCALE 2:1");
}

#[then("both detail entries appear beneath the parent in the browser")]
fn both_are_in_browser(world: &mut BddWorld) {
    let parent = view_of_kind(world, "base").name;
    for letter in ["A", "B"] {
        assert_nested(world, letter, &parent);
    }
}

#[then("the first detail remains visible")]
fn first_detail_stays(world: &mut BddWorld) {
    assert_drawn(world, &details(world)[0]);
    expect::label_shown(world, "DETAIL A  SCALE 2:1");
}

#[given("a base view has existing detail views")]
fn two_details_are_placed(world: &mut BddWorld) {
    assert_eq!(details(world).len(), 2, "the details of the sheet");
}

#[when("I cancel the Detail View form before choosing a fence center")]
fn cancel_form(world: &mut BddWorld) {
    expect::status(world, &[CENTER]);
    click_button_of(world, PANEL, "Cancel");
}

#[then("the existing detail views and browser entries remain visible")]
fn details_stay(world: &mut BddWorld) {
    refresh_drawing_state(world);
    two_details_are_placed(world);
    for view in details(world) {
        assert_drawn(world, &view);
    }
    both_are_in_browser(world);
}
