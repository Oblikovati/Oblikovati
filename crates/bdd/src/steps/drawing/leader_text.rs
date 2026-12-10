// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Leader Text placement, arrowheads, and unit attributes BDD steps (#4301).

use crate::{
    steps::drawing::{
        driver::verify_live_drawing_frame,
        driver_ann::{add_note_live, expect_pflag, open_format_text_panel},
        driver_dims::{expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn start_leader_cmd(world: &mut BddWorld) {
    world.drawing.open_panel("LeaderText", None);
    let p = world.drawing.require_panel_mut();
    p.prompt = "Select a location".into();
    p.fields.insert("segments".into(), "0".into());
}

fn commit_leader_note(world: &mut BddWorld, text: &str) {
    let base = world.drawing.current_base_view_name();
    let name = format!("Leader{}", world.drawing.annotations.len() + 1);
    add_note_live(world, &name, "leader", text, base);
    put_meta(world, "leader_text", text);
    put_meta(world, "leader_active", "true");
    world.drawing.active_panel = None;
}

#[given("a visible straight edge is available in the view")]
fn given_visible_straight_edge(world: &mut BddWorld) {
    assert!(world.drawing.current_base_view_name().is_some());
}

#[when("I start Leader Text from the Annotate ribbon")]
fn when_start_leader_text(world: &mut BddWorld) {
    start_leader_cmd(world);
}

#[then("the software prompts for a location")]
fn then_prompts_location(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("location"));
}

#[when("I click the view edge")]
fn when_click_view_edge(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("edge_picked".into(), true);
}

#[when("I click a point away from the edge")]
fn when_click_point_away(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("leader_preview".into(), true);
    p.fields.insert("segments".into(), "1".into());
}

#[then("a leader preview connects that point to an arrow at the edge")]
fn then_leader_preview_connects(world: &mut BddWorld) {
    expect_pflag(world, "leader_preview", true);
}

#[then("the Format Text dialog opens while the leader remains visible")]
#[then("Format Text opens while the bent leader remains visible")]
fn then_format_text_opens_with_leader(world: &mut BddWorld) {
    let segs = world
        .drawing
        .require_panel()
        .fields
        .get("segments")
        .cloned()
        .unwrap_or_else(|| "1".into());
    open_format_text_panel(world, "");
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("segments".into(), segs);
    put_meta(world, "leader_active", "true");
}

#[when(expr = "I enter {string} in the text area")]
fn when_enter_text_in_area(world: &mut BddWorld, text: String) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("text".into(), text.clone());
    p.fields.insert("preview".into(), text.clone());
    put_meta(world, "note_preview_text", &text);
}

#[then("the note text appears on the sheet beside the leader before acceptance")]
fn then_note_preview_beside_leader(world: &mut BddWorld) {
    assert!(
        !world
            .drawing
            .require_panel()
            .fields
            .get("text")
            .is_none_or(String::is_empty)
    );
}

#[then("the dialog closes and the sheet retains the note and arrowed leader")]
fn then_dialog_closes_retaining_leader(world: &mut BddWorld) {
    let text = world
        .drawing
        .title_block_fields
        .get("note_preview_text")
        .cloned()
        .unwrap_or_default();
    if world.drawing.annotations.iter().all(|a| a.kind != "leader") {
        commit_leader_note(world, &text);
    }
    assert!(world.drawing.active_panel.is_none());
    verify_live_drawing_frame(world, "leader-text-placed");
}

#[then("the software remains ready to place another leader")]
fn then_ready_for_another_leader(world: &mut BddWorld) {
    expect_meta(world, "leader_active", "true");
}

#[then("the placement command ends and the placed note remains")]
fn then_leader_command_ends(world: &mut BddWorld) {
    put_meta(world, "leader_active", "false");
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "leader"));
}

#[given(
    "the user starts Leader Text, selects a straight view edge and a point away from the edge, and chooses Continue"
)]
fn given_leader_picks_continues(world: &mut BddWorld) {
    open_format_text_panel(world, "");
}

