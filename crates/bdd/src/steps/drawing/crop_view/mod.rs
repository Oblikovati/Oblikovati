// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/crop-view/crop-view.feature` (#4434).

mod sketch_steps;

use crate::{
    steps::{
        drawing::{
            frame_probe::green_part,
            helpers::{click_menu_item_live, wait_for_widget},
            projected_view,
            view_sketch_ui::{click_in_view, cropped_views, right_click_row},
            view_ui::{
                assert_nested, start_view_command, view_of_kind, view_on_screen, wait_for_marks,
            },
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const ENTRY: &str = "Crop";
const CUT_LINES: &str = "Display Crop Cut Lines";
const SELECTED: &str = "Selected Item";
const SELECT_VIEW: &str = "Select a view or view sketch";
const FIRST: &str = "Select first corner of the crop";
const SECOND: &str = "Select second corner of the crop";
/// The corners of the rectangle, as parts of the view: it contains the left part of the view.
const CORNERS: [[f64; 2]; 2] = [[-0.1, -0.2], [0.6, 1.2]];
/// The rows of pixels that a line and its place on the screen can differ.
const REACH_PX: i16 = 3;

fn projected(world: &BddWorld) -> String {
    view_of_kind(world, "projected").name
}

/// The view shows curves only inside the boundary, and the boundary cuts them.
fn assert_cropped(world: &mut BddWorld) {
    let view = projected(world);
    assert_nested(world, ENTRY, &view);
    assert_eq!(cropped_views(world), 1, "one view with a crop");
    right_click_row(world, ENTRY);
    let [left, top, width, height] = wait_for_marks(world, SELECTED, 1)[0];
    world.tap_key("Escape").expect("close the menu");
    let [x, y, w, h] = view_on_screen(world, &view);
    let shown = format!(
        "view {:?} in {:?}",
        [x, y, w, h],
        [left, top, width, height]
    );
    let gaps = [
        x - left,
        y - top,
        left + width - x - w,
        top + height - y - h,
    ];
    assert!(gaps.iter().all(|gap| *gap >= -REACH_PX), "{shown}");
    assert!(gaps.iter().any(|gap| *gap <= REACH_PX), "{shown}: a cut");
}

#[given("the user places an aligned projected view beside the base view")]
fn place_projected(world: &mut BddWorld) {
    projected_view::place_beside(world);
}

#[when("I start Crop from Place Views with no view or sketch selected")]
#[when("I start Crop")]
fn start_crop(world: &mut BddWorld) {
    start_view_command(world, "Crop");
}

#[then("the software prompts for the first rectangle corner")]
fn prompts_for_first(world: &mut BddWorld) {
    expect::status(world, &[FIRST]);
}

#[when("I click the first corner beside a portion of the view")]
fn click_first(world: &mut BddWorld) {
    let view = projected(world);
    click_in_view(world, &view, CORNERS[0]);
}

#[then("the software prompts for the second rectangle corner")]
fn prompts_for_second(world: &mut BddWorld) {
    expect::status(world, &[SECOND]);
}

#[when("I click the opposite corner so the rectangle encloses part of the view")]
fn click_second(world: &mut BddWorld) {
    let view = projected(world);
    click_in_view(world, &view, CORNERS[1]);
}

/// The command asks for the next view at once.
#[then("the command completes without a separate confirmation form")]
fn completes_without_form(world: &mut BddWorld) {
    expect::status(world, &[SELECT_VIEW]);
    expect::dialog_open(world, false);
}

#[then("only the part of the selected view inside the rectangle is displayed")]
#[given("the drawing view has a rectangular crop")]
#[then("the view remains cropped")]
fn view_is_cropped(world: &mut BddWorld) {
    assert_cropped(world);
}

#[then("a Crop entry appears beneath that view in the drawing browser")]
#[then("a Crop entry appears beneath the view in the drawing browser")]
fn entry_is_below_view(world: &mut BddWorld) {
    let view = projected(world);
    assert_nested(world, ENTRY, &view);
}

/// `view_on_screen` refuses a view without curves.
#[then("the other placed views remain visible")]
fn others_are_visible(world: &mut BddWorld) {
    let base = view_of_kind(world, "base");
    assert_eq!(base.crop_count, 0, "the base view has no crop");
    let [_, _, width, height] = view_on_screen(world, &base.name);
    assert!(width > 0 && height > 0, "{width} x {height}");
}

#[given(
    "the user starts Crop, selects the projected view and places a rectangular boundary enclosing part of that view"
)]
fn place_rectangle(world: &mut BddWorld) {
    start_crop(world);
    expect::status(world, &[SELECT_VIEW]);
    let view = projected(world);
    click_in_view(world, &view, [0.5, 0.5]);
    prompts_for_first(world);
    click_first(world);
    prompts_for_second(world);
    click_second(world);
    completes_without_form(world);
}

#[when("I open the context menu on its Crop browser entry")]
#[when("I reopen the context menu on the Crop entry")]
fn open_menu(world: &mut BddWorld) {
    right_click_row(world, ENTRY);
}

#[then("the rectangular crop boundary is highlighted in green")]
fn boundary_is_green(world: &mut BddWorld) {
    let [x, y, width, height] = wait_for_marks(world, SELECTED, 1)[0];
    for place in [[x, y, width, 0], [x, y + height, width, 0]] {
        let part = green_part(world, place);
        assert!(part > 0.8, "{place:?}: green on {part:.2} of the line");
    }
}

#[then("the menu offers Repeat Crop, Display Crop Cut Lines and Edit View Annotation Style")]
fn menu_offers(world: &mut BddWorld) {
    for row in ["Repeat Crop", CUT_LINES, "Edit View Annotation Style"] {
        let _ = wait_for_widget(world, row);
    }
}

#[given("the user enables Display Crop Cut Lines on the Crop entry if it is not already enabled")]
fn enable_cut_lines(world: &mut BddWorld) {
    open_menu(world);
    if wait_for_widget(world, CUT_LINES).checked {
        world.tap_key("Escape").expect("close the menu");
    } else {
        click_menu_item_live(world, CUT_LINES);
    }
}

#[given("Display Crop Cut Lines is checked in the Crop entry context menu")]
fn cut_lines_are_on(world: &mut BddWorld) {
    open_menu(world);
    expect::widget_checked(world, &[CUT_LINES], true);
}

#[when("I choose Display Crop Cut Lines")]
fn choose_cut_lines(world: &mut BddWorld) {
    click_menu_item_live(world, CUT_LINES);
}

#[then("Display Crop Cut Lines is unchecked")]
fn cut_lines_are_off(world: &mut BddWorld) {
    expect::widget_checked(world, &[CUT_LINES], false);
    world.tap_key("Escape").expect("close the menu");
}
