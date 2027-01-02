// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use super::format_picture::{Curve, select};
use super::format_tool;
use super::ops;
use crate::steps::expect;
use crate::steps::sketch::trace;
use crate::steps::sketch::widget_state;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("a settled observation confirms no line type dialog is visible")]
fn settled_no_lt_dialog_visible(world: &mut BddWorld) {
    world.settle_input();
    let dialogs = [format_tool::LOAD_TYPES, format_tool::SELECT_TYPE];
    expect::panel_open(world, &dialogs, false);
    expect::field_value(world, format_tool::LINE_TYPE, "BORDER");
}

#[given("the user selects the upper line, applies Dashed and opens Select Line Type through Other")]
fn select_upper_line_dashed_open_select_lt(world: &mut BddWorld) {
    select(world, Curve::Line(0));
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
    format_tool::open_other(world);
}

#[given(
    "the line type browser starts in a disposable copy of `fixtures/cad/geometry-format/browser-environment`"
)]
fn browser_starts_in_disposable_copy(world: &mut BddWorld) {
    let folder = copy_browser_folder(world);
    format_tool::open_load(world);
    format_tool::browse(world);
    format_tool::accept_path(world, &folder.join("acadiso.lin"));
    format_tool::click_front(world, "Cancel");
    expect::panel_open(world, &[format_tool::LOAD_TYPES], false);
}

#[given("a disposable copy of `fixtures/cad/geometry-format/browser-environment` is available")]
fn disposable_browser_env_available(world: &mut BddWorld) {
    copy_browser_folder(world);
}

#[when("the user click Load and then Browse")]
#[when("the user clicks Load and then Browse")]
fn click_load_then_browse(world: &mut BddWorld) {
    format_tool::open_load(world);
    format_tool::browse(world);
}

#[then("the line type definition selector shows the available LIN files")]
fn selector_shows_lin_files(world: &mut BddWorld) {
    expect::text_shown(world, &["acadiso.lin", "scenario-lines.lin"]);
}

#[then("the filename field initially shows acadiso")]
fn filename_initially_shows_acadiso(world: &mut BddWorld) {
    expect::field_value(world, "File name", "acadiso");
}

#[then("Load Line Types returns with no available row selected and OK disabled")]
fn load_returns_no_selection_ok_disabled(world: &mut BddWorld) {
    expect::panel_open(world, &[format_tool::TYPE_FILE], false);
    expect::panel_open(world, &[format_tool::LOAD_TYPES], true);
    format_tool::no_row_is_selected(world);
    format_tool::can_accept(world, false);
}

#[when("the user navigates the definition selector to the disposable folder")]
fn navigate_selector_to_disposable_folder(world: &mut BddWorld) {
    let folder = copy_browser_folder(world);
    format_tool::fill(world, "Look in", &folder.display().to_string());
    ops::tap_key(world, "Return");
}

#[then("the selector shows `acadiso.lin` and `scenario-lines.lin`")]
fn selector_shows_both_lin_files(world: &mut BddWorld) {
    expect::text_shown(world, &["acadiso.lin", "scenario-lines.lin"]);
}

#[when("the user clicks Cancel without opening a definition file")]
fn clicks_cancel_without_opening(world: &mut BddWorld) {
    format_tool::click_front(world, "Cancel");
}

#[given(
    "the user selects the upper line, applies Dashed and 0.61 mm, and leaves its color at Default"
)]
fn select_upper_line_dashed_061_default(world: &mut BddWorld) {
    select(world, Curve::Line(0));
    format_tool::choose(world, format_tool::LINE_TYPE, "Dashed");
    format_tool::choose(world, format_tool::WEIGHT, "0.61 mm");
    format_tool::shows(world, ["Dashed", "Default", "0.61 mm"]);
}

#[given("the user opens Format line type Other, clicks Load and then Browse")]
fn open_other_load_browse(world: &mut BddWorld) {
    format_tool::open_other(world);
    format_tool::open_load(world);
    format_tool::browse(world);
}

#[when("the user select the candidate definition file and click Open")]
fn select_candidate_lin_and_open(world: &mut BddWorld) {
    format_tool::open_file(world, format_tool::LIN_FILE);
}