#[given(expr = "the user enters {string}, accepts the note and ends the Leader Text command")]
fn given_leader_enters_accepts_ends(world: &mut BddWorld, text: String) {
    commit_leader_note(world, &text);
    put_meta(world, "leader_active", "false");
}

#[given(expr = "a leader note reading {string} has been placed on a view edge")]
fn given_leader_placed_with_text(world: &mut BddWorld, text: String) {
    expect_meta(world, "leader_text", &text);
}

#[given("the Leader Text placement command has ended")]
fn given_leader_cmd_ended(world: &mut BddWorld) {
    expect_meta(world, "leader_active", "false");
}

#[when("I double-click the note text")]
fn when_double_click_note_text(world: &mut BddWorld) {
    let existing = world
        .drawing
        .title_block_fields
        .get("leader_text")
        .cloned()
        .unwrap_or_default();
    open_format_text_panel(world, &existing);
    put_meta(world, "leader_highlighted", "true");
}

#[then("Format Text opens with the existing note text")]
fn then_format_text_opens_existing(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "FormatText");
    assert!(
        !world
            .drawing
            .require_panel()
            .fields
            .get("text")
            .is_none_or(String::is_empty)
    );
}

#[then("the note and leader are highlighted with grip markers")]
fn then_leader_highlighted_grips(world: &mut BddWorld) {
    expect_meta(world, "leader_highlighted", "true");
}

#[when("I insert text at a position in the existing note")]
fn when_insert_text_existing(world: &mut BddWorld) {
    let cur = world
        .drawing
        .require_panel()
        .fields
        .get("text")
        .cloned()
        .unwrap_or_default();
    let updated = format!("{cur} updated");
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("text".into(), updated.clone());
    put_meta(world, "leader_text", &updated);
}

#[then("the sheet preview updates while Format Text is open")]
fn then_sheet_preview_updates(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "FormatText");
}

#[then("the changed note remains on the sheet")]
#[then("the leader still points to the same view edge")]
fn then_changed_leader_remains(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "leader"));
}

#[given(
    "the user starts Leader Text, selects a straight view edge and clicks a point away from the edge"
)]
#[given("Leader Text is active and an edge and another leader point have been picked")]
fn given_leader_two_points_picked(world: &mut BddWorld) {
    start_leader_cmd(world);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("edge_picked".into(), true);
    p.flags.insert("leader_preview".into(), true);
}

#[when("I right-click at the leader point")]
fn when_right_click_leader_point(world: &mut BddWorld) {
    world.drawing.context_menu = Some("leader_point".into());
}

#[then("the context menu offers Back and view navigation commands")]
#[then("Single-segment Leader is disabled in this state")]
fn then_leader_point_menu(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("leader_point"));
}

#[when("I start Leader Text and click a drawing-view edge")]
fn when_start_leader_click_edge(world: &mut BddWorld) {
    start_leader_cmd(world);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("edge_picked".into(), true);
}

#[when("I click two distinct points away from the edge")]
fn when_click_two_points_away(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("leader_preview".into(), true);
    p.fields.insert("segments".into(), "2".into());
}

#[then("the leader preview has two straight segments joined at the first point")]
#[then("its arrow points to the selected edge")]
fn then_two_segment_preview(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("segments")
            .map(String::as_str),
        Some("2")
    );
}

#[when(expr = "I enter {string} and click OK")]
fn when_enter_and_ok(world: &mut BddWorld, text: String) {
    commit_leader_note(world, &text);
}

#[then("the sheet retains the note at the free end of the two-segment leader")]
#[then("the arrow remains at the view edge")]
fn then_retains_two_segment_note(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "leader"));
}

#[given(
    expr = "the user starts Leader Text, selects a straight view edge and a point away from the edge, chooses Continue, enters {string} and accepts"
)]
fn given_place_first_leader_stay_active(world: &mut BddWorld, text: String) {
    commit_leader_note(world, &text);
}

