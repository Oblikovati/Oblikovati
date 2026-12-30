// SPDX-License-Identifier: GPL-2.0-only
//! A user places and edits a leader text.

use super::{
    AWAY_MM, FARTHER_MM, NOTE, PROMPT, assert_leader, choose_continue, click_edge_and_point,
    click_mm, edge_mm, end_command, moved, start_leader, write_and_accept,
};
use crate::{
    steps::{
        drawing::{
            helpers::{right_click_until_widget, sheet_mm_to_screen},
            text_ui::{FORMAT_TEXT, focus_text, text_area_holds, text_on_sheet},
            view_ui::{click_button_of, marks, middle, wait_for_marks},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const PREVIEW: &str = "Command Preview";
const PIXELS: i16 = 3;
const KEYSYM_HOME: u32 = 0xFF50;

#[given("a visible straight edge is available in the view")]
fn view_has_straight_edge(world: &mut BddWorld) {
    edge_mm(world);
}

#[when("I start Leader Text from the Annotate ribbon")]
fn start(world: &mut BddWorld) {
    start_leader(world);
}

#[then("the software prompts for a location")]
#[then("the software remains ready to place another leader")]
fn prompts_for_location(world: &mut BddWorld) {
    expect::status(world, &[PROMPT]);
}

#[when("I click the view edge")]
fn click_edge(world: &mut BddWorld) {
    let edge = edge_mm(world);
    click_mm(world, edge);
}

#[when("I click a point away from the edge")]
fn click_away(world: &mut BddWorld) {
    let away = moved(edge_mm(world), AWAY_MM);
    click_mm(world, away);
}

/// The preview has an arrow at the edge and a line that goes from the edge to `end`.
fn assert_preview(world: &BddWorld, end: [f64; 2]) {
    let shown = wait_for_marks(world, PREVIEW, 2);
    let [x, y] = sheet_mm_to_screen(world, edge_mm(world));
    let [right, top] = sheet_mm_to_screen(world, end);
    let near = |a: i16, b: i16| (a - b).abs() <= PIXELS;
    let spans = shown.iter().any(|[left, upper, width, height]| {
        near(*left, x) && near(*upper, top) && near(left + width, right) && near(upper + height, y)
    });
    assert!(
        spans,
        "{shown:?}: expected a line from {x}, {y} to {right}, {top}"
    );
    let arrow = shown
        .iter()
        .min_by_key(|[_, _, width, height]| width.max(height));
    let [left, upper, width, height] = arrow.expect("an arrow");
    assert!(
        near(*left, x) && near(upper + height, y) && *width > 0,
        "{shown:?}: expected an arrow at {x}, {y}"
    );
}

#[then("a leader preview connects that point to an arrow at the edge")]
#[given("Leader Text is active and an edge and another leader point have been picked")]
fn preview_connects(world: &mut BddWorld) {
    let end = moved(edge_mm(world), AWAY_MM);
    assert_preview(world, end);
}

fn right_click_and_continue(world: &mut BddWorld) {
    let at = moved(edge_mm(world), FARTHER_MM);
    choose_continue(world, at);
}

#[then("the Format Text dialog opens while the leader remains visible")]
fn window_opens_with_leader(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    preview_connects(world);
}

#[then("the note text appears on the sheet beside the leader before acceptance")]
fn text_is_beside_leader(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    assert_text_at(world, NOTE, AWAY_MM);
}

fn assert_text_at(world: &BddWorld, text: &str, end: [f64; 2]) {
    let [left, top, _, height] = text_on_sheet(world, text, "regular");
    let [x, y] = sheet_mm_to_screen(world, moved(edge_mm(world), end));
    let gap = (left - x).abs().max((top + height / 2 - y).abs());
    assert!(
        gap <= 2 * height,
        "{text:?} at {left}, {top}: expected it beside {x}, {y}"
    );
}

#[then("the dialog closes and the sheet retains the note and arrowed leader")]
fn note_and_leader_stay(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    assert_leader(world, NOTE, 1);
    assert_text_at(world, NOTE, AWAY_MM);
}

#[then("the placement command ends and the placed note remains")]
fn command_ends(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    assert_leader(world, NOTE, 1);
}

#[given(
    "the user starts Leader Text, selects a straight view edge and a point away from the edge, and chooses Continue"
)]
fn start_pick_continue(world: &mut BddWorld) {
    start_leader(world);
    click_edge_and_point(world, 0.0);
    right_click_and_continue(world);
}

#[given(expr = "the user enters {string}, accepts the note and ends the Leader Text command")]
fn enter_accept_end(world: &mut BddWorld, text: String) {
    write_and_accept(world, &text);
    end_command(world);
}

#[given(expr = "a leader note reading {string} has been placed on a view edge")]
fn leader_is_placed(world: &mut BddWorld, text: String) {
    assert_leader(world, &text, 1);
}

#[given("the Leader Text placement command has ended")]
fn command_has_ended(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[when("I double-click the note text")]
fn double_click_text(world: &mut BddWorld) {
    let at = middle(text_on_sheet(world, NOTE, "regular"));
    world.double_click_at(at).expect("double-click the note");
}

#[then("Format Text opens with the existing note text")]
fn window_has_existing_text(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    text_area_holds(world, NOTE);
}

#[then("the note and leader are highlighted with grip markers")]
fn note_has_grips(world: &mut BddWorld) {
    wait_for_marks(world, "Selected Text", 1);
    wait_for_marks(world, "Text Grip", 4);
    // The two ends of the leader.
    wait_for_marks(world, "Leader Grip", 2);
}

#[when("I insert text at a position in the existing note")]
fn insert_text(world: &mut BddWorld) {
    focus_text(world);
    world.key_combo(&[], KEYSYM_HOME).expect("press Home");
    world.type_text("Rev ").expect("type at the start");
}

#[then("the sheet preview updates while Format Text is open")]
fn preview_updates(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    text_on_sheet(world, "Rev Inspect edge", "regular");
}

#[then("the changed note remains on the sheet")]
fn changed_note_stays(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], false);
    assert_leader(world, "Rev Inspect edge", 1);
}

