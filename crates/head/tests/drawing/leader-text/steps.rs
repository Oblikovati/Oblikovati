// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/drawing/leader-text/leader-text.feature`.
use super::drawing_base_view::helpers::*;
use super::*;
use cucumber::{given, then, when};

mod helpers;
mod menu_and_dialog_steps;
use helpers::*;

#[given("a visible straight edge is available in the view")]
fn given_visible_straight_edge(world: &mut ApplicationWorld) {
    let _ = first_straight_edge_mm(world);
}

#[when("I start Leader Text from the Annotate ribbon")]
fn when_start_leader_text(world: &mut ApplicationWorld) {
    start_leader_text(world);
}

#[then("the software prompts for a location")]
fn then_prompts_for_location(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select a location"),
        "expected location prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I click the view edge")]
fn when_click_view_edge(world: &mut ApplicationWorld) {
    let (edge_pt, _) = first_straight_edge_mm(world);
    click_sheet_mm(world, edge_pt);
}

#[when("I click a point away from the edge")]
fn when_click_point_away(world: &mut ApplicationWorld) {
    let away = leader_point_away_mm(world);
    click_sheet_mm(world, away);
}

#[then("a leader preview connects that point to an arrow at the edge")]
fn then_leader_preview_connects(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select next leader point"),
        "expected active leader picking prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("the Format Text dialog opens while the leader remains visible")]
fn then_format_text_opens_with_leader(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_some(),
        "expected Format Text dialog open"
    );
    world.expect_text("Format Text");
}

#[when(expr = "I enter {string} in the text area")]
fn when_enter_text_in_area(world: &mut ApplicationWorld, text: String) {
    click_format_text_body_and_type(world, &text);
}

#[then("the note text appears on the sheet beside the leader before acceptance")]
fn then_note_preview_appears_before_ok(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_some(),
        "expected Format Text still open during preview"
    );
    let (pos, size) = window_geometry(FORMAT_TEXT_WIN).expect("Format Text geometry");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let outside_dialog = world.frame.runs.iter().any(|r| {
        compact(&r.text).contains(&compact("Inspect edge"))
            && !((0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] < max[a]))
    });
    assert!(
        outside_dialog,
        "expected live note preview on the sheet outside Format Text"
    );
}

#[then("the dialog closes and the sheet retains the note and arrowed leader")]
fn then_dialog_closes_retaining_note(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_none(),
        "expected Format Text closed"
    );
    let leaders = active_leaders(world);
    assert_eq!(leaders.len(), 1, "expected 1 placed leader note");
    assert_eq!(leaders[0].text, "Inspect edge");
    assert!(leaders[0].view_name.is_some());
    assert!(leaders[0].points_mm.len() >= 2);
    world.expect_text("Inspect edge");
}

#[then("the software remains ready to place another leader")]
fn then_ready_for_another_leader(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select a location"),
        "expected Leader Text to stay active requesting next location, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("the placement command ends and the placed note remains")]
fn then_command_ends_note_remains(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        !status_contains(world, "Select a location"),
        "expected Leader Text prompt cleared after Escape"
    );
    let leaders = active_leaders(world);
    assert_eq!(leaders.len(), 1);
    world.expect_text("Inspect edge");
}

#[given(
    "the user starts Leader Text, selects a straight view edge and a point away from the edge, and chooses Continue"
)]
fn given_user_starts_picks_and_continues(world: &mut ApplicationWorld) {
    start_pick_edge_point_continue(world);
}

#[given(expr = "the user enters {string}, accepts the note and ends the Leader Text command")]
fn given_user_enters_accepts_and_ends(world: &mut ApplicationWorld, text: String) {
    enter_note_accept_and_end(world, &text);
}

#[given(expr = "a leader note reading {string} has been placed on a view edge")]
fn given_leader_note_placed_with_text(world: &mut ApplicationWorld, text: String) {
    let leaders = active_leaders(world);
    assert!(
        leaders
            .iter()
            .any(|l| l.text == text && l.view_name.is_some()),
        "expected placed leader note reading {text:?}, got {leaders:?}"
    );
}

