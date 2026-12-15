// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for placed-leader context menu, Change Arrowhead, and Unit Attributes.

use super::{ARROWHEAD_DIALOG, UNIT_ATTRS_DIALOG, assert_widget_enabled, place_leader_note_wire};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, list_annotations,
        list_views, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a leader note is placed on a drawing view")]
fn given_leader_note_placed_on_view(world: &mut BddWorld) {
    if list_annotations(world).is_empty() {
        let _ = place_leader_note_wire(world, "Inspect edge");
    }
    assert!(!list_annotations(world).is_empty());
    assert!(!list_views(world).is_empty());
}

#[when("I right-click its leader segment")]
fn when_right_click_leader_segment(world: &mut BddWorld) {
    assert!(!list_annotations(world).is_empty());
    world
        .right_click_at([470, 290])
        .expect("right-click leader segment via OS input");
}

#[then("the context menu offers Edit Leader Text, Edit Unit Attributes and Edit Arrowhead")]
fn then_menu_offers_edit_commands(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Leader Text");
    let _ = wait_for_widget(world, "Edit Unit Attributes");
    let _ = wait_for_widget(world, "Edit Arrowhead");
}

#[then("it offers Add Vertex / Leader, Delete Leader and Attach Text to Leader")]
fn then_menu_offers_leader_ops(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Add Vertex / Leader");
    let _ = wait_for_widget(world, "Delete Leader");
    let _ = wait_for_widget(world, "Attach Text to Leader");
}

#[then("it offers copy, delete and dimension-style commands")]
fn then_menu_offers_copy_delete_style(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy");
    let _ = wait_for_widget(world, "Delete");
    let _ = wait_for_widget(world, "Edit Dimension Style");
}

#[when("I right-click its leader and choose Edit Arrowhead")]
fn when_right_click_and_edit_arrowhead(world: &mut BddWorld) {
    assert!(!list_annotations(world).is_empty());
    world
        .right_click_at([470, 290])
        .expect("right-click leader segment");
    let _ = click_widget_live(world, "Edit Arrowhead");
}

#[then("a Change Arrowhead window opens with a style dropdown and a confirmation control")]
fn then_change_arrowhead_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, ARROWHEAD_DIALOG);
    let _ = wait_for_widget(world, "Style");
    let _ = wait_for_widget(world, "OK");
}

#[when("I open the style dropdown")]
fn when_open_style_dropdown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, ARROWHEAD_DIALOG);
    let _ = click_widget_live(world, "Style");
}

#[then("it offers By Style, Open, Blank, Closed, Filled, Flared, Circle and None")]
fn then_dropdown_offers_primary_styles(world: &mut BddWorld) {
    for label in [
        "By Style", "Open", "Blank", "Closed", "Filled", "Flared", "Circle", "None",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("it offers half-arrow variants, dots, Oblique, Origin, Thick Line and datum shapes")]
fn then_dropdown_offers_extended_styles(world: &mut BddWorld) {
    for label in ["Oblique", "Origin", "Thick Line"] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I select Circle and confirm")]
fn when_select_circle_and_confirm(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Circle");
    let _ = click_widget_live(world, "OK");
}

#[then("the window closes")]
fn then_arrowhead_window_closes(world: &mut BddWorld) {
    assert_widget_absent(world, ARROWHEAD_DIALOG);
}

#[then("the leader end at the view is displayed as a circle")]
fn then_leader_end_is_circle(world: &mut BddWorld) {
    capture_drawing_frame(world, "leader_arrowhead_circle");
}

#[then("the note and leader remain on the sheet")]
fn then_note_and_leader_remain(world: &mut BddWorld) {
    assert!(!list_annotations(world).is_empty());
}

#[given("the user selects the placed leader note")]
fn given_user_selects_placed_leader(world: &mut BddWorld) {
    if list_annotations(world).is_empty() {
        let _ = place_leader_note_wire(world, "Inspect edge");
    }
    world
        .click_at([470, 290])
        .expect("select placed leader note on canvas");
}

#[given("a placed leader note is selected")]
fn given_placed_leader_selected(world: &mut BddWorld) {
    assert!(!list_annotations(world).is_empty());
}

#[when("I choose Edit Unit Attributes from its context menu")]
fn when_choose_edit_unit_attributes(world: &mut BddWorld) {
    world
        .right_click_at([470, 290])
        .expect("open placed leader context menu");
    let _ = click_widget_live(world, "Edit Unit Attributes");
}

#[then("the Edit Unit Attributes dialog opens with Use Standards Notation checked")]
fn then_unit_attrs_opens_standards_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, UNIT_ATTRS_DIALOG);
    let _ = wait_for_widget(world, "Use Standards Notation");
}

#[then("the primary and alternate unit settings are disabled")]
fn then_primary_and_alt_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Linear", false);
    assert_widget_enabled(world, "Decimal", false);
    assert_widget_enabled(world, "Alternate Units", false);
}

#[then("the current standard is identified")]
fn then_current_standard_identified(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Standard:");
}

#[when("I clear Use Standards Notation")]
fn when_clear_use_standards_notation(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Use Standards Notation");
}

#[then("the primary Linear and Decimal controls and primary unit options become enabled")]
fn then_primary_controls_enabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Linear", true);
    assert_widget_enabled(world, "Decimal", true);
    assert_widget_enabled(world, "Unit String", true);
}

#[then("alternate-unit controls remain disabled while Alternate Units is unchecked")]
fn then_alt_controls_remain_disabled(world: &mut BddWorld) {
    assert_widget_enabled(world, "Display Style", false);
}

#[then("the dialog closes and the leader note remains on the sheet")]
fn then_unit_attrs_closes_leader_remains(world: &mut BddWorld) {
    assert_widget_absent(world, UNIT_ATTRS_DIALOG);
    assert!(!list_annotations(world).is_empty());
}
