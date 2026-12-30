// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the options for a new dimension: `sketch/dimension-settings` 01 to 04 and 18.
//! The Sketch Options panel of the application has the Constraint Settings of the scenarios.

use super::{annotation, line_tool, ops, round_tool};
use crate::{
    steps::{drawing::panel_fields::choose_option, expect, sketch::pick},
    world::BddWorld,
};
use cucumber::{given, then, when};

const PANEL: &str = "Sketch Options";
const EDIT: &str = "Edit Dimension When Created";
const TYPED: &str = "Create Dimensions From Typed Sizes";
const OVER_CONSTRAINED: &str = "Over-Constrained Dimension";
const EDITOR: &str = "Edit Dimension : d28";

fn is_open(world: &BddWorld) -> bool {
    world.find_widget(EDIT).is_ok()
}

fn open(world: &mut BddWorld) {
    if is_open(world) {
        return;
    }
    round_tool::leave(world);
    pick::right_click(world, pick::Target::Empty);
    annotation::choose_row(world, "Sketch Options...");
    expect::panel_open(world, &[PANEL], true);
}

fn accept(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
    expect::panel_open(world, &[PANEL], false);
}

fn set_edit(world: &mut BddWorld, is_on: bool) {
    open(world);
    let box_ = world.find_widget(EDIT).expect("the option");
    if box_.checked != is_on {
        ops::click_ui(world, EDIT);
    }
    edit_is(world, is_on);
}

fn edit_is(world: &BddWorld, is_on: bool) {
    expect::widget_checked(world, &[EDIT], is_on);
}

#[given("Constraint Settings > General is open")]
fn panel_is_open(world: &mut BddWorld) {
    open(world);
}

#[given(
    "the user has accepted the preferences Edit dimension when created and Create dimensions from input values checked and Warn of overconstrained condition selected"
)]
fn first_preferences(world: &mut BddWorld) {
    set_edit(world, true);
    other_options_are_kept(world);
    choose_option(world, OVER_CONSTRAINED, "Warn");
    warning_is_kept(world);
    accept(world);
}

#[given("Constraint Settings > General shows Edit dimension when created checked")]
fn edit_is_on_at_first(world: &mut BddWorld) {
    open(world);
    edit_is(world, true);
}

#[when("the user enable Edit dimension when created and accept")]
#[when("the user check Edit dimension when created and accept")]
fn accept_on(world: &mut BddWorld) {
    set_edit(world, true);
    accept(world);
}

#[given("the user has accepted Edit dimension when created unchecked")]
#[when("the user disable Edit dimension when created and accept")]
#[when("the user clear Edit dimension when created and accept")]
fn accept_off(world: &mut BddWorld) {
    set_edit(world, false);
    accept(world);
}

#[when("the user clear Edit dimension when created")]
fn clear_only(world: &mut BddWorld) {
    set_edit(world, false);
}

#[when("the user reopen Constraint Settings > General")]
#[when("the user reopen Constraint Settings")]
fn reopen(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], false);
    open(world);
}

#[then("Edit dimension when created is checked")]
fn edit_is_on(world: &mut BddWorld) {
    edit_is(world, true);
}

#[then("Edit dimension when created is unchecked")]
#[then("Edit dimension when created remains unchecked")]
fn edit_is_off(world: &mut BddWorld) {
    edit_is(world, false);
}

#[then("the checked setting is restored")]
fn edit_is_on_again(world: &mut BddWorld) {
    open(world);
    edit_is(world, true);
}

#[then("Create dimensions from input values remains checked")]
fn other_options_are_kept(world: &mut BddWorld) {
    expect::widget_checked(world, &[TYPED], true);
}

#[then("Warn of overconstrained condition remains selected")]
fn warning_is_kept(world: &mut BddWorld) {
    expect::field_value(world, OVER_CONSTRAINED, "Warn");
}

#[given("the separate circle is available for dimensioning")]
fn circle_without_size(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 1);
    annotation::absent(world, "6");
}

#[when("the user place a circle diameter dimension")]
#[when("the user place a diameter annotation")]
fn place_diameter(world: &mut BddWorld) {
    let circle = [pick::Target::CirclePerimeter];
    line_tool::select(world, &circle);
    pick::click(world, pick::Target::Empty);
}

#[then("the dimension value editor opens when the annotation is placed")]
fn editor_opens(world: &mut BddWorld) {
    expect::text_shown(world, &[EDITOR]);
}

#[then("the diameter annotation is placed without automatically opening the value editor")]
#[then("the 6 mm annotation appears without opening a value editor")]
fn placed_without_editor(world: &mut BddWorld) {
    annotation::shown(world, &["6"]);
    round_tool::editor_closed(world);
}

#[when("the user press Escape and then Undo")]
fn escape_then_undo(world: &mut BddWorld) {
    annotation::escape(world, 2);
    ops::undo(world);
}

#[then("the placed annotation disappears")]
fn annotation_is_gone(world: &mut BddWorld) {
    annotation::absent(world, "6");
}

#[when("the user check it, accept and place the same circle diameter again")]
fn place_again(world: &mut BddWorld) {
    accept_on(world);
    place_diameter(world);
}

#[then("the dimension is accepted and the command ends")]
fn accepted(world: &mut BddWorld) {
    annotation::shown(world, &["6"]);
    expect::text_absent(world, &[EDITOR]);
    expect::panel_open(world, &["General Dimension"], false);
}