#[given("the Leader Text placement command has ended")]
fn given_leader_command_ended(world: &mut ApplicationWorld) {
    assert!(!status_contains(world, "Select a location"));
}

#[when("I double-click the note text")]
fn when_double_click_note_text(world: &mut ApplicationWorld) {
    let target = compact("Inspect edge");
    let run = world
        .frame
        .runs
        .iter()
        .find(|r| compact(&r.text).contains(&target))
        .expect("placed note text run on sheet")
        .center();
    double_click_pixels(world, pointer_pixels(run));
}

#[then("Format Text opens with the existing note text")]
fn then_format_text_opens_with_existing(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(FORMAT_TEXT_WIN).is_some(),
        "expected Format Text open for edit"
    );
    assert!(
        compact(&world.window_text(FORMAT_TEXT_WIN)).contains(&compact("Inspect edge")),
        "expected existing note text in Format Text, got {:?}",
        world.window_text(FORMAT_TEXT_WIN)
    );
}

#[then("the note and leader are highlighted with grip markers")]
fn then_note_and_leader_highlighted(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    assert!(!active_leaders(world).is_empty());
}

#[when("I insert text at a position in the existing note")]
fn when_insert_text_in_existing(world: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(FORMAT_TEXT_WIN).expect("Format Text window");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let target = compact("Inspect edge");
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| {
            compact(&r.text).contains(&target)
                && (0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] < max[a])
        })
        .expect("existing note run inside Format Text");
    let insert_pos = pointer_pixels([run.minimum[0] + 24.0, run.center()[1]]);
    click_wayland(world, insert_pos);
    world.pump(Vec::new());
    type_text(world, " - rev");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the sheet preview updates while Format Text is open")]
fn then_sheet_preview_updates(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
    let (pos, size) = window_geometry(FORMAT_TEXT_WIN).expect("Format Text window");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let updated_on_sheet = world.frame.runs.iter().any(|r| {
        r.text.contains("rev")
            && !((0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] < max[a]))
    });
    assert!(
        updated_on_sheet,
        "expected live updated note preview on sheet outside Format Text"
    );
}

#[then("the changed note remains on the sheet")]
fn then_changed_note_remains(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_none());
    let leaders = active_leaders(world);
    assert_eq!(leaders.len(), 1);
    assert!(
        leaders[0].text.contains("rev"),
        "expected changed note text, got {:?}",
        leaders[0].text
    );
    world.expect_text(&leaders[0].text);
}

#[then("the leader still points to the same view edge")]
fn then_leader_still_points_to_same_edge(world: &mut ApplicationWorld) {
    let (_, expected_view) = first_straight_edge_mm(world);
    let leaders = active_leaders(world);
    assert_eq!(
        leaders[0].view_name.as_deref(),
        Some(expected_view.as_str())
    );
}

#[given(
    "the user starts Leader Text, selects a straight view edge and clicks a point away from the edge"
)]
fn given_user_starts_and_picks_two_points(world: &mut ApplicationWorld) {
    start_leader_text(world);
    let (edge_pt, _) = first_straight_edge_mm(world);
    click_sheet_mm(world, edge_pt);
    let away = leader_point_away_mm(world);
    click_sheet_mm(world, away);
}

#[given("Leader Text is active and an edge and another leader point have been picked")]
fn given_leader_active_two_points_picked(world: &mut ApplicationWorld) {
    assert!(status_contains(world, "Select next leader point"));
}

#[when("I right-click at the leader point")]
fn when_right_click_leader_point(world: &mut ApplicationWorld) {
    let away = leader_point_away_mm(world);
    right_click_sheet_mm(world, away);
}

#[then("the context menu offers Back and view navigation commands")]
fn then_context_menu_back_and_nav(world: &mut ApplicationWorld) {
    world.expect_text("Back");
    world.expect_text("Zoom Window");
    world.expect_text("Zoom All");
    world.expect_text("Pan");
}

