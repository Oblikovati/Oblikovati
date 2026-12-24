// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_panels.rs` (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_part_doc, ensure_surface_patch,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("three deviation locators")]
fn given_three_deviation_locators(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I open the deviation table")]
fn when_open_deviation_table(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("their measured deviations are listed")]
fn then_measured_deviations_listed(_world: &mut BddWorld) {
    expect::not_implemented("their measured deviations are listed");
}

#[given("a deviation locator with values from 0 to 0.2 mm")]
fn given_deviation_locator_range(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I set Max Display Threshold to ([0-9.]+)$")]
fn when_set_max_display_threshold(world: &mut BddWorld, threshold: f64) {
    click_ui(world, "OK");
    assert!(threshold.is_finite(), "expected finite numeric parameter");
}

#[then(regex = r"^the comb segments above ([0-9.]+) are drawn grey$")]
fn then_comb_segments_grey(_world: &mut BddWorld, _threshold: f64, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("an editor window positioned off-screen")]
fn given_editor_off_screen(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a floating lister on a disconnected second monitor")]
fn given_lister_disconnected_monitor(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I gather (?:floating )?windows$")]
fn when_gather_windows(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^the (?:editor|lister) appears on the (?:current|main window's) screen$")]
fn then_window_on_main_screen(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("two surfaces with different U degrees are picked")]
fn given_two_surfaces_diff_u_degree(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r"^I open the [Ii]nformation [Ww]indow$")]
fn when_open_info_window(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("its name, degree and span counts are shown")]
fn then_info_name_degree_spans(_world: &mut BddWorld) {
    expect::not_implemented("its name, degree and span counts are shown");
}

#[then(r#"the U degree field shows "—""#)]
fn then_u_degree_mixed(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("the Collections / Layers branch is shown")]
fn given_layer_bar_shown(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I toggle it")]
fn when_toggle_layer_bar(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the Collections / Layers branch is hidden")]
fn then_layer_bar_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Collections / Layers"]);
}

#[given("50 layers")]
fn given_50_layers(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("the Collections / Layers branch is shown")]
fn when_layer_bar_is_shown(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("scroll arrows appear at its ends")]
fn then_scroll_arrows_appear(_world: &mut BddWorld) {
    expect::not_implemented("scroll arrows appear at its ends");
}

#[given("one saved markup")]
fn given_one_saved_markup(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I open the markup lister")]
fn when_open_markup_lister(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the markup is listed and can be exported")]
fn then_markup_listed_exportable(_world: &mut BddWorld) {
    expect::not_implemented("the markup is listed and can be exported");
}

#[given("three markups with the last one active")]
fn given_three_markups_last_active(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I choose Next Markup")]
fn when_choose_next_markup(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the first markup becomes active")]
fn then_first_markup_active(_world: &mut BddWorld) {
    expect::not_implemented("the first markup becomes active");
}