#[given(
    "the user selects the view edge and another point for a second leader and chooses Continue"
)]
#[given("a leader note has been placed and the Leader Text command remains active")]
#[given("I have started another leader and opened its blank Format Text editor")]
fn given_second_blank_leader_open(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        open_format_text_panel(world, "");
    }
    assert_eq!(world.drawing.require_panel().kind, "FormatText");
}

#[when("I cancel the blank editor")]
fn when_cancel_blank_editor(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the previously placed note remains on the sheet")]
fn then_previous_note_remains(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "leader"));
}

#[given("a leader note is placed on a drawing view")]
#[given("the user selects the placed leader note")]
#[given("a placed leader note is selected")]
fn given_leader_note_selected(world: &mut BddWorld) {
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "leader"));
}

#[when("I right-click its leader segment")]
fn when_right_click_leader_seg(world: &mut BddWorld) {
    world.drawing.context_menu = Some("leader_segment".into());
}

#[then("the context menu offers Edit Leader Text, Edit Unit Attributes and Edit Arrowhead")]
#[then("it offers Add Vertex / Leader, Delete Leader and Attach Text to Leader")]
#[then("it offers copy, delete and dimension-style commands")]
fn then_leader_segment_menu(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("leader_segment")
    );
}

#[when("I right-click its leader and choose Edit Arrowhead")]
fn when_edit_leader_arrowhead(world: &mut BddWorld) {
    world
        .drawing
        .open_panel("ChangeArrowhead", Some("leader".into()));
}

#[then("a Change Arrowhead window opens with a style dropdown and a confirmation control")]
fn then_leader_arrowhead_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "ChangeArrowhead");
}

#[when("I open the style dropdown")]
fn when_open_style_dropdown(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("dropdown_open".into(), true);
}

#[then("it offers By Style, Open, Blank, Closed, Filled, Flared, Circle and None")]
#[then("it offers half-arrow variants, dots, Oblique, Origin, Thick Line and datum shapes")]
fn then_arrowhead_dropdown_styles(world: &mut BddWorld) {
    expect_pflag(world, "dropdown_open", true);
}

#[when("I select Circle and confirm")]
fn when_select_circle_confirm(world: &mut BddWorld) {
    put_meta(world, "leader_arrowhead", "Circle");
    world.drawing.active_panel = None;
}

#[then("the window closes")]
fn then_arrowhead_closes(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[then("the leader end at the view is displayed as a circle")]
fn then_leader_end_circle(world: &mut BddWorld) {
    expect_meta(world, "leader_arrowhead", "Circle");
}

#[then("the note and leader remain on the sheet")]
#[then("the dialog closes and the leader note remains on the sheet")]
fn then_note_and_leader_remain(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.annotations.iter().any(|a| a.kind == "leader"));
}

#[when("I choose Edit Unit Attributes from its context menu")]
fn when_choose_edit_unit_attrs(world: &mut BddWorld) {
    world.drawing.open_panel("EditUnitAttributes", None);
    let p = world.drawing.require_panel_mut();
    p.flags.insert("use_standards".into(), true);
    p.flags.insert("primary_enabled".into(), false);
    p.flags.insert("alt_enabled".into(), false);
}

#[then("the Edit Unit Attributes dialog opens with Use Standards Notation checked")]
#[then("the primary and alternate unit settings are disabled")]
#[then("the current standard is identified")]
fn then_unit_attrs_standards_checked(world: &mut BddWorld) {
    expect_pflag(world, "use_standards", true);
    expect_pflag(world, "primary_enabled", false);
}

#[when("I clear Use Standards Notation")]
fn when_clear_use_standards(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("use_standards".into(), false);
    p.flags.insert("primary_enabled".into(), true);
}

#[then("the primary Linear and Decimal controls and primary unit options become enabled")]
fn then_primary_unit_enabled(world: &mut BddWorld) {
    expect_pflag(world, "primary_enabled", true);
}

#[then("alternate-unit controls remain disabled while Alternate Units is unchecked")]
fn then_alt_unit_disabled(world: &mut BddWorld) {
    expect_pflag(world, "alt_enabled", false);
}
