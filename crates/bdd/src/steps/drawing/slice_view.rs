// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/slice-view/slice-view.feature` (#4434).

use super::{
    helpers::list_views,
    view_sketch_ui::click_in_view,
    view_ui::{start_view_command, view_of_kind},
};
use crate::{
    steps::{expect, shell::shared::click_control},
    world::BddWorld,
};
use cucumber::{given, then, when};

const PANEL: &str = "Slice";
const WHOLE_PART: &str = "Slice The Whole Part";
const SELECT_VIEW: &str = "Select the view to slice";
const SELECT_SKETCH: &str = "Select a view sketch in a related view";

#[when("I start Slice from Place Views without a selection")]
fn start_slice(world: &mut BddWorld) {
    start_view_command(world, "Slice");
}

#[then("the software prompts me to select the view to slice")]
fn prompts_for_view(world: &mut BddWorld) {
    expect::status(world, &[SELECT_VIEW]);
    expect::panel_open(world, &[PANEL], false);
}

#[then("the Slice form opens")]
fn form_opens(world: &mut BddWorld) {
    expect::panel_open(world, &[PANEL], true);
}

#[then("the software prompts for a view sketch in a related view")]
#[then("the software still requests a view sketch in a related view")]
fn prompts_for_sketch(world: &mut BddWorld) {
    expect::status(world, &[SELECT_SKETCH]);
}

/// The field that waits for a click shows that nothing is selected.
#[then("Select Sketch is active under Slice Line Geometry")]
fn sketch_field_waits(world: &mut BddWorld) {
    expect::text_shown(world, &["Slice Line Geometry", "Select Sketch"]);
    expect::status(world, &[SELECT_SKETCH]);
}

#[then("Slice The Whole Part is unchecked")]
fn whole_part_is_off(world: &mut BddWorld) {
    expect::widget_checked(world, &[WHOLE_PART], false);
}

#[given("the user starts Slice from Place Views and selects the base view")]
fn start_on_base(world: &mut BddWorld) {
    start_slice(world);
    prompts_for_view(world);
    let base = view_of_kind(world, "base").name;
    click_in_view(world, &base, [0.5, 0.5]);
    form_opens(world);
}

#[given("the Slice form is open and no slice-line sketch has been accepted")]
fn form_has_no_sketch(world: &mut BddWorld) {
    form_opens(world);
    prompts_for_sketch(world);
    expect::widget_enabled(world, &["OK"], false);
}

#[then("no Slice entry is added to the selected view")]
fn no_slice_entry(world: &mut BddWorld) {
    expect::browser_rows(world, &["Slice1"], false);
    assert_eq!(list_views(world).len(), 1, "the base view only");
}

#[when("I enable Slice The Whole Part")]
fn enable_whole_part(world: &mut BddWorld) {
    click_control(world, WHOLE_PART);
    expect::widget_checked(world, &[WHOLE_PART], true);
}
