// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for placed-leader context menu, Change Arrowhead, and Unit Attributes.

use super::{AWAY_MM, NOTE, assert_leader, edge_mm, moved};
use crate::{
    steps::{
        drawing::{
            helpers::{click_menu_item_live, sheet_mm_to_screen},
            panel_fields::{choose_option, open_options},
            view_ui::{click_button_of, panel_offers},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const ARROWHEAD_DIALOG: &str = "Change Arrowhead";
const UNIT_DIALOG: &str = "Edit Unit Attributes";

/// The middle of the line of the leader.
fn leader_on_screen(world: &BddWorld) -> [i16; 2] {
    let half = moved(edge_mm(world), AWAY_MM.map(|by| 0.5 * by));
    sheet_mm_to_screen(world, half)
}

fn choose_in_leader_menu(world: &mut BddWorld, command: &str) {
    let at = leader_on_screen(world);
    world.right_click_at(at).expect("right-click the leader");
    click_menu_item_live(world, command);
}

#[given("a leader note is placed on a drawing view")]
fn given_leader_note_placed_on_view(world: &mut BddWorld) {
    assert_leader(world, NOTE, 1);
}

#[when("I right-click its leader segment")]
fn when_right_click_leader_segment(world: &mut BddWorld) {
    let at = leader_on_screen(world);
    world.right_click_at(at).expect("right-click the leader");
}

#[then("the context menu offers Edit Leader Text, Edit Unit Attributes and Edit Arrowhead")]
fn then_menu_offers_edit_commands(world: &mut BddWorld) {
    let commands = ["Edit Leader Text", "Edit Unit Attributes", "Edit Arrowhead"];
    expect::widget_enabled(world, &commands, true);
}

#[then("it offers Add Vertex / Leader, Delete Leader and Attach Text to Leader")]
fn then_menu_offers_leader_ops(world: &mut BddWorld) {
    let commands = [
        "Add Vertex / Leader",
        "Delete Leader",
        "Attach Text to Leader",
    ];
    expect::text_shown(world, &commands);
}

#[then("it offers copy, delete and dimension-style commands")]
fn then_menu_offers_copy_delete_style(world: &mut BddWorld) {
    expect::text_shown(world, &["Copy", "Delete", "Edit Dimension Style"]);
}

#[when("I right-click its leader and choose Edit Arrowhead")]
fn when_right_click_and_edit_arrowhead(world: &mut BddWorld) {
    choose_in_leader_menu(world, "Edit Arrowhead");
}

#[then("a Change Arrowhead window opens with a style dropdown and a confirmation control")]
fn then_change_arrowhead_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[ARROWHEAD_DIALOG], true);
    expect::text_shown(world, &["Style", "OK"]);
}

#[when("I open the style dropdown")]
fn when_open_style_dropdown(world: &mut BddWorld) {
    open_options(world, "Style");
}

#[then("it offers By Style, Open, Blank, Closed, Filled, Flared, Circle and None")]
fn then_dropdown_offers_primary_styles(world: &mut BddWorld) {
    let styles = [
        "By Style", "Open", "Blank", "Closed", "Filled", "Flared", "Circle", "None",
    ];
    expect::text_shown(world, &styles);
}

#[then("it offers half-arrow variants, dots, Oblique, Origin, Thick Line and datum shapes")]
fn then_dropdown_offers_extended_styles(world: &mut BddWorld) {
    let styles = ["Half", "Dot", "Oblique", "Origin", "Thick Line", "Datum"];
    expect::text_shown(world, &styles);
    open_options(world, "Style");
}

#[when("I select Circle and confirm")]
fn when_select_circle_and_confirm(world: &mut BddWorld) {
    choose_option(world, "Style", "Circle");
    click_button_of(world, ARROWHEAD_DIALOG, "OK");
}

#[then("the window closes")]
fn then_arrowhead_window_closes(world: &mut BddWorld) {
    expect::panel_open(world, &[ARROWHEAD_DIALOG], false);
}

#[then("the leader end at the view is displayed as a circle")]
fn then_leader_end_is_circle(world: &mut BddWorld) {
    // The panel shows the end that the sheet draws.
    choose_in_leader_menu(world, "Edit Arrowhead");
    expect::field_value(world, "Style", "Circle");
    click_button_of(world, ARROWHEAD_DIALOG, "Cancel");
}

#[then("the note and leader remain on the sheet")]
fn then_note_and_leader_remain(world: &mut BddWorld) {
    assert_leader(world, NOTE, 1);
}

#[given("the user selects the placed leader note")]
fn given_user_selects_placed_leader(world: &mut BddWorld) {
    let at = leader_on_screen(world);
    world.click_at(at).expect("click the leader");
}

#[given("a placed leader note is selected")]
fn given_placed_leader_selected(world: &mut BddWorld) {
    expect::label_shown(world, "Selected Text");
}

#[when("I choose Edit Unit Attributes from its context menu")]
fn when_choose_edit_unit_attributes(world: &mut BddWorld) {
    choose_in_leader_menu(world, UNIT_DIALOG);
}

#[then("the Edit Unit Attributes dialog opens with Use Standards Notation checked")]
fn then_unit_attrs_opens_standards_checked(world: &mut BddWorld) {
    expect::panel_open(world, &[UNIT_DIALOG], true);
    expect::widget_checked(world, &["Use Standards Notation"], true);
}

#[then("the primary and alternate unit settings are disabled")]
fn then_primary_and_alt_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Linear", "Decimal", "Alternate Units"], false);
}

#[then("the current standard is identified")]
fn then_current_standard_identified(world: &mut BddWorld) {
    // The blank drawing has the standard of a new drawing.
    expect::field_value(world, "Standard", "ISO");
}

#[when("I clear Use Standards Notation")]
fn when_clear_use_standards_notation(world: &mut BddWorld) {
    click_control(world, "Use Standards Notation");
}

#[then("the primary Linear and Decimal controls and primary unit options become enabled")]
fn then_primary_controls_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Linear", "Decimal", "Unit String"], true);
}

#[then("alternate-unit controls remain disabled while Alternate Units is unchecked")]
fn then_alt_controls_remain_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Alternate Units"], false);
    // The last field stands below the part of the window that is on the screen.
    panel_offers(world, &["Alternate Linear", "Display Style"]);
    expect::widget_enabled(world, &["Display Style"], false);
}

#[then("the dialog closes and the leader note remains on the sheet")]
fn then_unit_attrs_closes_leader_remains(world: &mut BddWorld) {
    expect::panel_open(world, &[UNIT_DIALOG], false);
    assert_leader(world, NOTE, 1);
}