#[then("Load Line Types shows the available definitions with OK disabled")]
fn load_shows_definitions_ok_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["BORDER", "CENTER"]);
    format_tool::no_row_is_selected(world);
    format_tool::can_accept(world, false);
}

#[when("the user select CENTER")]
fn user_select_center(world: &mut BddWorld) {
    format_tool::choose_row(world, "CENTER");
    format_tool::row_is_selected(world, "CENTER");
}

#[when("the user cancel Load Line Types and cancel Select Line Type")]
#[when("the user cancel both dialogs")]
fn cancel_load_and_select_dialogs(world: &mut BddWorld) {
    format_tool::click_front(world, "Cancel");
    expect::panel_open(world, &[format_tool::LOAD_TYPES], false);
    format_tool::click_front(world, "Cancel");
    expect::panel_open(world, &[format_tool::SELECT_TYPE], false);
}

#[when("the user expand Format for the still-selected upper line")]
fn expand_format_still_selected_upper_line(world: &mut BddWorld) {
    expect::selected(world, 1);
    format_tool::reopen(world);
}

#[then("its properties remain Dashed, Default color and 0.61 mm")]
fn properties_remain_dashed_default_061(world: &mut BddWorld) {
    format_tool::shows(world, ["Dashed", "Default", "0.61 mm"]);
}

#[given(
    "`fixtures/cad/geometry-format/inventory-candidate.lin` is available as the definition file"
)]
fn inventory_candidate_available(world: &mut BddWorld) {
    ops::stage_file(
        world,
        "fixtures/cad/geometry-format/inventory-candidate.lin",
    );
}

#[given("the user selects the upper line and opens Format line type Other")]
fn select_upper_line_open_other(world: &mut BddWorld) {
    select(world, Curve::Line(0));
    format_tool::open_other(world);
}

#[given("Select Line Type is open with By Layer at the top")]
fn select_lt_open_by_layer_top(world: &mut BddWorld) {
    expect::panel_open(world, &[format_tool::SELECT_TYPE], true);
    expect::text_shown(world, &["By Layer"]);
}

#[when("the user page its scrollbar through the middle to the bottom")]
fn page_select_lt_to_bottom(world: &mut BddWorld) {
    format_tool::page_to_end(world, "By Layer");
}

#[then("its last row is Double Dash Triple Dot")]
fn select_lt_last_row_double_dash_triple_dot(world: &mut BddWorld) {
    widget_state::last_list_row_is(world, "Double Dash Triple Dot");
}

#[then("the current fixture list has no BORDER row")]
fn select_lt_has_no_border(world: &mut BddWorld) {
    expect::panel_open(world, &[format_tool::SELECT_TYPE], true);
    format_tool::has_no_row(world, "BORDER");
}

#[when("the user clicks Load, browses to the candidate definition file and opens it")]
fn clicks_load_browses_candidate_opens(world: &mut BddWorld) {
    format_tool::open_load(world);
    format_tool::browse(world);
    format_tool::open_file(
        world,
        "fixtures/cad/geometry-format/inventory-candidate.lin",
    );
}

#[when("the user pages the available list to its end")]
fn pages_available_list_to_end(world: &mut BddWorld) {
    format_tool::page_to_end(world, "BORDER");
}

#[then("the definition inventory extends through ACAD_ISO15W100")]
fn inventory_extends_through_acad_iso(world: &mut BddWorld) {
    widget_state::last_list_row_is(world, "ACAD_ISO15W100");
}

#[then("OK remains disabled because no definition is selected")]
fn ok_remains_disabled_no_selection(world: &mut BddWorld) {
    format_tool::no_row_is_selected(world);
    format_tool::can_accept(world, false);
}

#[then("the sketch returns without a new line type assignment")]
fn sketch_returns_no_new_lt_assignment(world: &mut BddWorld) {
    format_tool::shows(world, ["Default"; 3]);
    trace::is_unchanged(world);
}

/// The path of the copy of the folder with the definition files.
fn copy_browser_folder(world: &mut BddWorld) -> std::path::PathBuf {
    let folder = world.copy_pinned_fixture("fixtures/cad/geometry-format/browser-environment");
    folder.expect("copy of the folder")
}
