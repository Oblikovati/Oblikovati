// SPDX-License-Identifier: GPL-2.0-only
//! The steps that change a placed section from the menu of its cutting line (#4434).

use super::{
    HALF_LINE_MM, HIDDEN_PART, LETTER, SHOWN_PART, assert_lettered_line, inked_line, on_line,
    steps::choose_depth,
};
use crate::{
    steps::{
        drawing::{
            helpers::{click_dialog_button_live, click_menu_item_live, right_click_until_widget},
            panel_fields::{choose_option, open_options},
            view_ui::{marks, middle, panel_offers, view_of_kind, view_on_screen, wait_for_marks},
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const PROPERTIES: &str = "Edit Section Properties";
const ARROWHEAD: &str = "Change Arrowhead";
const DISTANCE: &str = "Distance (mm)";
const SHOW_TIME: Duration = Duration::from_secs(4);
/// A place on the line near its end; the middle of the parent has the menu of the view.
const NEAR_END_MM: f64 = HALF_LINE_MM - 4.0;

fn open_line_menu(world: &mut BddWorld) {
    let at = on_line(world, NEAR_END_MM);
    right_click_until_widget(world, at, "Reverse Direction");
}

fn choose(world: &mut BddWorld, command: &str) {
    open_line_menu(world);
    click_menu_item_live(world, command);
}

/// The side of the line that has the letters: -1 or 1.
fn letter_side(world: &BddWorld) -> i16 {
    let line = on_line(world, 0.0)[0];
    let letters = marks(world, LETTER);
    let first = letters.first().map(|at| middle(*at)[0] - line);
    first.map_or(0, i16::signum)
}

#[given("a section view has a cutting line on its parent view")]
#[given("a section cutting line is shown in full")]
fn line_is_shown(world: &mut BddWorld) {
    assert_lettered_line(world);
}

#[when("I secondary-click the cutting line")]
#[when("I reopen the cutting-line context menu")]
fn click_line(world: &mut BddWorld) {
    open_line_menu(world);
}

#[then("its context menu offers Reverse Direction and Edit Section Properties")]
fn menu_has_commands(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Reverse Direction", PROPERTIES], true);
}

#[when("I choose Reverse Direction")]
fn reverse(world: &mut BddWorld) {
    world.drawing.selected_entity = Some(letter_side(world).to_string());
    click_menu_item_live(world, "Reverse Direction");
}

#[then("the cutting-line direction arrows flip")]
fn arrows_flip(world: &mut BddWorld) {
    let before = world.drawing.selected_entity.clone();
    let before: i16 = before.and_then(|side| side.parse().ok()).expect("a side");
    let flipped = wait_for(SHOW_TIME, || (letter_side(world) == -before).then_some(()));
    assert!(flipped.is_some(), "the letters stay at the side {before}");
    assert_lettered_line(world);
}

#[then("the section view updates to show the opposite direction")]
fn section_looks_back(world: &mut BddWorld) {
    let section = view_of_kind(world, "section");
    assert!(section.section_reverse, "expected a reversed section");
    view_on_screen(world, &section.name);
}

#[then("its identifier remains unchanged")]
fn letter_stays(world: &mut BddWorld) {
    wait_for_marks(world, LETTER, 2);
    expect::label_shown(world, "SECTION A-A  SCALE 1:1");
}

#[when("I secondary-click the cutting line and clear Show Entire Line")]
fn hide_middle(world: &mut BddWorld) {
    open_line_menu(world);
    expect::widget_checked(world, &["Show Entire Line"], true);
    click_menu_item_live(world, "Show Entire Line");
    expect::status(world, &["Changed the line"]);
}

#[then("the middle of the line is hidden")]
fn middle_is_hidden(world: &mut BddWorld) {
    let part = inked_line(world, [15.0, -15.0]);
    assert!(
        part <= HIDDEN_PART,
        "the middle of the line: {part:.2} is shown"
    );
}

#[then("the end and direction indicators remain visible")]
fn ends_are_shown(world: &mut BddWorld) {
    wait_for_marks(world, LETTER, 2);
    for end in [[29.0, 23.0], [-23.0, -29.0]] {
        let part = inked_line(world, end);
        assert!(part >= SHOWN_PART, "the end {end:?}: {part:.2} is shown");
    }
}

#[then("Show Entire Line is unchecked")]
fn entire_line_is_off(world: &mut BddWorld) {
    expect::widget_checked(world, &["Show Entire Line"], false);
}

#[when("I secondary-click the cutting line and choose Edit Section Properties")]
#[when("I open Edit Section Properties from its cutting line")]
#[when("I reopen Edit Section Properties")]
fn open_properties(world: &mut BddWorld) {
    choose(world, PROPERTIES);
    expect::panel_open(world, &[PROPERTIES], true);
}

#[then("the Edit Section Properties dialog shows Section Depth, Slice, Method and Cut Edges")]
fn properties_have_fields(world: &mut BddWorld) {
    expect::panel_open(world, &[PROPERTIES], true);
    panel_offers(
        world,
        &["Section Depth", "Include Slice", "Method", "Cut Edges"],
    );
}

#[then("the dialog closes and the section view remains visible")]
fn properties_close(world: &mut BddWorld) {
    expect::panel_open(world, &[PROPERTIES], false);
    view_on_screen(world, &view_of_kind(world, "section").name);
}

#[when("I secondary-click the cutting line and choose Edit 1st Arrowhead")]
#[when("I reopen Edit 1st Arrowhead")]
fn open_arrowhead(world: &mut BddWorld) {
    choose(world, "Edit 1st Arrowhead");
}

#[then("a Change Arrowhead palette opens with a choice list and confirmation control")]
fn arrowhead_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[ARROWHEAD], true);
    expect::field_value(world, "Arrowhead", "By Style");
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the list includes By Style, Open, Closed, Filled, Circle and None")]
fn arrowhead_list(world: &mut BddWorld) {
    open_options(world, "Arrowhead");
    for style in ["By Style", "Open", "Closed", "Filled", "Circle", "None"] {
        expect::label_shown(world, style);
    }
    // The same row again closes the list without a change.
    let clicked = world.click_widget_with_role("By Style", "list item");
    clicked.unwrap_or_else(|cause| panic!("the option By Style: {cause}"));
}

#[when("I choose Open and confirm")]
fn choose_open(world: &mut BddWorld) {
    choose_option(world, "Arrowhead", "Open");
    click_dialog_button_live(world, "OK");
    expect::panel_open(world, &[ARROWHEAD], false);
}

#[then("Open is selected")]
fn open_is_selected(world: &mut BddWorld) {
    expect::field_value(world, "Arrowhead", "Open");
}

#[when("I secondary-click the cutting line and choose Edit")]
fn open_line_sketch(world: &mut BddWorld) {
    open_line_menu(world);
    // The application shows the command, but a drawing has no sketches yet (#4434).
    expect::widget_enabled(world, &["Edit"], true);
    click_menu_item_live(world, "Edit");
}

#[then("the drawing sketch environment opens with the cutting-line sketch")]
fn sketch_opens(world: &mut BddWorld) {
    expect::text_shown(world, &["Drawing Sketch"]);
}

#[then("a Finish control is available")]
fn finish_is_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Finish Sketch"], true);
}

#[when("I finish the sketch without modifying it")]
fn finish_sketch(world: &mut BddWorld) {
    click_dialog_button_live(world, "Finish Sketch");
}

#[then("the drawing returns with the section view and cutting indicator still visible")]
fn drawing_returns(world: &mut BddWorld) {
    expect::text_absent(world, &["Finish Sketch"]);
    assert_lettered_line(world);
    view_on_screen(world, &view_of_kind(world, "section").name);
}

#[given("the user leaves Section Depth set to Full when placing the view")]
#[given("a placed section uses Full depth")]
fn depth_is_full(world: &mut BddWorld) {
    let depth = view_of_kind(world, "section").section_depth_mm;
    assert!(depth <= 0.0, "expected the full depth, got {depth} mm");
}

#[when("I choose Distance using the displayed positive distance")]
fn choose_shown_distance(world: &mut BddWorld) {
    choose_depth(world, "Distance");
    expect::field_value(world, DISTANCE, "10");
}

#[when("I confirm the properties")]
fn confirm_properties(world: &mut BddWorld) {
    click_dialog_button_live(world, "OK");
    expect::panel_open(world, &[PROPERTIES], false);
}

#[then("the section view updates for the finite depth")]
fn section_has_depth(world: &mut BddWorld) {
    let section = view_of_kind(world, "section");
    let depth = section.section_depth_mm;
    // tol:metric — the user keeps the value of the field.
    assert!((depth - 10.0).abs() < 1e-6, "expected 10 mm, got {depth}");
    view_on_screen(world, &section.name);
}

#[then("Distance and the chosen value are retained")]
fn distance_is_kept(world: &mut BddWorld) {
    expect::field_value(world, "Section Depth", "Distance");
    expect::field_value(world, DISTANCE, "10");
}
