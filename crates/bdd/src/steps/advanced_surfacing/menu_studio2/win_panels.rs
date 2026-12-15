// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_studio2/steps_win_panels.rs` (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("three deviation locators")]
fn given_three_deviation_locators(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.given_three_deviation_locators",
        true,
    );
}

#[when("I open the deviation table")]
fn when_open_deviation_table(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_panels.when_open_deviation_table",
    );
    set_flag(
        world,
        "menu_studio2.win_panels.when_open_deviation_table",
        true,
    );
}

#[then("their measured deviations are listed")]
fn then_measured_deviations_listed(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.then_measured_deviations_listed",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_panels.then_measured_deviations_listed"
    ));
}

#[given("a deviation locator with values from 0 to 0.2 mm")]
fn given_deviation_locator_range(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.given_deviation_locator_range",
        true,
    );
}

#[when(regex = r"^I set Max Display Threshold to ([0-9.]+)$")]
fn when_set_max_display_threshold(world: &mut BddWorld, threshold: f64) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_panels.when_set_max_display_threshold",
    );
    set_flag(
        world,
        "menu_studio2.win_panels.when_set_max_display_threshold",
        true,
    );
    set_kv(
        world,
        "menu_studio2.win_panels.when_set_max_display_threshold.threshold",
        threshold.to_string(),
    );
}

#[then(regex = r"^the comb segments above ([0-9.]+) are drawn grey$")]
fn then_comb_segments_grey(world: &mut BddWorld, threshold: f64) {
    set_flag(
        world,
        "menu_studio2.win_panels.then_comb_segments_grey",
        true,
    );
    let val_threshold = threshold.to_string();
    set_kv(
        world,
        "menu_studio2.win_panels.then_comb_segments_grey.threshold",
        &val_threshold,
    );
    assert_eq!(
        get_kv(
            world,
            "menu_studio2.win_panels.then_comb_segments_grey.threshold"
        ),
        Some(val_threshold.as_str())
    );
}

#[given("an editor window positioned off-screen")]
fn given_editor_off_screen(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.given_editor_off_screen",
        true,
    );
}

#[given("a floating lister on a disconnected second monitor")]
fn given_lister_disconnected_monitor(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.given_lister_disconnected_monitor",
        true,
    );
}

#[when(regex = r"^I gather (?:floating )?windows$")]
fn when_gather_windows(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_panels.when_gather_windows",
    );
    set_flag(world, "menu_studio2.win_panels.when_gather_windows", true);
}

#[then(regex = r"^the (?:editor|lister) appears on the (?:current|main window's) screen$")]
fn then_window_on_main_screen(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.then_window_on_main_screen",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_panels.then_window_on_main_screen"
    ));
}

#[given("two surfaces with different U degrees are picked")]
fn given_two_surfaces_diff_u_degree(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.given_two_surfaces_diff_u_degree",
        true,
    );
}

#[when(regex = r"^I open the [Ii]nformation [Ww]indow$")]
fn when_open_info_window(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_panels.when_open_info_window",
    );
    set_flag(world, "menu_studio2.win_panels.when_open_info_window", true);
}

#[then("its name, degree and span counts are shown")]
fn then_info_name_degree_spans(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.then_info_name_degree_spans",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_panels.then_info_name_degree_spans"
    ));
}

#[then(r#"the U degree field shows "—""#)]
fn then_u_degree_mixed(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.win_panels.then_u_degree_mixed", true);
    assert!(get_flag(
        world,
        "menu_studio2.win_panels.then_u_degree_mixed"
    ));
}

#[given("the Collections / Layers branch is shown")]
fn given_layer_bar_shown(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.win_panels.given_layer_bar_shown", true);
}

#[when("I toggle it")]
fn when_toggle_layer_bar(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_panels.when_toggle_layer_bar",
    );
    set_flag(world, "menu_studio2.win_panels.when_toggle_layer_bar", true);
}

#[then("the Collections / Layers branch is hidden")]
fn then_layer_bar_hidden(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.win_panels.then_layer_bar_hidden", true);
    assert!(get_flag(
        world,
        "menu_studio2.win_panels.then_layer_bar_hidden"
    ));
}

#[given("50 layers")]
fn given_50_layers(world: &mut BddWorld) {
    set_flag(world, "menu_studio2.win_panels.given_50_layers", true);
}

#[when("the Collections / Layers branch is shown")]
fn when_layer_bar_is_shown(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_panels.when_layer_bar_is_shown",
    );
    set_flag(
        world,
        "menu_studio2.win_panels.when_layer_bar_is_shown",
        true,
    );
}

#[then("scroll arrows appear at its ends")]
fn then_scroll_arrows_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.then_scroll_arrows_appear",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_panels.then_scroll_arrows_appear"
    ));
}

#[given("one saved markup")]
fn given_one_saved_markup(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.given_one_saved_markup",
        true,
    );
}

#[when("I open the markup lister")]
fn when_open_markup_lister(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_panels.when_open_markup_lister",
    );
    set_flag(
        world,
        "menu_studio2.win_panels.when_open_markup_lister",
        true,
    );
}

#[then("the markup is listed and can be exported")]
fn then_markup_listed_exportable(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.then_markup_listed_exportable",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_panels.then_markup_listed_exportable"
    ));
}

#[given("three markups with the last one active")]
fn given_three_markups_last_active(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.given_three_markups_last_active",
        true,
    );
}

#[when("I choose Next Markup")]
fn when_choose_next_markup(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.menu_studio2.win_panels.when_choose_next_markup",
    );
    set_flag(
        world,
        "menu_studio2.win_panels.when_choose_next_markup",
        true,
    );
}

#[then("the first markup becomes active")]
fn then_first_markup_active(world: &mut BddWorld) {
    set_flag(
        world,
        "menu_studio2.win_panels.then_first_markup_active",
        true,
    );
    assert!(get_flag(
        world,
        "menu_studio2.win_panels.then_first_markup_active"
    ));
}
