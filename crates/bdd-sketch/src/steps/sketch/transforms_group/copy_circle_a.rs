// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (circle_steps part a) (#4306, #4430).

use super::{
    ops, rotate_state,
    rotate_tool::{OPTIMIZE, PRECISE},
    shift_precise,
    shift_tool::{self, CLIPBOARD, COPY},
};
use crate::steps::expect;
use crate::steps::sketch::{
    assertions, format_text_group::precise_tool, measure_tool, shared::active_sketch_index,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::SketchEntityInfo;

const CIRCLE: &str = "circle";
/// The displacements of the first and of the second copy, in centimeters.
const FIRST: [f64; 2] = [1.5, 0.0];
const SECOND: [f64; 2] = [0.0, 1.5];

fn active_circles(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let sid = active_sketch_index(world);
    assertions::sketch_entities(world, sid)
        .into_iter()
        .filter(|e| e.kind == CIRCLE)
        .collect()
}

/// Place the first copy with the pointer, and see it.
fn copy_once(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::place_round(world, COPY, CIRCLE, FIRST);
    shift_tool::is_copied(world);
}

#[given("Copy is open with the source circle selected and the recorded options unchecked")]
fn copy_open_circle_selected(world: &mut BddWorld) {
    let off = [CLIPBOARD, PRECISE, OPTIMIZE].map(|name| (name, false));
    shift_tool::open_with(world, COPY, &off);
    shift_tool::pick_round(world, CIRCLE);
}

#[when("its center is chosen as base point and the first endpoint is clicked")]
fn choose_center_and_first_endpoint(world: &mut BddWorld) {
    let center = shift_tool::center_of(world, CIRCLE);
    shift_tool::pick_base(world, COPY, center);
    shift_tool::pick_end(world, FIRST);
}

#[then("a displaced circle appears while the original remains")]
fn displaced_circle_and_original(world: &mut BddWorld) {
    shift_tool::is_copied(world);
}

#[then("Copy continues to request another endpoint")]
#[then("Copy offers another endpoint")]
#[then("Copy continues requesting another endpoint")]
#[then("Copy continues requesting another endpoint without an error or question")]
#[then("Copy remains active for another endpoint without an error or question")]
#[then("Copy remains at endpoint selection without a question or error")]
fn copy_requests_another_endpoint(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, COPY);
}

#[given("the user makes two canvas Copy placements of the circle and clicks Done in this session")]
fn two_circle_placements(world: &mut BddWorld) {
    copy_once(world);
    shift_tool::asks_for_end(world, COPY);
    shift_tool::pick_end(world, SECOND);
    shift_tool::is_copied(world);
    shift_tool::finish(world);
}

#[then("only the second copied circle disappears")]
fn only_second_circle_disappears(world: &mut BddWorld) {
    rotate_state::is_at(world, 1);
}

#[then("the second copied circle returns while the first and source remain")]
fn second_circle_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given("Copy has been opened without selecting source geometry")]
fn copy_open_no_selection(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::asks_for_geometry(world, COPY);
}

#[then("the dialog closes without a displaced copy")]
#[then("the Copy dialog closes")]
#[then("the dialog closes and the original circle remains")]
fn dialog_closes_without_copy(world: &mut BddWorld) {
    shift_tool::ended_unchanged(world, COPY);
}

#[given("the user copies the source circle to a separate location in this session")]
fn copy_circle_separate_location(world: &mut BddWorld) {
    copy_once(world);
    shift_tool::finish(world);
}

#[when("they are measured as separate Curves")]
fn measure_two_circles_separately(world: &mut BddWorld) {
    let pair = ops::circle_pair(world);
    measure_tool::select(world, &pair);
}

#[then("both show diameter 8.375 mm and radius 4.187 mm")]
fn both_show_diameter_and_radius(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "8.375 mm", "radius"]);
    let rows = measure_tool::rows(world);
    assert!(
        rows.iter()
            .any(|row| row.contains("4.187 mm") || row.contains("4.188 mm")),
        "Measure: expected radius 4.187 mm (or 4.188 mm rounded from 8.375/2), found {rows:?}"
    );
}

