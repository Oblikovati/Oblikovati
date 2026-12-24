// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a settled observation confirms no line type dialog is visible")]
fn settled_no_lt_dialog_visible(_world: &mut BddWorld) {
    expect::not_implemented("a settled observation confirms no line type dialog is visible");
}

#[given("the user selects the upper line, applies Dashed and opens Select Line Type through Other")]
fn select_upper_line_dashed_open_select_lt(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[given(
    "the line type browser starts in a disposable copy of `fixtures/cad/geometry-format/browser-environment`"
)]
fn browser_starts_in_disposable_copy(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-format/browser-environment");
}

#[given("a disposable copy of `fixtures/cad/geometry-format/browser-environment` is available")]
fn disposable_browser_env_available(world: &mut BddWorld) {
    ops::open_fixture(world, "fixtures/cad/geometry-format/browser-environment");
}

#[when("the user click Load and then Browse")]
#[when("the user clicks Load and then Browse")]
fn click_load_then_browse(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the line type definition selector shows the available LIN files")]
fn selector_shows_lin_files(_world: &mut BddWorld) {
    expect::not_implemented("the line type definition selector shows the available LIN files");
}

#[then("the filename field initially shows acadiso")]
fn filename_initially_shows_acadiso(_world: &mut BddWorld) {
    expect::not_implemented("the filename field initially shows acadiso");
}

#[then("Load Line Types returns with no available row selected and OK disabled")]
fn load_returns_no_selection_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented(
        "Load Line Types returns with no available row selected and OK disabled",
    );
}

#[when("the user navigates the definition selector to the disposable folder")]
fn navigate_selector_to_disposable_folder(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the selector shows `acadiso.lin` and `scenario-lines.lin`")]
fn selector_shows_both_lin_files(_world: &mut BddWorld) {
    expect::not_implemented("the selector shows `acadiso.lin` and `scenario-lines.lin`");
}

#[when("the user clicks Cancel without opening a definition file")]
fn clicks_cancel_without_opening(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[given(
    "the user selects the upper line, applies Dashed and 0.61 mm, and leaves its color at Default"
)]
fn select_upper_line_dashed_061_default(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the user opens Format line type Other, clicks Load and then Browse")]
fn open_other_load_browse(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user select the candidate definition file and click Open")]
fn select_candidate_lin_and_open(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("Load Line Types shows the available definitions with OK disabled")]
fn load_shows_definitions_ok_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Load Line Types shows the available definitions with OK disabled");
}

#[when("the user select CENTER")]
fn user_select_center(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user cancel Load Line Types and cancel Select Line Type")]
#[when("the user cancel both dialogs")]
fn cancel_load_and_select_dialogs(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[when("the user expand Format for the still-selected upper line")]
fn expand_format_still_selected_upper_line(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its properties remain Dashed, Default color and 0.61 mm")]
fn properties_remain_dashed_default_061(_world: &mut BddWorld) {
    expect::not_implemented("its properties remain Dashed, Default color and 0.61 mm");
}

#[given(
    "`fixtures/cad/geometry-format/inventory-candidate.lin` is available as the definition file"
)]
fn inventory_candidate_available(world: &mut BddWorld) {
    ops::open_fixture(
        world,
        "fixtures/cad/geometry-format/inventory-candidate.lin",
    );
}

#[given("the user selects the upper line and opens Format line type Other")]
fn select_upper_line_open_other(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[given("Select Line Type is open with By Layer at the top")]
fn select_lt_open_by_layer_top(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user page its scrollbar through the middle to the bottom")]
fn page_select_lt_to_bottom(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("its last row is Double Dash Triple Dot")]
fn select_lt_last_row_double_dash_triple_dot(_world: &mut BddWorld) {
    expect::not_implemented("its last row is Double Dash Triple Dot");
}

#[then("the current fixture list has no BORDER row")]
fn select_lt_has_no_border(_world: &mut BddWorld) {
    expect::not_implemented("the current fixture list has no BORDER row");
}

#[when("the user clicks Load, browses to the candidate definition file and opens it")]
fn clicks_load_browses_candidate_opens(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[when("the user pages the available list to its end")]
fn pages_available_list_to_end(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Format");
}

#[then("the definition inventory extends through ACAD_ISO15W100")]
fn inventory_extends_through_acad_iso(_world: &mut BddWorld) {
    expect::not_implemented("the definition inventory extends through ACAD_ISO15W100");
}

#[then("OK remains disabled because no definition is selected")]
fn ok_remains_disabled_no_selection(_world: &mut BddWorld) {
    expect::not_implemented("OK remains disabled because no definition is selected");
}

#[then("the sketch returns without a new line type assignment")]
fn sketch_returns_no_new_lt_assignment(_world: &mut BddWorld) {
    expect::not_implemented("the sketch returns without a new line type assignment");
}
