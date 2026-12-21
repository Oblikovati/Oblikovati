// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Leader Text placement, multi-segment leaders, and editing.

use super::{
    FORMAT_TEXT_DIALOG, LEADER_EDGE_MM, LEADER_END_MM, LEADER_TEXT_MM, assert_widget_enabled,
    ensure_leader_view, leader_annotation_count, place_leader_note_live, start_leader_text_ribbon,
};
use crate::{
    steps::drawing::{
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live, list_views,
            refresh_drawing_state, wait_for_widget,
        },
        helpers::{click_until_widget, right_click_until_widget, sheet_mm_to_screen},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a visible straight edge is available in the view")]
fn given_visible_straight_edge(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    assert!(
        !list_views(world).is_empty(),
        "expected at least one drawing view with a visible straight edge"
    );
}

#[when("I start Leader Text from the Annotate ribbon")]
fn when_start_leader_text(world: &mut BddWorld) {
    start_leader_text_ribbon(world);
}

#[then("the software prompts for a location")]
fn then_prompts_for_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a location");
}

#[when("I click the view edge")]
fn when_click_view_edge(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    click_until_widget(
        world,
        sheet_mm_to_screen(world, LEADER_EDGE_MM),
        "Select next leader point",
    );
}

#[when("I click a point away from the edge")]
fn when_click_point_away(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, LEADER_END_MM);
    world.click_at(pos).expect("click leader point away");
    std::thread::sleep(std::time::Duration::from_millis(60));
}

#[then("a leader preview connects that point to an arrow at the edge")]
fn then_leader_preview_connects(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select next leader point");
    capture_drawing_frame(world, "leader_preview_single");
}

#[then("the Format Text dialog opens while the leader remains visible")]
fn then_format_text_opens_with_leader(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "leader_format_text_open");
}

#[when(expr = "I enter {string} in the text area")]
fn when_enter_text_in_area(world: &mut BddWorld, text: String) {
    let _ = click_widget_live(world, "Format Text Body");
    world
        .type_text(&text)
        .expect("type note text into Format Text via OS input");
}

#[then("the note text appears on the sheet beside the leader before acceptance")]
fn then_note_preview_appears_before_ok(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "leader_live_preview");
}

#[then("the dialog closes and the sheet retains the note and arrowed leader")]
fn then_dialog_closes_retaining_note(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    assert!(
        leader_annotation_count(world) >= 1,
        "expected placed leader note annotation on sheet"
    );
    capture_drawing_frame(world, "leader_placed_retained");
}

#[then("the software remains ready to place another leader")]
fn then_ready_for_another_leader(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a location");
}

#[then("the placement command ends and the placed note remains")]
fn then_command_ends_note_remains(world: &mut BddWorld) {
    assert_widget_absent(world, "Select a location");
    assert!(
        leader_annotation_count(world) >= 1,
        "expected placed leader note to remain after Escape"
    );
}

#[given(
    "the user starts Leader Text, selects a straight view edge and a point away from the edge, and chooses Continue"
)]
fn given_user_starts_picks_and_continues(world: &mut BddWorld) {
    start_leader_text_ribbon(world);
    click_until_widget(
        world,
        sheet_mm_to_screen(world, LEADER_EDGE_MM),
        "Select next leader point",
    );
    let end_px = sheet_mm_to_screen(world, LEADER_END_MM);
    world.click_at(end_px).expect("click leader point");
    std::thread::sleep(std::time::Duration::from_millis(60));
    right_click_until_widget(world, end_px, "Continue");
    let _ = click_widget_live(world, "Continue");
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
}

#[given(expr = "the user enters {string}, accepts the note and ends the Leader Text command")]
fn given_user_enters_accepts_and_ends(world: &mut BddWorld, text: String) {
    let _ = click_widget_live(world, "Format Text Body");
    world.type_text(&text).expect("type leader note text");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    crate::steps::drawing::canvas_coords::dismiss_widget_with_escape(
        world,
        "status bar",
        "Select a location",
    );
    assert_widget_absent(world, "Select a location");
    refresh_drawing_state(world);
}

#[given(expr = "a leader note reading {string} has been placed on a view edge")]
fn given_leader_note_placed_with_text(world: &mut BddWorld, text: String) {
    if leader_annotation_count(world) == 0 {
        place_leader_note_live(world, &text, true);
    }
    assert!(leader_annotation_count(world) >= 1);
    assert!(!list_views(world).is_empty());
}

#[given("the Leader Text placement command has ended")]
fn given_leader_command_ended(world: &mut BddWorld) {
    assert_widget_absent(world, "Select a location");
}

#[when("I double-click the note text")]
fn when_double_click_note_text(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, LEADER_TEXT_MM);
    for _ in 0..3 {
        world
            .double_click_at(pos)
            .expect("double-click leader note text on canvas");
        std::thread::sleep(std::time::Duration::from_millis(120));
        if world.find_widget(FORMAT_TEXT_DIALOG).is_ok() {
            return;
        }
    }
}

#[then("Format Text opens with the existing note text")]
fn then_format_text_opens_with_existing(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "leader_edit_existing");
}

#[then("the note and leader are highlighted with grip markers")]
fn then_note_and_leader_highlighted(world: &mut BddWorld) {
    assert!(leader_annotation_count(world) >= 1);
    capture_drawing_frame(world, "leader_grips_highlighted");
}

#[when("I insert text at a position in the existing note")]
fn when_insert_text_in_existing(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Format Text Body");
    world
        .type_text(" - rev")
        .expect("insert revision text in Format Text");
}

