// SPDX-License-Identifier: GPL-2.0-only
//! The steps that draw a section line and place the section (#4434).

use super::{
    ENDS, HALF_LINE_MM, MORE, PANEL, START, assert_lettered_line, assert_no_preview,
    choose_continue, draw_line, inked_line, open_section_panel, place_section,
};
use crate::{
    steps::{
        drawing::{
            helpers::list_views,
            panel_fields::{choose_option, open_options},
            view_ui::{
                PREVIEW, VIEW_PANEL, assert_nested, browser_row, panel_offers, start_view_command,
                view_of_kind, view_on_screen, wait_for_marks,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The name of the first section in the browser.
const ROW: &str = "SECTION A-A";
const DISTANCE: &str = "Distance (mm)";

#[when("I start Section from Place Views")]
fn start_section(world: &mut BddWorld) {
    start_view_command(world, "Section");
}

#[then("the status requests a view or view sketch")]
fn status_requests_view(world: &mut BddWorld) {
    expect::status(world, &[START]);
}

#[then("the status requests the section line endpoints")]
fn status_requests_ends(world: &mut BddWorld) {
    expect::status(world, &[ENDS]);
}

#[when("I click two points on opposite sides of the base view")]
fn click_ends(world: &mut BddWorld) {
    draw_line(world);
}

#[then("the cutting line crosses the base view")]
fn line_crosses_view(world: &mut BddWorld) {
    let part = inked_line(world, [HALF_LINE_MM, -HALF_LINE_MM]);
    assert!(part > 0.9, "the drawn line: {part:.2} of it is shown");
}

#[then("the status offers additional points or Continue")]
fn status_offers_more(world: &mut BddWorld) {
    expect::status(world, &[MORE]);
}

#[when("I secondary-click and choose Continue")]
fn continue_from_menu(world: &mut BddWorld) {
    choose_continue(world);
}

#[then("the Section View form opens")]
fn panel_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
}

#[then("a lettered cutting indicator with direction arrows and a section preview appear")]
#[given("the Section View form is open with a cutting indicator and a section preview")]
fn indicator_and_preview(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
    wait_for_marks(world, PREVIEW, 1);
    assert_lettered_line(world);
}

#[then("the form shows view identifier, scale, style and label controls")]
fn panel_has_identity(world: &mut BddWorld) {
    let labels = [
        "View Identifier",
        "Scale",
        "Style",
        "Show View Label",
        "Edit View Label",
    ];
    panel_offers(world, &labels);
}

#[then("it shows section depth, slice, method, cut edges and view projection controls")]
fn panel_has_section(world: &mut BddWorld) {
    panel_offers(
        world,
        &["Section Depth", "Include Slice", "Slice The Whole Part"],
    );
    panel_offers(world, &["Method", "Cut Edges", "View Projection"]);
}

#[given(
    "the user starts Section, selects the base view, draws a straight cutting line across its center and chooses Continue"
)]
fn user_opens_panel(world: &mut BddWorld) {
    open_section_panel(world);
}

#[given("the Section View form is open for a straight section line")]
#[given("the Section View form is open for a straight cutting line on a base view")]
fn panel_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
}

#[given("Section Depth is Full")]
fn depth_is_full(world: &mut BddWorld) {
    panel_offers(world, &["Section Depth"]);
    expect::field_value(world, "Section Depth", "Full");
}

#[then("the section distance field is disabled")]
fn distance_is_off(world: &mut BddWorld) {
    panel_offers(world, &[DISTANCE]);
    expect::widget_enabled(world, &[DISTANCE], false);
}

#[when("I open the Section Depth list")]
fn open_depths(world: &mut BddWorld) {
    open_options(world, "Section Depth");
}

#[then("it offers Full and Distance")]
fn list_has_depths(world: &mut BddWorld) {
    expect::label_shown(world, "Full");
    expect::label_shown(world, "Distance");
}

#[when("I choose Distance")]
fn choose_distance(world: &mut BddWorld) {
    let clicked = world.click_widget_with_role("Distance", "list item");
    clicked.unwrap_or_else(|cause| panic!("the option Distance: {cause}"));
    expect::field_value(world, "Section Depth", "Distance");
}

#[then("the section distance field becomes enabled")]
fn distance_is_on(world: &mut BddWorld) {
    expect::widget_enabled(world, &[DISTANCE], true);
}

#[when("I enable Include Slice")]
fn include_slice(world: &mut BddWorld) {
    panel_offers(world, &["Slice The Whole Part"]);
    expect::widget_enabled(world, &["Slice The Whole Part"], false);
    let clicked = world.click_widget("Include Slice");
    clicked.unwrap_or_else(|cause| panic!("the check box Include Slice: {cause}"));
    expect::widget_checked(world, &["Include Slice"], true);
}

#[then("Slice The Whole Part becomes enabled")]
fn whole_part_is_on(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Slice The Whole Part"], true);
}

#[then("the form, cutting indicator and preview disappear")]
fn panel_and_preview_go(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    assert_no_preview(world);
}

#[then("the existing placed drawing views remain")]
fn views_remain(world: &mut BddWorld) {
    assert_eq!(list_views(world).len(), 1, "only the parent");
    view_on_screen(world, &view_of_kind(world, "base").name);
}

#[given("the section preview is visible")]
fn preview_is_visible(world: &mut BddWorld) {
    wait_for_marks(world, PREVIEW, 1);
}

#[when("I click a view location to the right of the parent")]
#[given("the user places the section view to the right of its parent")]
fn click_place(world: &mut BddWorld) {
    place_section(world);
}

#[then("the Section View form closes and the section view is placed at that location")]
fn section_is_placed(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    let [base, section] = ["base", "section"].map(|kind| view_of_kind(world, kind));
    let shift = section.center_xmm - base.center_xmm;
    // tol:metric — a click has the size of a pixel, which is less than a millimetre here.
    assert!(
        (shift - super::RIGHT_MM).abs() < 1.0,
        "the shift is {shift}"
    );
    view_on_screen(world, &section.name);
}

#[then("the parent displays a lettered cutting line and direction markers")]
fn parent_shows_line(world: &mut BddWorld) {
    assert_lettered_line(world);
}

#[then("the section view has an identifier and scale label")]
fn section_has_label(world: &mut BddWorld) {
    expect::label_shown(world, "SECTION A-A  SCALE 1:1");
}

#[then("the browser shows a sketch and section-view entry beneath the parent")]
fn browser_has_section_and_sketch(world: &mut BddWorld) {
    let parent = view_of_kind(world, "base").name;
    assert_nested(world, ROW, &parent);
    // The cutting line has no sketch yet, thus this row does not come (#4434).
    expect::browser_rows(world, &["Sketch"], true);
}

#[when("I double-click the section-view browser entry")]
fn open_from_browser(world: &mut BddWorld) {
    let row = browser_row(world, ROW).name;
    let clicked = world.double_click_widget(&row);
    clicked.unwrap_or_else(|cause| panic!("browser row {row:?}: {cause}"));
}

#[then("the Drawing View editor opens with the section identifier and scale")]
fn editor_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], true);
    expect::field_value(world, "View Identifier", "A");
    expect::field_value(world, "Scale", "1:1");
}

#[then("its source control is disabled")]
fn source_is_locked(world: &mut BddWorld) {
    expect::widget_enabled(world, &["File"], false);
}

#[then("the placed section view remains visible")]
fn section_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], false);
    view_on_screen(world, &view_of_kind(world, "section").name);
}

pub(super) fn choose_depth(world: &mut BddWorld, depth: &str) {
    choose_option(world, "Section Depth", depth);
}
