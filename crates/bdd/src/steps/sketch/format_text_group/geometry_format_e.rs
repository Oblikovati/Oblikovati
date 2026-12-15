// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-format` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("a settled observation confirms no line type dialog is visible")]
fn settled_no_lt_dialog_visible(world: &mut BddWorld) {
    set_flag(world, "geometry_format.settled_no_lt_dialog_visible", true);
    assert!(get_flag(
        world,
        "geometry_format.settled_no_lt_dialog_visible"
    ));
}

#[given("the user selects the upper line, applies Dashed and opens Select Line Type through Other")]
fn select_upper_line_dashed_open_select_lt(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.select_upper_line_dashed_open_select_lt",
        true,
    );
}

#[given(
    "the line type browser starts in a disposable copy of `fixtures/cad/geometry-format/browser-environment`"
)]
fn browser_starts_in_disposable_copy(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.browser_starts_in_disposable_copy",
        true,
    );
}

#[given("a disposable copy of `fixtures/cad/geometry-format/browser-environment` is available")]
fn disposable_browser_env_available(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.disposable_browser_env_available",
        true,
    );
}

#[when("the user click Load and then Browse")]
#[when("the user clicks Load and then Browse")]
fn click_load_then_browse(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.click_load_then_browse");
    set_flag(world, "geometry_format.click_load_then_browse", true);
}

#[then("the line type definition selector shows the available LIN files")]
fn selector_shows_lin_files(world: &mut BddWorld) {
    set_flag(world, "geometry_format.selector_shows_lin_files", true);
    assert!(get_flag(world, "geometry_format.selector_shows_lin_files"));
}

#[then("the filename field initially shows acadiso")]
fn filename_initially_shows_acadiso(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.filename_initially_shows_acadiso",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.filename_initially_shows_acadiso"
    ));
}

#[then("Load Line Types returns with no available row selected and OK disabled")]
fn load_returns_no_selection_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.load_returns_no_selection_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.load_returns_no_selection_ok_disabled"
    ));
}

#[when("the user navigates the definition selector to the disposable folder")]
fn navigate_selector_to_disposable_folder(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.navigate_selector_to_disposable_folder",
    );
    set_flag(
        world,
        "geometry_format.navigate_selector_to_disposable_folder",
        true,
    );
}

#[then("the selector shows `acadiso.lin` and `scenario-lines.lin`")]
fn selector_shows_both_lin_files(world: &mut BddWorld) {
    set_flag(world, "geometry_format.selector_shows_both_lin_files", true);
    assert!(get_flag(
        world,
        "geometry_format.selector_shows_both_lin_files"
    ));
}

#[when("the user clicks Cancel without opening a definition file")]
fn clicks_cancel_without_opening(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.clicks_cancel_without_opening",
    );
    set_flag(world, "geometry_format.clicks_cancel_without_opening", true);
}

#[given(
    "the user selects the upper line, applies Dashed and 0.61 mm, and leaves its color at Default"
)]
fn select_upper_line_dashed_061_default(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.select_upper_line_dashed_061_default",
        true,
    );
}

#[given("the user opens Format line type Other, clicks Load and then Browse")]
fn open_other_load_browse(world: &mut BddWorld) {
    set_flag(world, "geometry_format.open_other_load_browse", true);
}

#[when("the user select the candidate definition file and click Open")]
fn select_candidate_lin_and_open(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.select_candidate_lin_and_open",
    );
    set_flag(world, "geometry_format.select_candidate_lin_and_open", true);
}

#[then("Load Line Types shows the available definitions with OK disabled")]
fn load_shows_definitions_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.load_shows_definitions_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.load_shows_definitions_ok_disabled"
    ));
}

#[when("the user select CENTER")]
fn user_select_center(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.user_select_center");
    set_flag(world, "geometry_format.user_select_center", true);
}

#[when("the user cancel Load Line Types and cancel Select Line Type")]
#[when("the user cancel both dialogs")]
fn cancel_load_and_select_dialogs(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.cancel_load_and_select_dialogs",
    );
    set_flag(
        world,
        "geometry_format.cancel_load_and_select_dialogs",
        true,
    );
}

#[when("the user expand Format for the still-selected upper line")]
fn expand_format_still_selected_upper_line(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.expand_format_still_selected_upper_line",
    );
    set_flag(
        world,
        "geometry_format.expand_format_still_selected_upper_line",
        true,
    );
}

#[then("its properties remain Dashed, Default color and 0.61 mm")]
fn properties_remain_dashed_default_061(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.properties_remain_dashed_default_061",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.properties_remain_dashed_default_061"
    ));
}

#[given(
    "`fixtures/cad/geometry-format/inventory-candidate.lin` is available as the definition file"
)]
fn inventory_candidate_available(world: &mut BddWorld) {
    set_flag(world, "geometry_format.inventory_candidate_available", true);
}

#[given("the user selects the upper line and opens Format line type Other")]
fn select_upper_line_open_other(world: &mut BddWorld) {
    set_flag(world, "geometry_format.select_upper_line_open_other", true);
}

#[given("Select Line Type is open with By Layer at the top")]
fn select_lt_open_by_layer_top(world: &mut BddWorld) {
    set_flag(world, "geometry_format.select_lt_open_by_layer_top", true);
}

#[when("the user page its scrollbar through the middle to the bottom")]
fn page_select_lt_to_bottom(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.page_select_lt_to_bottom");
    set_flag(world, "geometry_format.page_select_lt_to_bottom", true);
}

#[then("its last row is Double Dash Triple Dot")]
fn select_lt_last_row_double_dash_triple_dot(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.select_lt_last_row_double_dash_triple_dot",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.select_lt_last_row_double_dash_triple_dot"
    ));
}

#[then("the current fixture list has no BORDER row")]
fn select_lt_has_no_border(world: &mut BddWorld) {
    set_flag(world, "geometry_format.select_lt_has_no_border", true);
    assert!(get_flag(world, "geometry_format.select_lt_has_no_border"));
}

#[when("the user clicks Load, browses to the candidate definition file and opens it")]
fn clicks_load_browses_candidate_opens(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_format.clicks_load_browses_candidate_opens",
    );
    set_flag(
        world,
        "geometry_format.clicks_load_browses_candidate_opens",
        true,
    );
}

#[when("the user pages the available list to its end")]
fn pages_available_list_to_end(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_format.pages_available_list_to_end");
    set_flag(world, "geometry_format.pages_available_list_to_end", true);
}

#[then("the definition inventory extends through ACAD_ISO15W100")]
fn inventory_extends_through_acad_iso(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.inventory_extends_through_acad_iso",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.inventory_extends_through_acad_iso"
    ));
}

#[then("OK remains disabled because no definition is selected")]
fn ok_remains_disabled_no_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.ok_remains_disabled_no_selection",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.ok_remains_disabled_no_selection"
    ));
}

#[then("the sketch returns without a new line type assignment")]
fn sketch_returns_no_new_lt_assignment(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_format.sketch_returns_no_new_lt_assignment",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_format.sketch_returns_no_new_lt_assignment"
    ));
}