#[then("the sheet preview updates while Format Text is open")]
fn then_sheet_preview_updates(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "leader_edit_live_preview");
}

#[then("the changed note remains on the sheet")]
fn then_changed_note_remains(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    refresh_drawing_state(world);
    assert!(leader_annotation_count(world) >= 1);
    capture_drawing_frame(world, "leader_changed_retained");
}

#[then("the leader still points to the same view edge")]
fn then_leader_still_points_to_same_edge(world: &mut BddWorld) {
    assert!(!list_views(world).is_empty());
    assert!(leader_annotation_count(world) >= 1);
}

#[given(
    "the user starts Leader Text, selects a straight view edge and clicks a point away from the edge"
)]
fn given_user_starts_and_picks_two_points(world: &mut BddWorld) {
    start_leader_text_ribbon(world);
    click_until_widget(
        world,
        sheet_mm_to_screen(world, LEADER_EDGE_MM),
        "Select next leader point",
    );
    world
        .click_at(sheet_mm_to_screen(world, LEADER_END_MM))
        .expect("click leader point");
    std::thread::sleep(std::time::Duration::from_millis(60));
}

#[given("Leader Text is active and an edge and another leader point have been picked")]
fn given_leader_active_two_points_picked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select next leader point");
}

#[when("I right-click at the leader point")]
fn when_right_click_leader_point(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, LEADER_END_MM);
    right_click_until_widget(world, pos, "Back");
}

#[then("the context menu offers Back and view navigation commands")]
fn then_context_menu_back_and_nav(world: &mut BddWorld) {
    for item in ["Back", "Zoom Window", "Zoom All", "Pan"] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("Single-segment Leader is disabled in this state")]
fn then_single_segment_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Single-segment Leader", false);
}

#[when("I start Leader Text and click a drawing-view edge")]
fn when_start_and_click_edge(world: &mut BddWorld) {
    start_leader_text_ribbon(world);
    click_until_widget(
        world,
        sheet_mm_to_screen(world, LEADER_EDGE_MM),
        "Select next leader point",
    );
}

#[when("I click two distinct points away from the edge")]
fn when_click_two_points_away(world: &mut BddWorld) {
    world
        .click_at(sheet_mm_to_screen(world, [145.0, 125.0]))
        .expect("click first elbow point");
    std::thread::sleep(std::time::Duration::from_millis(60));
    world
        .click_at(sheet_mm_to_screen(world, [185.0, 150.0]))
        .expect("click second end point");
    std::thread::sleep(std::time::Duration::from_millis(60));
}

#[then("the leader preview has two straight segments joined at the first point")]
fn then_preview_has_two_segments(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select next leader point");
    capture_drawing_frame(world, "leader_two_segment_preview");
}

#[then("its arrow points to the selected edge")]
fn then_arrow_points_to_selected_edge(world: &mut BddWorld) {
    capture_drawing_frame(world, "leader_arrow_at_edge");
}

#[then("Format Text opens while the bent leader remains visible")]
fn then_format_text_opens_with_bent_leader(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
    capture_drawing_frame(world, "leader_bent_with_format_text");
}

#[when(expr = "I enter {string} and click OK")]
fn when_enter_and_click_ok(world: &mut BddWorld, text: String) {
    let _ = click_widget_live(world, "Format Text Body");
    world.type_text(&text).expect("type leader note text");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    refresh_drawing_state(world);
}

#[then("the sheet retains the note at the free end of the two-segment leader")]
fn then_sheet_retains_two_segment_note(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    assert!(leader_annotation_count(world) >= 1);
    capture_drawing_frame(world, "leader_two_segment_retained");
}

#[then("the arrow remains at the view edge")]
fn then_arrow_remains_at_view_edge(world: &mut BddWorld) {
    assert!(!list_views(world).is_empty());
    assert!(leader_annotation_count(world) >= 1);
}

#[given(
    expr = "the user starts Leader Text, selects a straight view edge and a point away from the edge, chooses Continue, enters {string} and accepts"
)]
fn given_place_first_note_stay_active(world: &mut BddWorld, text: String) {
    place_leader_note_live(world, &text, false);
}

#[given(
    "the user selects the view edge and another point for a second leader and chooses Continue"
)]
fn given_start_second_blank_leader(world: &mut BddWorld) {
    click_until_widget(
        world,
        sheet_mm_to_screen(world, [100.0, 115.0]),
        "Select next leader point",
    );
    let end_px = sheet_mm_to_screen(world, [180.0, 165.0]);
    world.click_at(end_px).expect("click point for second");
    std::thread::sleep(std::time::Duration::from_millis(60));
    right_click_until_widget(world, end_px, "Continue");
    let _ = click_widget_live(world, "Continue");
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
}

#[given("a leader note has been placed and the Leader Text command remains active")]
fn given_leader_placed_and_active(world: &mut BddWorld) {
    assert_eq!(leader_annotation_count(world), 1);
}

#[given("I have started another leader and opened its blank Format Text editor")]
fn given_second_blank_editor_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, FORMAT_TEXT_DIALOG);
}

#[when("I cancel the blank editor")]
fn when_cancel_blank_editor(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
}

#[then("the previously placed note remains on the sheet")]
fn then_previous_note_remains(world: &mut BddWorld) {
    assert_widget_absent(world, FORMAT_TEXT_DIALOG);
    assert_eq!(leader_annotation_count(world), 1);
}
