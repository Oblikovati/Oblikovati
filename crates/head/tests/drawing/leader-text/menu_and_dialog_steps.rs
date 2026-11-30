// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber steps for placed-leader context menu, Change Arrowhead, and Edit Unit Attributes.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::DrawingArrowheadStyle;

#[given("a leader note is placed on a drawing view")]
fn given_leader_note_placed_on_view(world: &mut ApplicationWorld) {
    let leaders = active_leaders(world);
    assert!(!leaders.is_empty(), "expected at least one placed leader");
    assert!(leaders[0].view_name.is_some());
}

#[when("I right-click its leader segment")]
fn when_right_click_leader_segment(world: &mut ApplicationWorld) {
    let leaders = active_leaders(world);
    let mid = leader_midpoint_mm(&leaders[0]);
    right_click_sheet_mm(world, mid);
}

#[then("the context menu offers Edit Leader Text, Edit Unit Attributes and Edit Arrowhead")]
fn then_menu_offers_edit_commands(world: &mut ApplicationWorld) {
    world.expect_text("Edit Leader Text");
    world.expect_text("Edit Unit Attributes");
    world.expect_text("Edit Arrowhead");
}

#[then("it offers Add Vertex / Leader, Delete Leader and Attach Text to Leader")]
fn then_menu_offers_leader_ops(world: &mut ApplicationWorld) {
    world.expect_text("Add Vertex / Leader");
    world.expect_text("Delete Leader");
    world.expect_text("Attach Text to Leader");
}

#[then("it offers copy, delete and dimension-style commands")]
fn then_menu_offers_copy_delete_style(world: &mut ApplicationWorld) {
    world.expect_text("Copy");
    world.expect_text("Delete");
    world.expect_text("Edit Dimension Style");
}

#[when("I right-click its leader and choose Edit Arrowhead")]
fn when_right_click_and_edit_arrowhead(world: &mut ApplicationWorld) {
    let leaders = active_leaders(world);
    let mid = leader_midpoint_mm(&leaders[0]);
    right_click_sheet_mm(world, mid);
    click_text_wayland(world, "Edit Arrowhead");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a Change Arrowhead window opens with a style dropdown and a confirmation control")]
fn then_change_arrowhead_opens(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(ARROWHEAD_WIN).is_some(),
        "expected Change Arrowhead window open"
    );
    let text = world.window_text(ARROWHEAD_WIN);
    assert!(
        text.contains("Style"),
        "expected Style dropdown, got {text:?}"
    );
    assert!(
        text.contains("OK"),
        "expected confirmation control, got {text:?}"
    );
}

#[when("I open the style dropdown")]
fn when_open_style_dropdown(world: &mut ApplicationWorld) {
    click_label_in_window(world, ARROWHEAD_WIN, "By Style");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("it offers By Style, Open, Blank, Closed, Filled, Flared, Circle and None")]
fn then_dropdown_offers_primary_styles(world: &mut ApplicationWorld) {
    for label in [
        "By Style", "Open", "Blank", "Closed", "Filled", "Flared", "Circle", "None",
    ] {
        world.expect_text(label);
    }
}

#[then("it offers half-arrow variants, dots, Oblique, Origin, Thick Line and datum shapes")]
fn then_dropdown_offers_extended_styles(world: &mut ApplicationWorld) {
    for label in [
        "Filled Half 1",
        "Filled Half 2",
        "Flared Half 1",
        "Flared Half 2",
        "Small Dot",
        "Large Dot",
        "Oblique",
        "Origin",
        "Thick Line",
        "Datum 60 Blank",
        "Datum 60 Filled",
        "Datum 45 Blank",
        "Datum 45 Filled",
    ] {
        world.expect_text(label);
    }
}

