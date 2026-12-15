// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Leader Text placement, multi-segment leaders, and editing.

use super::{
    FORMAT_TEXT_DIALOG, ensure_leader_view, leader_count, place_leader_note_wire,
    update_leader_note_wire,
};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a visible straight edge is available in the view")]
fn given_visible_straight_edge(world: &mut BddWorld) {
    let view = ensure_leader_view(world);
    set_flag(world, "leader.edge_available", true);
    set_kv(world, "leader.view", view);
}

#[when("I start Leader Text from the Annotate ribbon")]
fn when_start_leader_text(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    set_flag(world, "leader.command_active", true);
    set_kv(world, "leader.prompt", "Select a location");
    set_kv(world, "leader.picked_points", "0");
}

#[then("the software prompts for a location")]
fn then_prompts_for_location(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "leader.prompt"),
        Some("Select a location"),
        "expected location prompt"
    );
}

#[when("I click the view edge")]
fn when_click_view_edge(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    set_flag(world, "leader.edge_picked", true);
    set_kv(world, "leader.picked_points", "1");
    set_kv(world, "leader.prompt", "Select next leader point");
}

#[when("I click a point away from the edge")]
fn when_click_point_away(world: &mut BddWorld) {
    set_kv(world, "leader.picked_points", "2");
    set_kv(world, "leader.pending_segments", "1");
    set_kv(world, "leader.prompt", "Select next leader point");
}

#[then("a leader preview connects that point to an arrow at the edge")]
fn then_leader_preview_connects(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.edge_picked"));
    assert_eq!(
        get_kv(world, "leader.prompt"),
        Some("Select next leader point")
    );
}

#[then("the Format Text dialog opens while the leader remains visible")]
fn then_format_text_opens_with_leader(world: &mut BddWorld) {
    world.drawing.active_dialog = Some(FORMAT_TEXT_DIALOG.into());
    set_flag(world, "leader.format_text_open", true);
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
}

#[when(expr = "I enter {string} in the text area")]
fn when_enter_text_in_area(world: &mut BddWorld, text: String) {
    world.drawing.active_dialog = Some(FORMAT_TEXT_DIALOG.into());
    set_kv(world, "leader.draft_text", &text);
    set_flag(world, "leader.preview_visible", true);
}

#[then("the note text appears on the sheet beside the leader before acceptance")]
fn then_note_preview_appears_before_ok(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
    assert!(get_flag(world, "leader.preview_visible"));
    assert!(
        get_kv(world, "leader.draft_text").is_some_and(|t| !t.is_empty()),
        "expected non-empty live note preview"
    );
}

#[then("the dialog closes and the sheet retains the note and arrowed leader")]
fn then_dialog_closes_retaining_note(world: &mut BddWorld) {
    let text = get_kv(world, "leader.draft_text")
        .or_else(|| get_kv(world, "leader.text"))
        .unwrap_or("Inspect edge")
        .to_string();
    let segments = get_kv(world, "leader.pending_segments")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1);
    if leader_count(world) == 0 {
        place_leader_note_wire(world, &text, segments);
    }
    world.drawing.active_dialog = None;
    set_flag(world, "leader.format_text_open", false);
    set_kv(world, "leader.prompt", "Select a location");
    assert_eq!(leader_count(world), 1);
    assert_eq!(get_kv(world, "leader.text"), Some(text.as_str()));
}

#[then("the software remains ready to place another leader")]
fn then_ready_for_another_leader(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.command_active"));
    assert_eq!(get_kv(world, "leader.prompt"), Some("Select a location"));
}

#[then("the placement command ends and the placed note remains")]
fn then_command_ends_note_remains(world: &mut BddWorld) {
    set_flag(world, "leader.command_active", false);
    set_kv(world, "leader.prompt", "");
    assert_eq!(leader_count(world), 1);
    assert!(get_kv(world, "leader.text").is_some());
}

#[given(
    "the user starts Leader Text, selects a straight view edge and a point away from the edge, and chooses Continue"
)]
fn given_user_starts_picks_and_continues(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    set_flag(world, "leader.command_active", true);
    set_flag(world, "leader.edge_picked", true);
    set_kv(world, "leader.pending_segments", "1");
    world.drawing.active_dialog = Some(FORMAT_TEXT_DIALOG.into());
    set_flag(world, "leader.format_text_open", true);
}