#[then("the leader still points to the same view edge")]
fn leader_points_to_edge(world: &mut BddWorld) {
    assert_text_at(world, "Rev Inspect edge", AWAY_MM);
    // The menu of the leader opens near its tip.
    let near_tip = moved(edge_mm(world), AWAY_MM.map(|by| 0.2 * by));
    let place = sheet_mm_to_screen(world, near_tip);
    right_click_until_widget(world, place, "Edit Leader Text");
}

#[given(
    "the user starts Leader Text, selects a straight view edge and clicks a point away from the edge"
)]
fn start_and_pick(world: &mut BddWorld) {
    start_leader(world);
    click_edge_and_point(world, 0.0);
}

#[when("I right-click at the leader point")]
fn right_click_at_point(world: &mut BddWorld) {
    let at = sheet_mm_to_screen(world, moved(edge_mm(world), AWAY_MM));
    world.right_click_at(at).expect("right-click the point");
}

#[then("the context menu offers Back and view navigation commands")]
fn menu_offers_back(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Back", "Zoom All"], true);
}

#[then("Single-segment Leader is disabled in this state")]
fn single_segment_is_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Single-segment Leader"], false);
}

#[when("I start Leader Text and click a drawing-view edge")]
fn start_and_click_edge(world: &mut BddWorld) {
    start_leader(world);
    click_edge(world);
}

#[when("I click two distinct points away from the edge")]
fn click_two_points(world: &mut BddWorld) {
    let edge = edge_mm(world);
    click_mm(world, moved(edge, AWAY_MM));
    click_mm(world, moved(edge, FARTHER_MM));
}

#[then("the leader preview has two straight segments joined at the first point")]
fn preview_has_two_segments(world: &mut BddWorld) {
    let end = moved(edge_mm(world), FARTHER_MM);
    assert_preview(world, end);
}

#[then("its arrow points to the selected edge")]
fn arrow_points_to_edge(world: &mut BddWorld) {
    assert_eq!(marks(world, PREVIEW).len(), 2, "a line and its arrow");
}

#[then("Format Text opens while the bent leader remains visible")]
fn window_opens_with_bent_leader(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    preview_has_two_segments(world);
}

#[when(expr = "I enter {string} and click OK")]
fn enter_and_click_ok(world: &mut BddWorld, text: String) {
    write_and_accept(world, &text);
}

#[then("the sheet retains the note at the free end of the two-segment leader")]
fn bent_leader_stays(world: &mut BddWorld) {
    assert_leader(world, "Inspect tip", 2);
    assert_text_at(world, "Inspect tip", FARTHER_MM);
}

#[then("the arrow remains at the view edge")]
fn arrow_stays(world: &mut BddWorld) {
    let near_tip = moved(edge_mm(world), AWAY_MM.map(|by| 0.2 * by));
    let place = sheet_mm_to_screen(world, near_tip);
    end_command(world);
    right_click_until_widget(world, place, "Edit Leader Text");
}

#[given(
    expr = "the user starts Leader Text, selects a straight view edge and a point away from the edge, chooses Continue, enters {string} and accepts"
)]
fn place_and_stay(world: &mut BddWorld, text: String) {
    start_pick_continue(world);
    write_and_accept(world, &text);
}

#[given(
    "the user selects the view edge and another point for a second leader and chooses Continue"
)]
fn start_second_leader(world: &mut BddWorld) {
    click_edge_and_point(world, -10.0);
    right_click_and_continue(world);
}

#[given("a leader note has been placed and the Leader Text command remains active")]
#[then("the previously placed note remains on the sheet")]
fn first_leader_stays(world: &mut BddWorld) {
    assert_leader(world, NOTE, 1);
    text_on_sheet(world, NOTE, "regular");
}

#[given("I have started another leader and opened its blank Format Text editor")]
fn blank_window_is_open(world: &mut BddWorld) {
    expect::panel_open(world, &[FORMAT_TEXT], true);
    text_area_holds(world, "");
}

#[when("I cancel the blank editor")]
fn cancel_blank_window(world: &mut BddWorld) {
    click_button_of(world, FORMAT_TEXT, "Cancel");
    expect::panel_open(world, &[FORMAT_TEXT], false);
}
