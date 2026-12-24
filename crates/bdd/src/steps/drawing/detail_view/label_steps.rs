// SPDX-License-Identifier: GPL-2.0-only
//! The steps that change the label and the identifier of a detail (#4434).

use super::{
    BELOW_RIGHT_MM, assert_drawn, assert_fence_letters, details, edit_steps::open_detail,
    last_detail, place_detail,
};
use crate::{
    steps::{
        drawing::{
            canvas_coords::dismiss_widget_with_escape,
            helpers::refresh_drawing_state,
            panel_fields::enter_text,
            view_ui::{VIEW_PANEL, browser_row, confirm_view_panel},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SWITCH: &str = "Show View Label";
const LABEL: &str = "DETAIL A  SCALE 2:1";
const TEXT_DIALOG: &str = "Format Text";

fn switch_label(world: &mut BddWorld, on: bool) {
    expect::widget_checked(world, &[SWITCH], !on);
    click_control(world, SWITCH);
    expect::widget_checked(world, &[SWITCH], on);
}

#[given("the user ensures the detail label is visible")]
#[given("a placed detail view has a visible identifier and scale label")]
fn label_is_shown(world: &mut BddWorld) {
    assert!(last_detail(world).show_label, "expected a shown label");
    expect::label_shown(world, LABEL);
}

#[when("I turn off its label visibility control")]
fn turn_label_off(world: &mut BddWorld) {
    switch_label(world, false);
}

#[when("I turn on label visibility")]
fn turn_label_on(world: &mut BddWorld) {
    switch_label(world, true);
}

#[then("the identifier and scale label beneath the detail disappear")]
#[then("the hidden detail label remains hidden")]
#[given("a drawing sheet contains a placed rectangular detail view with its label hidden")]
fn label_is_hidden(world: &mut BddWorld) {
    refresh_drawing_state(world);
    assert!(!last_detail(world).show_label, "expected a hidden label");
    expect::text_absent(world, &[LABEL]);
}

#[then("the detail geometry remains visible")]
#[then("the clipped detail geometry remains in place")]
fn curves_stay(world: &mut BddWorld) {
    assert_drawn(world, &last_detail(world));
}

#[then("the lettered fence remains visible on the parent")]
fn fence_stays(world: &mut BddWorld) {
    assert_fence_letters(world, "A", 1);
}

#[given("the user edits the detail, turns off label visibility and confirms")]
fn hide_label(world: &mut BddWorld) {
    open_detail(world);
    turn_label_off(world);
    confirm_view_panel(world);
}

#[when("I choose the label formatting control")]
fn open_label_text(world: &mut BddWorld) {
    click_control(world, "Edit View Label");
}

#[then("a separate Format Text dialog opens")]
fn text_dialog_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[TEXT_DIALOG], true);
}

#[then("it shows a text editing area with view identifier and parent sheet reference fields")]
fn text_has_fields(world: &mut BddWorld) {
    expect::field_value(world, "Text", "<View Identifier>");
    // The label of a detail has no reference to the sheet of its parent (#4434).
    expect::field_value(world, "Text", "<Parent Sheet>");
}

#[then("it offers font, size, emphasis and alignment controls")]
fn dialog_has_style(world: &mut BddWorld) {
    expect::text_shown(world, &["Font", "Size", "Bold", "Italic", "Paragraph"]);
}

#[then("it shows Type, Source, Property and Precision selectors")]
fn dialog_has_selectors(world: &mut BddWorld) {
    expect::text_shown(world, &["Type", "Source", "Property", "Precision"]);
}

#[when("I press Escape in Format Text")]
fn press_escape(world: &mut BddWorld) {
    dismiss_widget_with_escape(world, "dialog", TEXT_DIALOG);
}

#[then("the Format Text dialog closes")]
fn text_dialog_closes(world: &mut BddWorld) {
    expect::panel_open(world, &[TEXT_DIALOG], false);
}

#[then("the Drawing View editor remains open")]
fn editor_stays(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], true);
}

#[given(
    "the user edits the detail, sets its identifier to D, turns off label visibility and confirms"
)]
fn rename_and_hide(world: &mut BddWorld) {
    open_detail(world);
    enter_text(world, "View Identifier", "D");
    turn_label_off(world);
    confirm_view_panel(world);
}

#[given(expr = "a placed rectangular detail view has identifier {string} and a hidden label")]
fn has_identifier_and_no_label(world: &mut BddWorld, letter: String) {
    label_is_hidden(world);
    assert_fence_letters(world, &letter, 1);
}

#[when(expr = "I change the view identifier to {string}")]
fn change_identifier(world: &mut BddWorld, letter: String) {
    enter_text(world, "View Identifier", &letter);
}

#[then(expr = "the parent fence callout shows {string}")]
fn fence_shows(world: &mut BddWorld, letter: String) {
    assert_fence_letters(world, &letter, 1);
}

#[then(expr = "the detail view label shows {string} and its scale")]
fn label_shows(world: &mut BddWorld, title: String) {
    expect::label_shown(world, &format!("{title}  SCALE 2:1"));
}

#[then(expr = "the detail view browser entry shows {string}")]
fn browser_shows(world: &mut BddWorld, letter: String) {
    assert_eq!(browser_row(world, &letter).name.trim(), letter);
}

fn rename(world: &mut BddWorld, letter: &str) {
    open_detail(world);
    enter_text(world, "View Identifier", letter);
    confirm_view_panel(world);
}

#[given("the user edits the circular detail and sets its identifier to C")]
fn rename_circular(world: &mut BddWorld) {
    rename(world, "C");
}

#[given(
    "the user creates a second detail on the parent with a rectangular fence and sets its identifier to E"
)]
fn place_second_with_letter(world: &mut BddWorld) {
    place_detail(world, "Rectangular", BELOW_RIGHT_MM);
    rename(world, "E");
}

#[given(expr = "a drawing sheet contains a circular detail view named {string}")]
#[given(expr = "the sheet contains a separate rectangular detail view named {string}")]
fn detail_is_named(world: &mut BddWorld, letter: String) {
    assert_eq!(details(world).len(), 2, "the details of the sheet");
    assert_fence_letters(world, &letter, 1);
}

#[when(expr = "I edit the rectangular detail view identifier to {string}")]
fn edit_identifier(world: &mut BddWorld, letter: String) {
    open_detail(world);
    enter_text(world, "View Identifier", &letter);
}

#[then("the editor closes without a visible duplicate-name warning")]
fn editor_closes(world: &mut BddWorld) {
    expect::panel_open(world, &[VIEW_PANEL], false);
    expect::text_absent(world, &["duplicate", "already"]);
}

#[then(expr = "both detail view labels show identifier {string}")]
fn labels_show(world: &mut BddWorld, letter: String) {
    refresh_drawing_state(world);
    let title = format!("DETAIL {letter}");
    let labels: Vec<_> = details(world).into_iter().map(|it| it.label).collect();
    let is_same = labels.iter().all(|label| label.starts_with(&title));
    assert!(
        labels.len() == 2 && is_same,
        "expected {title:?} two times: {labels:?}"
    );
}

#[then(expr = "both parent fence callouts show identifier {string}")]
fn fences_show(world: &mut BddWorld, letter: String) {
    assert_fence_letters(world, &letter, 2);
}

#[then("the browser retains separate entries for both details")]
fn browser_has_both(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_row = |node: &&crate::a11y::A11yNode| node.role == "tree item" && node.name == "C";
    assert_eq!(
        nodes.iter().filter(is_row).count(),
        2,
        "the rows with the letter C"
    );
}