#[then("both have diameter 8.375 mm and radius 4.187 mm")]
fn both_show_diameter_and_radius_2(world: &mut BddWorld) {
    let circles = active_circles(world);
    assert!(
        circles.len() >= 2,
        "expected >= 2 circles, got {}",
        circles.len()
    );
    for (idx, c) in circles.iter().take(2).enumerate() {
        let radius_mm = c.radius * 10.0;
        let diameter_mm = 2.0 * radius_mm;
        assert!(
            (radius_mm - 4.187).abs() <= 0.01 && (diameter_mm - 8.375).abs() <= 0.02,
            "circle {idx}: expected radius ~4.187 mm and diameter ~8.375 mm, got r={radius_mm:.3} d={diameter_mm:.3}"
        );
    }
}

#[then("both show circumference 26.310 mm and angle 360.00 degrees")]
fn both_show_circumference_and_angle(world: &mut BddWorld) {
    let rows = measure_tool::rows(world);
    assert!(
        rows.iter()
            .any(|row| row.contains("26.310 mm") || row.contains("26.311 mm")),
        "Measure: expected circumference 26.310 mm (or 26.311 mm rounded), found {rows:?}"
    );
    expect::text_shown(world, &["Angle 360.00 deg"]);
}

#[then("both have circumference 26.310 mm and angle 360.00 degrees")]
fn both_show_circumference_and_angle_2(world: &mut BddWorld) {
    let circles = active_circles(world);
    assert!(
        circles.len() >= 2,
        "expected >= 2 full 360-degree circles, got {}",
        circles.len()
    );
    for (idx, c) in circles.iter().take(2).enumerate() {
        let circumference_mm = 2.0 * std::f64::consts::PI * c.radius * 10.0;
        assert!(
            (circumference_mm - 26.310).abs() <= 0.05,
            "circle {idx}: expected circumference ~26.310 mm, got {circumference_mm:.3}"
        );
    }
}

#[given("Copy is open with the circle selected at Base Point and Precise Input checked")]
fn copy_open_circle_base_precise(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::pick_round(world, CIRCLE);
    shift_tool::request_base(world, COPY);
    shift_precise::switch_on(world, COPY);
}

#[when("the coordinate mode dropdown is opened")]
fn open_coord_mode_dropdown(world: &mut BddWorld) {
    precise_tool::press(world, "Coordinate mode");
}

#[then("X/Y, X/angle, Y/angle and Distance/angle choices are visible")]
#[then("the coordinate-mode menu offers the four coordinate modes")]
fn four_coordinate_modes_visible(world: &mut BddWorld) {
    shift_precise::offers_modes(world);
}

#[when("X/Y is chosen")]
#[when("the user select X and Y coordinate")]
fn choose_xy_mode(world: &mut BddWorld) {
    ops::click_ui(world, shift_precise::XY);
}

#[then("separate X and Y fields appear")]
#[then("separate X and Y fields are shown")]
fn separate_xy_fields_shown(world: &mut BddWorld) {
    for field in ["X", "Y"] {
        expect::field_enabled(world, field, true);
    }
}

#[when("the user open Copy and press Escape before selecting geometry")]
fn open_copy_and_escape_immediately(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    ops::tap_key(world, "Escape");
}

#[when("the user reopen Copy and select the source circle")]
fn reopen_copy_and_select_circle(world: &mut BddWorld) {
    shift_tool::open(world, COPY);
    shift_tool::pick_round(world, CIRCLE);
}

#[when("the user activate Base Point and choose its center")]
fn activate_base_and_choose_center(world: &mut BddWorld) {
    let center = shift_tool::center_of(world, CIRCLE);
    shift_tool::pick_base(world, COPY, center);
}

#[then("the prompt requests an end point for copy")]
fn prompt_requests_endpoint(world: &mut BddWorld) {
    shift_tool::asks_for_end(world, COPY);
}

#[when("the user press Escape without accepting an endpoint")]
fn escape_without_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("no displaced circle appears")]
fn no_displaced_circle(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
    expect::sketch_has(world, CIRCLE, 1);
}

#[given("Copy is open with its options unchecked")]
fn copy_open_options_unchecked(world: &mut BddWorld) {
    let off = [CLIPBOARD, PRECISE, OPTIMIZE].map(|name| (name, false));
    shift_tool::open_with(world, COPY, &off);
}

#[when("the user select the source and its center base point")]
fn select_source_and_center_base(world: &mut BddWorld) {
    shift_tool::pick_round(world, CIRCLE);
    activate_base_and_choose_center(world);
}

#[when("the user accept a displaced endpoint")]
fn accept_displaced_endpoint(world: &mut BddWorld) {
    shift_tool::pick_end(world, FIRST);
    shift_tool::is_copied(world);
}
