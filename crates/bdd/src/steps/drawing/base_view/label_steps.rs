// SPDX-License-Identifier: GPL-2.0-only
//! The label of a base view, and the commands that a right-click on the view offers.

use super::{base, edit_base};
use crate::{
    steps::{
        drawing::view_ui::{
            VIEW_PANEL, browser_row, click_button_of, confirm_view_panel, marks, middle,
            place_base_view, view_on_screen,
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const LABEL_SWITCH: &str = "Show View Label";
const LABEL: &str = "VIEW:1 SCALE 1:1";
const TEXT_DIALOG: &str = "Format Text";

#[given("the user places a Front base view on the sheet and confirms it")]
fn place_front_base_and_confirm(world: &mut BddWorld) {
    place_base_view(world, "1:1", false);
}

#[given("the user leaves the base-view label hidden")]
#[given("a base view has no visible label")]
fn verify_base_label_hidden(world: &mut BddWorld) {
    assert!(!base(world).show_label, "expected a hidden label");
    expect::text_absent(world, &[LABEL]);
}

#[when("I edit the base view and enable its label using the visibility control")]
fn edit_base_enable_label(world: &mut BddWorld) {
    edit_base(world);
    expect::widget_checked(world, &[LABEL_SWITCH], false);
    click_control(world, LABEL_SWITCH);
    expect::widget_checked(world, &[LABEL_SWITCH], true);
}

#[then("the label below the base view shows its identifier and scale")]
#[given("a base view has a visible label")]
fn verify_visible_base_label(world: &mut BddWorld) {
    expect::label_shown(world, LABEL);
    let [_, top, _, height] = view_on_screen(world, &base(world).name);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let label = nodes.iter().find(|it| it.name.starts_with("VIEW:1  SCALE"));
    let place = label
        .and_then(|it| it.bounds)
        .expect("a label with a place");
    assert!(
        place[1] >= top + height,
        "{place:?}: expected below the view"
    );
}

#[given("the user edits the base view, enables its label and confirms the change")]
fn edit_enable_label_and_confirm(world: &mut BddWorld) {
    edit_base_enable_label(world);
    confirm_view_panel(world);
}

#[when("I edit the base view and open its label formatting control")]
fn edit_base_open_format_text(world: &mut BddWorld) {
    edit_base(world);
    click_control(world, "Edit View Label");
}

#[then("the Format Text dialog shows view identifier and scale placeholders")]
fn verify_format_text_placeholders(world: &mut BddWorld) {
    expect::panel_open(world, &[TEXT_DIALOG], true);
    expect::field_value(world, "Text", "<View Identifier>");
    expect::field_value(world, "Text", "<Scale>");
}

#[then("it offers text formatting and property controls")]
fn verify_format_text_controls(world: &mut BddWorld) {
    let labels = ["Font", "Size", "Bold", "Italic", "Type", "Property"];
    expect::text_shown(world, &labels);
}

#[when("I cancel the Format Text dialog")]
fn cancel_format_text(world: &mut BddWorld) {
    click_button_of(world, TEXT_DIALOG, "Cancel");
}

#[then("I return to the Drawing View form")]
fn verify_returned_to_drawing_view(world: &mut BddWorld) {
    expect::panel_open(world, &[TEXT_DIALOG], false);
    expect::panel_open(world, &[VIEW_PANEL], true);
}

#[given("a base view is placed on a drawing sheet")]
fn verify_single_base_placed(world: &mut BddWorld) {
    view_on_screen(world, &base(world).name);
}

#[when("I secondary-click the base view")]
fn secondary_click_base_view(world: &mut BddWorld) {
    let base = base(world).name;
    let at = middle(view_on_screen(world, &base));
    world
        .right_click_at(at)
        .unwrap_or_else(|cause| panic!("right-click {base:?} at {at:?}: {cause}"));
}

#[then("its browser entry is selected")]
fn verify_browser_entry_selected(world: &mut BddWorld) {
    let base = base(world).name;
    expect::widget_checked(world, &[&base], true);
    assert!(browser_row(world, &base).checked, "the row of {base:?}");
    assert_eq!(marks(world, "Selected View").len(), 1);
}

#[then("a marking menu offers projected, section, detail, auxiliary and edit view commands")]
fn verify_marking_menu_commands(world: &mut BddWorld) {
    let commands = [
        "Projected View",
        "Section View",
        "Detail View",
        "Auxiliary View",
        "Edit View",
    ];
    expect::text_shown(world, &commands);
}

#[then("a context menu offers alignment, rotation and view label commands")]
fn verify_context_menu_commands(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &["Alignment", "Rotate", "Show View Label", "Edit View Label"],
    );
}
