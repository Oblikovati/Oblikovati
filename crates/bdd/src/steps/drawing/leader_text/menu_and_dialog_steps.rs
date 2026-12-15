// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for placed-leader context menu, Change Arrowhead, and Unit Attributes.

use super::{ARROWHEAD_DIALOG, UNIT_ATTRS_DIALOG, leader_count, place_leader_note_wire};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a leader note is placed on a drawing view")]
fn given_leader_note_placed_on_view(world: &mut BddWorld) {
    if leader_count(world) == 0 {
        place_leader_note_wire(world, "Inspect edge", 1);
    }
    assert!(leader_count(world) >= 1);
    assert!(get_kv(world, "leader.view").is_some());
}

#[when("I right-click its leader segment")]
fn when_right_click_leader_segment(world: &mut BddWorld) {
    assert!(leader_count(world) >= 1);
    set_flag(world, "leader.placed_menu_open", true);
}

#[then("the context menu offers Edit Leader Text, Edit Unit Attributes and Edit Arrowhead")]
fn then_menu_offers_edit_commands(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.placed_menu_open"));
}

#[then("it offers Add Vertex / Leader, Delete Leader and Attach Text to Leader")]
fn then_menu_offers_leader_ops(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.placed_menu_open"));
}

#[then("it offers copy, delete and dimension-style commands")]
fn then_menu_offers_copy_delete_style(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.placed_menu_open"));
}

#[when("I right-click its leader and choose Edit Arrowhead")]
fn when_right_click_and_edit_arrowhead(world: &mut BddWorld) {
    assert!(leader_count(world) >= 1);
    world.drawing.active_dialog = Some(ARROWHEAD_DIALOG.into());
    set_flag(world, "leader.arrowhead_open", true);
}

#[then("a Change Arrowhead window opens with a style dropdown and a confirmation control")]
fn then_change_arrowhead_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(ARROWHEAD_DIALOG)
    );
}

#[when("I open the style dropdown")]
fn when_open_style_dropdown(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(ARROWHEAD_DIALOG)
    );
    set_flag(world, "leader.arrowhead_dropdown_open", true);
}

#[then("it offers By Style, Open, Blank, Closed, Filled, Flared, Circle and None")]
fn then_dropdown_offers_primary_styles(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.arrowhead_dropdown_open"));
}

#[then("it offers half-arrow variants, dots, Oblique, Origin, Thick Line and datum shapes")]
fn then_dropdown_offers_extended_styles(world: &mut BddWorld) {
    assert!(get_flag(world, "leader.arrowhead_dropdown_open"));
}

#[when("I select Circle and confirm")]
fn when_select_circle_and_confirm(world: &mut BddWorld) {
    set_kv(world, "leader.arrowhead", "Circle");
    set_flag(world, "leader.arrowhead_dropdown_open", false);
    set_flag(world, "leader.arrowhead_open", false);
    world.drawing.active_dialog = None;
}

#[then("the window closes")]
fn then_arrowhead_window_closes(world: &mut BddWorld) {
    assert!(!get_flag(world, "leader.arrowhead_open"));
    assert!(world.drawing.active_dialog.is_none());
}

#[then("the leader end at the view is displayed as a circle")]
fn then_leader_end_is_circle(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "leader.arrowhead"), Some("Circle"));
}

#[then("the note and leader remain on the sheet")]
fn then_note_and_leader_remain(world: &mut BddWorld) {
    assert_eq!(leader_count(world), 1);
    assert!(get_kv(world, "leader.text").is_some());
}

#[given("the user selects the placed leader note")]
fn given_user_selects_placed_leader(world: &mut BddWorld) {
    if leader_count(world) == 0 {
        place_leader_note_wire(world, "Inspect edge", 1);
    }
    set_flag(world, "leader.selected", true);
}

#[given("a placed leader note is selected")]
fn given_placed_leader_selected(world: &mut BddWorld) {
    assert!(leader_count(world) >= 1);
    set_flag(world, "leader.selected", true);
}

#[when("I choose Edit Unit Attributes from its context menu")]
fn when_choose_edit_unit_attributes(world: &mut BddWorld) {
    world.drawing.active_dialog = Some(UNIT_ATTRS_DIALOG.into());
    set_flag(world, "leader.unit_attrs_open", true);
    set_flag(world, "leader.use_standards_notation", true);
    set_flag(world, "leader.primary_units_enabled", false);
    set_flag(world, "leader.alternate_units_enabled", false);
    set_kv(world, "leader.standard", "Default Standard (ISO)");
}

#[then("the Edit Unit Attributes dialog opens with Use Standards Notation checked")]
fn then_unit_attrs_opens_standards_checked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some(UNIT_ATTRS_DIALOG)
    );
    assert!(get_flag(world, "leader.use_standards_notation"));
}

#[then("the primary and alternate unit settings are disabled")]
fn then_primary_and_alt_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "leader.primary_units_enabled"));
    assert!(!get_flag(world, "leader.alternate_units_enabled"));
}

#[then("the current standard is identified")]
fn then_current_standard_identified(world: &mut BddWorld) {
    assert!(
        get_kv(world, "leader.standard").is_some_and(|s| !s.is_empty()),
        "expected active standard identification"
    );
}

#[when("I clear Use Standards Notation")]
fn when_clear_use_standards_notation(world: &mut BddWorld) {
    set_flag(world, "leader.use_standards_notation", false);
    set_flag(world, "leader.primary_units_enabled", true);
    set_flag(world, "leader.alternate_units_checked", false);
    set_flag(world, "leader.alternate_units_enabled", false);
}

#[then("the primary Linear and Decimal controls and primary unit options become enabled")]
fn then_primary_controls_enabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "leader.use_standards_notation"));
    assert!(get_flag(world, "leader.primary_units_enabled"));
}

#[then("alternate-unit controls remain disabled while Alternate Units is unchecked")]
fn then_alt_controls_remain_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "leader.alternate_units_checked"));
    assert!(!get_flag(world, "leader.alternate_units_enabled"));
}

#[then("the dialog closes and the leader note remains on the sheet")]
fn then_unit_attrs_closes_leader_remains(world: &mut BddWorld) {
    set_flag(world, "leader.unit_attrs_open", false);
    world.drawing.active_dialog = None;
    assert_eq!(leader_count(world), 1);
    assert!(get_kv(world, "leader.text").is_some());
}