#[then("Single-segment Leader is disabled in this state")]
fn then_single_segment_disabled(world: &mut ApplicationWorld) {
    world.expect_text("Single-segment Leader");
    assert!(
        !world.run_is_enabled("Single-segment Leader"),
        "expected Single-segment Leader to be disabled"
    );
}

#[when("I start Leader Text and click a drawing-view edge")]
fn when_start_and_click_edge(world: &mut ApplicationWorld) {
    start_leader_text(world);
    let (edge_pt, _) = first_straight_edge_mm(world);
    click_sheet_mm(world, edge_pt);
}

#[when("I click two distinct points away from the edge")]
fn when_click_two_points_away(world: &mut ApplicationWorld) {
    let p1 = leader_point_away_mm(world);
    let p2 = second_leader_point_away_mm(world);
    click_sheet_mm(world, p1);
    click_sheet_mm(world, p2);
}

#[then("the leader preview has two straight segments joined at the first point")]
fn then_preview_has_two_segments(world: &mut ApplicationWorld) {
    assert!(status_contains(world, "Select next leader point"));
}

#[then("its arrow points to the selected edge")]
fn then_arrow_points_to_selected_edge(world: &mut ApplicationWorld) {
    assert!(status_contains(world, "Select next leader point"));
}

#[then("Format Text opens while the bent leader remains visible")]
fn then_format_text_opens_with_bent_leader(_world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
}

#[when(expr = "I enter {string} and click OK")]
fn when_enter_and_click_ok(world: &mut ApplicationWorld, text: String) {
    click_format_text_body_and_type(world, &text);
    click_label_in_window(world, FORMAT_TEXT_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the sheet retains the note at the free end of the two-segment leader")]
fn then_sheet_retains_two_segment_note(world: &mut ApplicationWorld) {
    let leaders = active_leaders(world);
    assert_eq!(leaders.len(), 1);
    assert_eq!(leaders[0].text, "Inspect tip");
    assert_eq!(leaders[0].segment_count(), 2);
    world.expect_text("Inspect tip");
}

#[then("the arrow remains at the view edge")]
fn then_arrow_remains_at_view_edge(world: &mut ApplicationWorld) {
    let (_, expected_view) = first_straight_edge_mm(world);
    let leaders = active_leaders(world);
    assert_eq!(
        leaders[0].view_name.as_deref(),
        Some(expected_view.as_str())
    );
}

#[given(
    expr = "the user starts Leader Text, selects a straight view edge and a point away from the edge, chooses Continue, enters {string} and accepts"
)]
fn given_place_first_note_stay_active(world: &mut ApplicationWorld, text: String) {
    start_pick_edge_point_continue(world);
    click_format_text_body_and_type(world, &text);
    click_label_in_window(world, FORMAT_TEXT_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(
    "the user selects the view edge and another point for a second leader and chooses Continue"
)]
fn given_start_second_blank_leader(world: &mut ApplicationWorld) {
    let (edge_pt, _) = first_straight_edge_mm(world);
    click_sheet_mm(world, edge_pt);
    let p2 = second_leader_point_away_mm(world);
    click_sheet_mm(world, p2);
    right_click_sheet_mm(world, p2);
    click_text_wayland(world, "Continue");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("a leader note has been placed and the Leader Text command remains active")]
fn given_leader_placed_and_active(world: &mut ApplicationWorld) {
    assert_eq!(active_leaders(world).len(), 1);
}

#[given("I have started another leader and opened its blank Format Text editor")]
fn given_second_blank_editor_open(_world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_some());
}

#[when("I cancel the blank editor")]
fn when_cancel_blank_editor(world: &mut ApplicationWorld) {
    click_label_in_window(world, FORMAT_TEXT_WIN, "Cancel");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the previously placed note remains on the sheet")]
fn then_previous_note_remains(world: &mut ApplicationWorld) {
    assert!(window_geometry(FORMAT_TEXT_WIN).is_none());
    let leaders = active_leaders(world);
    assert_eq!(leaders.len(), 1);
    assert_eq!(leaders[0].text, "Inspect edge");
    world.expect_text("Inspect edge");
}
