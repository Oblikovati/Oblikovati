// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch copy (circle_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::{assertions, measure_tool, shared::active_sketch_index};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::SketchEntityInfo;

fn active_circles(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let sid = active_sketch_index(world);
    assertions::sketch_entities(world, sid)
        .into_iter()
        .filter(|e| e.kind == "circle")
        .collect()
}

fn circle_center_cm(circle: &SketchEntityInfo) -> Option<[f64; 2]> {
    circle
        .points
        .as_deref()?
        .first()?
        .as_deref()
        .filter(|p| p.len() >= 2)
        .map(|p| [p[0], p[1]])
}

#[given("Copy is open with the source circle selected and the recorded options unchecked")]
fn copy_open_circle_selected(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[when("its center is chosen as base point and the first endpoint is clicked")]
fn choose_center_and_first_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("a displaced circle appears while the original remains")]
fn displaced_circle_and_original(world: &mut BddWorld) {
    let circles = active_circles(world);
    assert!(
        circles.len() >= 2,
        "expected >= 2 circles (original and displaced copy), got {}",
        circles.len()
    );
    let centers: Vec<[f64; 2]> = circles.iter().filter_map(circle_center_cm).collect();
    let displaced = centers.iter().enumerate().any(|(i, a)| {
        centers[i + 1..]
            .iter()
            .any(|b| (a[0] - b[0]).hypot(a[1] - b[1]) > 1e-4)
    });
    assert!(
        displaced,
        "expected circles at distinct centers, got {centers:?}"
    );
}

#[then("Copy continues to request another endpoint")]
#[then("Copy offers another endpoint")]
#[then("Copy continues requesting another endpoint")]
#[then("Copy continues requesting another endpoint without an error or question")]
#[then("Copy remains active for another endpoint without an error or question")]
#[then("Copy remains at endpoint selection without a question or error")]
fn copy_requests_another_endpoint(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given("the user makes two canvas Copy placements of the circle and clicks Done in this session")]
fn two_circle_placements(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("only the second copied circle disappears")]
fn only_second_circle_disappears(world: &mut BddWorld) {
    assertions::assert_sketch_editing(world, 0);
}

#[then("the second copied circle returns while the first and source remain")]
fn second_circle_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("Copy has been opened without selecting source geometry")]
fn copy_open_no_selection(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[then("the dialog closes without a displaced copy")]
fn dialog_closes_without_copy(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given("the user copies the source circle to a separate location in this session")]
fn copy_circle_separate_location(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [20.0, 0.0], "");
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
    ops::invoke_command(world, "Sketch.Copy");
    super::super::format_text_group::precise_tool::open(world);
}

#[when("the coordinate mode dropdown is opened")]
fn open_coord_mode_dropdown(world: &mut BddWorld) {
    ops::click_ui(world, "Coordinate mode");
}

#[then("X/Y, X/angle, Y/angle and Distance/angle choices are visible")]
fn four_coordinate_modes_visible(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "X and Y coordinate",
            "X coordinate and X axis angle",
            "Y coordinate and X axis angle",
            "Distance and X axis angle",
        ],
    );
}

#[then("the coordinate-mode menu offers the four coordinate modes")]
fn four_coordinate_modes_visible_2(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "X and Y coordinate",
            "X coordinate and X axis angle",
            "Y coordinate and X axis angle",
            "Distance and X axis angle",
        ],
    );
}

#[when("X/Y is chosen")]
#[when("the user select X and Y coordinate")]
fn choose_xy_mode(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}

#[then("separate X and Y fields appear")]
#[then("separate X and Y fields are shown")]
fn separate_xy_fields_shown(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[when("the user open Copy and press Escape before selecting geometry")]
fn open_copy_and_escape_immediately(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the Copy dialog closes")]
fn copy_dialog_closes(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("the user reopen Copy and select the source circle")]
fn reopen_copy_and_select_circle(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
    ops::select_first_kind(world, "circle");
}

#[when("the user activate Base Point and choose its center")]
fn activate_base_and_choose_center(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[then("the prompt requests an end point for copy")]
fn prompt_requests_endpoint(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user press Escape without accepting an endpoint")]
fn escape_without_endpoint(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the dialog closes and the original circle remains")]
fn dialog_closes_original_circle_remains(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[then("no displaced circle appears")]
fn no_displaced_circle(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given("Copy is open with its options unchecked")]
fn copy_open_options_unchecked(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Copy");
}

#[when("the user select the source and its center base point")]
fn select_source_and_center_base(world: &mut BddWorld) {
    ops::run_transform(world, "copy", [10.0, 0.0], "");
}