#[when("I select Circle and confirm")]
fn when_select_circle_and_confirm(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Circle");
    world.pump(Vec::new());
    click_label_in_window(world, ARROWHEAD_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the window closes")]
fn then_arrowhead_window_closes(_world: &mut ApplicationWorld) {
    assert!(
        window_geometry(ARROWHEAD_WIN).is_none(),
        "expected Change Arrowhead window closed"
    );
}

#[then("the leader end at the view is displayed as a circle")]
fn then_leader_end_is_circle(world: &mut ApplicationWorld) {
    let leaders = active_leaders(world);
    assert_eq!(leaders[0].arrowhead_style, DrawingArrowheadStyle::Circle);
}

#[then("the note and leader remain on the sheet")]
fn then_note_and_leader_remain(world: &mut ApplicationWorld) {
    let leaders = active_leaders(world);
    assert_eq!(leaders.len(), 1);
    world.expect_text(&leaders[0].text);
}

#[given("the user selects the placed leader note")]
fn given_user_selects_placed_leader(world: &mut ApplicationWorld) {
    let leaders = active_leaders(world);
    let mid = leader_midpoint_mm(&leaders[0]);
    click_sheet_mm(world, mid);
}

#[given("a placed leader note is selected")]
fn given_placed_leader_selected(world: &mut ApplicationWorld) {
    assert!(!active_leaders(world).is_empty());
}

#[when("I choose Edit Unit Attributes from its context menu")]
fn when_choose_edit_unit_attributes(world: &mut ApplicationWorld) {
    let leaders = active_leaders(world);
    let mid = leader_midpoint_mm(&leaders[0]);
    right_click_sheet_mm(world, mid);
    click_text_wayland(world, "Edit Unit Attributes");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Edit Unit Attributes dialog opens with Use Standards Notation checked")]
fn then_unit_attrs_opens_standards_checked(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(UNIT_ATTRS_WIN).is_some(),
        "expected Edit Unit Attributes dialog open"
    );
    world.expect_text("Use Standards Notation");
    let leaders = active_leaders(world);
    assert!(leaders[0].unit_attributes.use_standards_notation);
}

#[then("the primary and alternate unit settings are disabled")]
fn then_primary_and_alt_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Primary Units"));
    assert!(!world.run_is_enabled("Alternate Units"));
    assert!(!world.run_is_enabled("Display Style"));
    assert!(!world.run_is_enabled("Precision"));
}

#[then("the current standard is identified")]
fn then_current_standard_identified(world: &mut ApplicationWorld) {
    let text = world.window_text(UNIT_ATTRS_WIN);
    assert!(
        text.contains("Standard:"),
        "expected active standard identification, got {text:?}"
    );
}

#[when("I clear Use Standards Notation")]
fn when_clear_use_standards_notation(world: &mut ApplicationWorld) {
    click_label_in_window(world, UNIT_ATTRS_WIN, "Use Standards Notation");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn unit_attrs_alphas(world: &ApplicationWorld, label: &str) -> Vec<u8> {
    let (pos, size) = window_geometry(UNIT_ATTRS_WIN).expect("Edit Unit Attributes geometry");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let needle = compact(label);
    world
        .frame
        .runs
        .iter()
        .filter(|r| {
            compact(&r.text) == needle
                && (0..2).all(|a| r.center()[a] >= pos[a] && r.center()[a] < max[a])
        })
        .map(|r| r.alpha)
        .collect()
}

#[then("the primary Linear and Decimal controls and primary unit options become enabled")]
fn then_primary_controls_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Primary Units"));
    for label in [
        "Linear",
        "Decimal",
        "Unit String",
        "Leading Zeros",
        "Trailing Zeros",
    ] {
        let alphas = unit_attrs_alphas(world, label);
        assert!(
            alphas.first().copied() == Some(u8::MAX),
            "expected primary {label} enabled, got alphas {alphas:?}"
        );
    }
}

#[then("alternate-unit controls remain disabled while Alternate Units is unchecked")]
fn then_alt_controls_remain_disabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Alternate Units"));
    for label in [
        "Linear",
        "Decimal",
        "Unit String",
        "Leading Zeros",
        "Trailing Zeros",
    ] {
        let alphas = unit_attrs_alphas(world, label);
        assert!(
            alphas.get(1).copied().is_some_and(|a| a < u8::MAX),
            "expected alternate {label} disabled, got alphas {alphas:?}"
        );
    }
    assert!(!world.run_is_enabled("Display Style"));
    assert!(!world.run_is_enabled("Precision"));
}

#[then("the dialog closes and the leader note remains on the sheet")]
fn then_unit_attrs_closes_leader_remains(world: &mut ApplicationWorld) {
    assert!(
        window_geometry(UNIT_ATTRS_WIN).is_none(),
        "expected Edit Unit Attributes dialog closed"
    );
    let leaders = active_leaders(world);
    assert_eq!(leaders.len(), 1);
    world.expect_text(&leaders[0].text);
}