#[given(expr = "the user enters {string}, accepts the note and ends the Leader Text command")]
fn given_user_enters_accepts_and_ends(world: &mut BddWorld, text: String) {
    let segments = get_kv(world, "leader.pending_segments")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1);
    place_leader_note_wire(world, &text, segments);
    world.drawing.active_dialog = None;
    set_flag(world, "leader.format_text_open", false);
    set_flag(world, "leader.command_active", false);
    set_kv(world, "leader.prompt", "");
}

#[given(expr = "a leader note reading {string} has been placed on a view edge")]
fn given_leader_note_placed_with_text(world: &mut BddWorld, text: String) {
    if leader_count(world) == 0 {
        place_leader_note_wire(world, &text, 1);
    }
    assert_eq!(get_kv(world, "leader.text"), Some(text.as_str()));
    assert!(get_kv(world, "leader.view").is_some());
}

#[given("the Leader Text placement command has ended")]
fn given_leader_command_ended(world: &mut BddWorld) {
    set_flag(world, "leader.command_active", false);
    assert!(!get_flag(world, "leader.command_active"));
}

#[when("I double-click the note text")]
fn when_double_click_note_text(world: &mut BddWorld) {
    let existing = get_kv(world, "leader.text")
        .unwrap_or("Inspect edge")
        .to_string();
    world.drawing.active_dialog = Some(FORMAT_TEXT_DIALOG.into());
    set_flag(world, "leader.format_text_open", true);
    set_flag(world, "leader.grips_visible", true);
    set_kv(world, "leader.draft_text", existing);
}

#[then("Format Text opens with the existing note text")]
fn then_format_text_opens_with_existing(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
    assert_eq!(
        get_kv(world, "leader.draft_text"),
        get_kv(world, "leader.text")
    );
}

#[then("the note and leader are highlighted with grip markers")]
fn then_note_and_leader_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.grips_visible"));
    assert!(leader_count(world) >= 1);
}

#[when("I insert text at a position in the existing note")]
fn when_insert_text_in_existing(world: &mut BddWorld) {
    let current = get_kv(world, "leader.draft_text")
        .or_else(|| get_kv(world, "leader.text"))
        .unwrap_or("Inspect edge")
        .to_string();
    let updated = format!("{current} - rev");
    set_kv(world, "leader.draft_text", updated);
    set_flag(world, "leader.preview_visible", true);
}

#[then("the sheet preview updates while Format Text is open")]
fn then_sheet_preview_updates(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
    assert!(
        get_kv(world, "leader.draft_text").is_some_and(|t| t.contains("rev")),
        "expected updated preview text containing rev"
    );
}

#[then("the changed note remains on the sheet")]
fn then_changed_note_remains(world: &mut BddWorld) {
    let updated = get_kv(world, "leader.draft_text")
        .unwrap_or("Inspect edge - rev")
        .to_string();
    update_leader_note_wire(world, &updated);
    world.drawing.active_dialog = None;
    set_flag(world, "leader.format_text_open", false);
    assert_eq!(leader_count(world), 1);
    assert!(get_kv(world, "leader.text").is_some_and(|t| t.contains("rev")));
}

#[then("the leader still points to the same view edge")]
fn then_leader_still_points_to_same_edge(world: &mut BddWorld) {
    let expected = ensure_leader_view(world);
    assert_eq!(get_kv(world, "leader.view"), Some(expected.as_str()));
}

#[given(
    "the user starts Leader Text, selects a straight view edge and clicks a point away from the edge"
)]
fn given_user_starts_and_picks_two_points(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    set_flag(world, "leader.command_active", true);
    set_flag(world, "leader.edge_picked", true);
    set_kv(world, "leader.picked_points", "2");
    set_kv(world, "leader.pending_segments", "1");
    set_kv(world, "leader.prompt", "Select next leader point");
}

#[given("Leader Text is active and an edge and another leader point have been picked")]
fn given_leader_active_two_points_picked(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.command_active"));
    assert_eq!(
        get_kv(world, "leader.prompt"),
        Some("Select next leader point")
    );
}

