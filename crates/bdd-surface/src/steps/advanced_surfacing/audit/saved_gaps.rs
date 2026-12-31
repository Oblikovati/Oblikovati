// SPDX-License-Identifier: GPL-2.0-only
//! The gap check locators keep their options and their result in the file (#4405).

use super::{deviation_places::assert_limits, drawn_panels::look_down_at};
use crate::{
    steps::advanced_surfacing::{
        domain_checks::{open_saved_part, save_and_close_active_part},
        eval_ext1::locators::{add_panels_with_gap, click_gap_sides},
        geometry_probe::Point3,
        label_drag::needles_between,
        locator_text::{assert_label_count, row_values},
        shared::click_ui_widget,
        tool_windows::fill_field,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

/// The camera is 20 cm above the panels, thus two needles are not at the same pixel.
const NEAR_VIEW: Point3 = [5.0, 0.0, -20.0];

fn between(start: f64, end: f64) -> [Point3; 2] {
    [start, end].map(|x| [x, 0.15, 0.0])
}

/// The two ends have a label, thus only the needles between them count.
fn assert_needles(world: &mut BddWorld, place: [Point3; 2], expected: usize) {
    look_down_at(world, NEAR_VIEW);
    let mut found = 0;
    let is_correct = (0..TRIES).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(200));
        found = needles_between(world, place);
        found == expected
    });
    assert!(
        is_correct,
        "needles at {place:?}: expected {expected}, got {found}"
    );
}

/// Number of pictures in which the comb can come.
const TRIES: usize = 15;

fn make_gap(world: &mut BddWorld) {
    add_panels_with_gap(world, [0.3, 0.4]);
    click_gap_sides(world);
}

/// 30 needles are 100 mm / 29 apart, thus the needles 1 to 23 are between 2 mm and 81 mm.
fn assert_options(world: &mut BddWorld) {
    assert_eq!(row_values(world, "Check Radius: "), [25.0]);
    assert_label_count(world, "Max: 4 mm", 1);
    assert_label_count(world, "Min: ", 0);
    assert_needles(world, between(0.2, 8.1), 23);
}

#[given("a gap check locator made with Check Radius 25, Samples 30 and Show Min Gap off")]
fn given_gap_with_options(world: &mut BddWorld) {
    make_gap(world);
    fill_field(world, "Check Radius", "25 mm");
    fill_field(world, "Samples", "30");
    click_ui_widget(world, "Show Min Gap");
    click_ui_widget(world, "OK");
    assert_options(world);
}

#[then("the locator has Check Radius 25, Samples 30 and Show Min Gap off")]
fn then_gap_options(world: &mut BddWorld) {
    assert_options(world);
}

/// 10 needles are 50 mm / 9 apart from 25 mm to 75 mm. Thus the needles 2 to 7, from 36.1 mm to
/// 63.9 mm, are between 35 mm and 65 mm.
fn assert_shortened(world: &mut BddWorld) {
    assert_limits(world, [3.25, 3.75]);
    assert_needles(world, between(0.1, 1.6), 0);
    assert_needles(world, between(8.6, 9.9), 0);
    assert_needles(world, between(3.5, 6.5), 6);
}

#[given("a gap check locator whose range was shortened with Modify Range")]
fn given_shortened_gap(world: &mut BddWorld) {
    make_gap(world);
    click_ui_widget(world, "Modify Range");
    fill_field(world, "Start", "0.25");
    fill_field(world, "End", "0.75");
    click_ui_widget(world, "OK");
    assert_shortened(world);
}

#[then("the comb covers the same shortened range")]
fn then_comb_covers_range(world: &mut BddWorld) {
    assert_shortened(world);
}

#[given("a saved document with a gap check locator between two panels 3 to 4 mm apart")]
fn given_saved_gap(world: &mut BddWorld) {
    make_gap(world);
    click_ui_widget(world, "OK");
    save_and_close_active_part(world);
}

#[when("I open the document")]
fn when_open_document(world: &mut BddWorld) {
    open_saved_part(world);
}

#[then("the locator shows minimum about 3 mm and maximum about 4 mm before any input is edited")]
fn then_stored_gap_is_shown(world: &mut BddWorld) {
    assert_limits(world, [3.0, 4.0]);
    for words in ["Min: 3 mm", "Max: 4 mm"] {
        assert_label_count(world, words, 1);
    }
}
