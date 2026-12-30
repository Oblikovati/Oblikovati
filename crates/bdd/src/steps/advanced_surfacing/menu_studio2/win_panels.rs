// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the deviation table, floating windows, the information window, the layers, and the
//! markups (#4304).

use crate::steps::{
    advanced_surfacing::{
        audit::{
            collections::{add_flat_patch, create_collection, create_set_of_panels},
            drawn_panels::area_at,
        },
        domain_checks::create_keypoint_line,
        eval::blackbox::ensure_part_doc,
        geometry_probe::feature_id,
        nav_pick::view_pick::pick_all,
        shared::{add_named_feature, click_ui_widget, list_model_features, start_named_tool},
        tool_windows::{enter, fill_tool, open_tool, window_opens},
    },
    drawing::frame_probe::pictures_at,
    expect,
    shell::live_controls::await_control,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const DEGREES: [&str; 2] = ["LowDegree", "SourceSurface"];
const FLOATING: &str = "Measure";
const BRANCH: &str = "Collections / Layers";
const MARKUPS: [&str; 3] = ["Markup1", "Markup2", "Markup3"];

/// Add two lines that start at one place, and a locator that measures the distance between them.
/// At X = 10 cm the lines are `gap` cm from each other.
fn add_deviation_locator(world: &mut BddWorld, gap: f64) {
    ensure_part_doc(world);
    let y = 5.0 * list_model_features(world).len() as f64;
    for (side, end) in [("Base", y), ("Target", y + gap)] {
        let name = format!("{side}{y}");
        create_keypoint_line(world, &name, [0.0, y, 0.0], [10.0, end, 0.0]);
    }
    open_tool(world, "Deviation Locator");
}

fn floating_bounds(world: &BddWorld) -> [i16; 4] {
    let window = await_control(world, "dialog", FLOATING);
    window.bounds.expect("an area of the floating window")
}

/// Drag the window by its title until only its left part is in the window of the application.
fn move_off_screen(world: &mut BddWorld) {
    let [x, y, width, _] = floating_bounds(world);
    let [left, _, full, _] = world.window_bounds().expect("bounds of the window");
    let grip = [x + width / 4, y + 10];
    let moved = world.drag_between(grip, [left + full - 4, y + 10], 16);
    moved.unwrap_or_else(|e| panic!("drag the title of {FLOATING:?}: {e}"));
}

fn save_markup(world: &mut BddWorld, name: &str) {
    ensure_part_doc(world);
    fill_tool(world, "New Markup", &[("Name", name)]);
}

#[given("three deviation locators")]
fn given_three_deviation_locators(world: &mut BddWorld) {
    for index in 0..3 {
        add_deviation_locator(world, 0.01 * (index + 1) as f64);
    }
}

#[when("I open the deviation table")]
fn when_open_deviation_table(world: &mut BddWorld) {
    open_tool(world, "Deviation Table");
}

#[then("their measured deviations are listed")]
fn then_measured_deviations_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["0.1", "0.2", "0.3"]);
}

#[given("a deviation locator with values from 0 to 0.2 mm")]
fn given_deviation_locator_range(world: &mut BddWorld) {
    add_deviation_locator(world, 0.02);
}

#[when(regex = r"^I set Max Display Threshold to ([0-9.]+)$")]
fn when_set_max_display_threshold(world: &mut BddWorld, threshold: f64) {
    open_tool(world, "Deviation Table");
    enter(world, "Max Display Threshold", &threshold.to_string());
}

#[then(regex = r"^the comb segments above ([0-9.]+) are drawn grey$")]
fn then_comb_segments_grey(world: &mut BddWorld, threshold: f64) {
    expect::field_value(world, "Max Display Threshold", &threshold.to_string());
    let [near, far] = [1.0, 9.0].map(|x| area_at(world, [x, 0.0, 0.0]));
    let pictures = pictures_at(world, &[near, far], 8);
    let is_grey = |[r, g, b]: &[u8; 3]| r.abs_diff(*g) < 6 && g.abs_diff(*b) < 6;
    assert!(
        pictures[1].iter().all(is_grey),
        "segments above {threshold}: {pictures:?}"
    );
    assert!(
        !pictures[0].iter().all(is_grey),
        "segments below {threshold}: {pictures:?}"
    );
}

#[given("an editor window positioned off-screen")]
fn given_editor_off_screen(world: &mut BddWorld) {
    open_tool(world, FLOATING);
    move_off_screen(world);
}