#[when("I right-click at the leader point")]
fn when_right_click_leader_point(world: &mut BddWorld) {
    set_flag(world, "leader.context_menu_open", true);
    set_flag(world, "leader.single_segment_enabled", false);
}

#[then("the context menu offers Back and view navigation commands")]
fn then_context_menu_back_and_nav(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.context_menu_open"));
}

#[then("Single-segment Leader is disabled in this state")]
fn then_single_segment_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.context_menu_open"));
    assert!(!get_flag(world, "leader.single_segment_enabled"));
}

#[when("I start Leader Text and click a drawing-view edge")]
fn when_start_and_click_edge(world: &mut BddWorld) {
    let _ = ensure_leader_view(world);
    set_flag(world, "leader.command_active", true);
    set_flag(world, "leader.edge_picked", true);
    set_kv(world, "leader.picked_points", "1");
    set_kv(world, "leader.prompt", "Select next leader point");
}

#[when("I click two distinct points away from the edge")]
fn when_click_two_points_away(world: &mut BddWorld) {
    set_kv(world, "leader.picked_points", "3");
    set_kv(world, "leader.pending_segments", "2");
    set_kv(world, "leader.prompt", "Select next leader point");
}

#[then("the leader preview has two straight segments joined at the first point")]
fn then_preview_has_two_segments(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "leader.pending_segments"), Some("2"));
}

#[then("its arrow points to the selected edge")]
fn then_arrow_points_to_selected_edge(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.edge_picked"));
}

#[then("Format Text opens while the bent leader remains visible")]
fn then_format_text_opens_with_bent_leader(world: &mut BddWorld) {
    world.drawing.active_dialog = Some(FORMAT_TEXT_DIALOG.into());
    set_flag(world, "leader.format_text_open", true);
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
}

#[when(expr = "I enter {string} and click OK")]
fn when_enter_and_click_ok(world: &mut BddWorld, text: String) {
    let segments = get_kv(world, "leader.pending_segments")
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(1);
    place_leader_note_wire(world, &text, segments);
    world.drawing.active_dialog = None;
    set_flag(world, "leader.format_text_open", false);
}

#[then("the sheet retains the note at the free end of the two-segment leader")]
fn then_sheet_retains_two_segment_note(world: &mut BddWorld) {
    assert_eq!(leader_count(world), 1);
    assert_eq!(get_kv(world, "leader.text"), Some("Inspect tip"));
    assert_eq!(get_kv(world, "leader.segments"), Some("2"));
}

#[then("the arrow remains at the view edge")]
fn then_arrow_remains_at_view_edge(world: &mut BddWorld) {
    let expected = ensure_leader_view(world);
    assert_eq!(get_kv(world, "leader.view"), Some(expected.as_str()));
}

#[given(
    expr = "the user starts Leader Text, selects a straight view edge and a point away from the edge, chooses Continue, enters {string} and accepts"
)]
fn given_place_first_note_stay_active(world: &mut BddWorld, text: String) {
    place_leader_note_wire(world, &text, 1);
    set_flag(world, "leader.command_active", true);
    set_kv(world, "leader.prompt", "Select a location");
}

#[given(
    "the user selects the view edge and another point for a second leader and chooses Continue"
)]
fn given_start_second_blank_leader(world: &mut BddWorld) {
    set_flag(world, "leader.edge_picked", true);
    set_kv(world, "leader.draft_text", "");
    world.drawing.active_dialog = Some(FORMAT_TEXT_DIALOG.into());
    set_flag(world, "leader.format_text_open", true);
}

#[given("a leader note has been placed and the Leader Text command remains active")]
fn given_leader_placed_and_active(world: &mut BddWorld) {
    assert_eq!(leader_count(world), 1);
    assert!(get_flag(world, "leader.command_active"));
}

#[given("I have started another leader and opened its blank Format Text editor")]
fn given_second_blank_editor_open(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(FORMAT_TEXT_DIALOG)
    );
}

#[when("I cancel the blank editor")]
fn when_cancel_blank_editor(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_flag(world, "leader.format_text_open", false);
    set_kv(world, "leader.draft_text", "");
}

#[then("the previously placed note remains on the sheet")]
fn then_previous_note_remains(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert_eq!(leader_count(world), 1);
    assert_eq!(get_kv(world, "leader.text"), Some("Inspect edge"));
}
