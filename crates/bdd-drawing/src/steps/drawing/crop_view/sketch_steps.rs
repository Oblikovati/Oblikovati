// SPDX-License-Identifier: GPL-2.0-only
//! A crop with a sketch of the view (#4434).

use super::{SELECT_VIEW, assert_cropped, projected, start_crop};
use crate::{
    steps::{
        drawing::{
            helpers::{click_dialog_button_live, click_menu_item_live, list_views},
            view_sketch_ui::{
                FIRST_SKETCH, cropped_views, finish, make_sketch, right_click_row, select_row,
                sketch_is_open,
            },
            view_ui::{assert_nested, wait_for_marks},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const NOTICE: &str = "Drawing View";
const NO_PROFILE: &str = "The view does not contain a sketch with a closed profile";

#[given(
    "the user creates a sketch owned by the projected view, draws one open line and finishes the sketch"
)]
fn make_line(world: &mut BddWorld) {
    let view = projected(world);
    make_sketch(world, &view, "Line", [[0.2, 0.4], [0.8, 0.6]]);
}

#[given(
    "the user creates a sketch owned by the projected view, draws one circle enclosing part of the view and finishes the sketch"
)]
fn make_circle(world: &mut BddWorld) {
    let view = projected(world);
    make_sketch(world, &view, "Circle", [[0.4, 0.5], [0.6, 0.5]]);
}

#[given("a drawing view has a view-owned sketch and no closed profile")]
#[given("a placed view has a finished view-owned sketch containing one closed circle")]
fn sketch_is_below_view(world: &mut BddWorld) {
    let view = projected(world);
    assert_nested(world, FIRST_SKETCH, &view);
}

/// The curves of the view go out of the circle on two sides or more.
#[given("the circle encloses part of the view")]
fn circle_is_in_view(world: &mut BddWorld) {
    select_row(world, FIRST_SKETCH);
    let view = projected(world);
    let [x, _, width, _] = wait_for_marks(world, "Selected Item", 1)[0];
    let [left, _, full, _] = crate::steps::drawing::view_ui::view_on_screen(world, &view);
    assert!(
        x > left && x + width < left + full,
        "{x}, {width} in {left}, {full}"
    );
}

#[when("I select that sketch in the drawing browser")]
#[when("I select the sketch in the drawing browser")]
fn select_sketch(world: &mut BddWorld) {
    select_row(world, FIRST_SKETCH);
}

#[then("an informational message says the view does not contain a sketch with a closed profile")]
fn message_is_shown(world: &mut BddWorld) {
    expect::text_shown(world, &[NOTICE, NO_PROFILE]);
}

#[when("I acknowledge the message")]
fn acknowledge(world: &mut BddWorld) {
    // The assembly area shares this step text; Cucumber binds one function (#4302).
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return crate::steps::assembly::shared_dialog::acknowledge_assembly_notice(world);
    }
    click_dialog_button_live(world, "OK");
}

#[then("the drawing remains visible")]
fn drawing_is_visible(world: &mut BddWorld) {
    // The scenarios of the browser share this step text, and their drawing has no view (#4404).
    if crate::steps::shell::browser_tree::has_blank_drawing(world) {
        return crate::steps::shell::browser_tree::expect_sheet(world);
    }
    expect::dialog_absent(world, NOTICE);
    assert_eq!(list_views(world).len(), 2, "the two views");
    assert_eq!(cropped_views(world), 0, "no crop");
}

#[then("the view immediately displays only the portion inside the circle")]
#[given("a drawing view has a crop created from a circular view sketch")]
#[then("the drawing returns with the view still cropped")]
fn view_is_cropped(world: &mut BddWorld) {
    assert_cropped(world);
}

#[then("the software prompts for another view or view sketch")]
fn prompts_for_next(world: &mut BddWorld) {
    start_prompt(world);
}

fn start_prompt(world: &BddWorld) {
    expect::status(world, &[SELECT_VIEW]);
}

#[given("the user selects that sketch in the browser and starts Crop")]
fn crop_with_sketch(world: &mut BddWorld) {
    select_row(world, FIRST_SKETCH);
    start_crop(world);
    start_prompt(world);
}

/// The rows of a view are open from the start.
#[when("I expand the Crop entry in the drawing browser")]
fn expand_crop(world: &mut BddWorld) {
    let _ = crate::steps::drawing::view_ui::browser_row(world, super::ENTRY);
}

#[then("its source sketch appears beneath it")]
fn sketch_is_below_crop(world: &mut BddWorld) {
    assert_nested(world, FIRST_SKETCH, super::ENTRY);
}

#[when("I choose Edit from the sketch context menu")]
fn edit_sketch(world: &mut BddWorld) {
    right_click_row(world, FIRST_SKETCH);
    click_menu_item_live(world, "Edit Sketch");
}

#[then("the sketch environment opens and shows the circular boundary")]
fn sketch_shows_circle(world: &mut BddWorld) {
    let view = projected(world);
    sketch_is_open(world, &view);
    let [_, _, width, height] = wait_for_marks(world, "Sketch Curve", 1)[0];
    assert!((width - height).abs() <= 2, "{width} x {height}: a circle");
}

#[when("I finish the sketch")]
fn finish_sketch(world: &mut BddWorld) {
    finish(world);
    wait_for_marks(world, "Sketch Curve", 0);
}