#[given("a floating lister on a disconnected second monitor")]
fn given_lister_disconnected_monitor(world: &mut BddWorld) {
    open_tool(world, FLOATING);
    move_off_screen(world);
}

#[when(regex = r"^I gather (?:floating )?windows$")]
fn when_gather_windows(world: &mut BddWorld) {
    start_named_tool(world, "Gather Floating Windows");
}

#[then(regex = r"^the (?:editor|lister) appears on the (?:current|main window's) screen$")]
fn then_window_on_main_screen(world: &mut BddWorld) {
    let [left, top, width, height] = world.window_bounds().expect("bounds of the window");
    let [x, y, w, h] = floating_bounds(world);
    let is_inside = x >= left && y >= top && x + w <= left + width && y + h <= top + height;
    assert!(
        is_inside,
        "{FLOATING:?}: expected it in the window, got {:?}",
        [x, y, w, h]
    );
}

#[given("two surfaces with different U degrees are picked")]
fn given_two_surfaces_diff_u_degree(world: &mut BddWorld) {
    add_flat_patch(world, DEGREES[0], [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, DEGREES[1], [15.0, 25.0], [0.0, 10.0]);
    let args = json!({
        "targetFeatureId": feature_id(world, DEGREES[1]),
        "degreeU": 5, "degreeV": 3, "spansU": 1, "spansV": 1,
        "nonRational": false, "maxDeviation": "0.01 mm"
    });
    add_named_feature(world, "rebuildSurface", args, "HigherDegree");
    pick_all(world, &[DEGREES[0], "HigherDegree"]);
}

#[when(regex = r"^I open the [Ii]nformation [Ww]indow$")]
fn when_open_info_window(world: &mut BddWorld) {
    open_tool(world, "Information Window");
}

#[then("its name, degree and span counts are shown")]
fn then_info_name_degree_spans(world: &mut BddWorld) {
    expect::field_value(world, "Name", "Srf1");
    for field in ["U Degree", "V Degree", "U Spans", "V Spans"] {
        let read = expect::number_in_field(world, field);
        assert!(read >= 1.0, "{field:?}: expected 1 or more, got {read}");
    }
}

#[then(r#"the U degree field shows "—""#)]
fn then_u_degree_mixed(world: &mut BddWorld) {
    expect::field_value(world, "U Degree", "—");
}

#[given("the Collections / Layers branch is shown")]
fn given_layer_bar_shown(world: &mut BddWorld) {
    create_set_of_panels(world, "Layer1", &["LayerSurface"]);
    expect::browser_rows(world, &[BRANCH], true);
}

#[when("I toggle it")]
fn when_toggle_layer_bar(world: &mut BddWorld) {
    start_named_tool(world, "Layer Bar");
}

#[then("the Collections / Layers branch is hidden")]
fn then_layer_bar_hidden(world: &mut BddWorld) {
    expect::browser_rows(world, &[BRANCH], false);
}

#[given("50 layers")]
fn given_50_layers(world: &mut BddWorld) {
    ensure_part_doc(world);
    for index in 1..=50 {
        create_collection(world, &format!("Layer{index:02}"), None, None);
    }
}

#[when("the Collections / Layers branch is shown")]
fn when_layer_bar_is_shown(world: &mut BddWorld) {
    start_named_tool(world, "Layer Bar");
}

#[then("scroll arrows appear at its ends")]
fn then_scroll_arrows_appear(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Scroll Left", "Scroll Right"], true);
}

#[given("one saved markup")]
fn given_one_saved_markup(world: &mut BddWorld) {
    save_markup(world, MARKUPS[0]);
}

#[when("I open the markup lister")]
fn when_open_markup_lister(world: &mut BddWorld) {
    open_tool(world, "Markup Lister");
}

#[then("the markup is listed and can be exported")]
fn then_markup_listed_exportable(world: &mut BddWorld) {
    expect::text_shown(world, &MARKUPS[..1]);
    click_ui_widget(world, MARKUPS[0]);
    click_ui_widget(world, "Export");
    window_opens(world, &["Export"]);
}

#[given("three markups with the last one active")]
fn given_three_markups_last_active(world: &mut BddWorld) {
    for markup in MARKUPS {
        save_markup(world, markup);
    }
}

#[when("I choose Next Markup")]
fn when_choose_next_markup(world: &mut BddWorld) {
    start_named_tool(world, "Next Markup");
}

#[then("the first markup becomes active")]
fn then_first_markup_active(world: &mut BddWorld) {
    open_tool(world, "Markup Lister");
    expect::field_value(world, "Active Markup", MARKUPS[0]);
}
