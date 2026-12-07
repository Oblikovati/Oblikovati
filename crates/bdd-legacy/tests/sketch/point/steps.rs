// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/point`: repeated placement, center points, and their history.
use super::super::{ApplicationWorld, diagnostics};
use super::fixtures::PointMark;
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportEvent, ViewportInput};

#[path = "acquisition_test.rs"]
mod acquisition_test;
#[path = "cross_sketch.rs"]
mod cross_sketch;
#[path = "selection.rs"]
mod selection;

/// Clear of the origin, the toolbar and each other.
pub(super) const FIRST: [i32; 2] = [560, 620];
pub(super) const SECOND: [i32; 2] = [980, 640];
pub(super) const EMPTY: [i32; 2] = [1100, 700];
const CANDIDATE_LIST_ABOVE_ROW: f32 = 30.;

pub(super) fn open_xy_sketch_fixture(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::scenario_root().join(relative);
    let name = source
        .file_name()
        .and_then(|n| n.to_str())
        .expect("fixture file name");
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap_or_else(|error| panic!("open {path:?}: {error}"));
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
    let center = world.run_in_window("Model", "Sketch1").center();
    let position = diagnostics::pointer_pixels(center);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.double_click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
    world.sketch_baseline = Some(world.canvas_without_sketches());
    world.remember_edited_sketch(Vec::new());
}

fn toggle_center_point_format(world: &mut ApplicationWorld) {
    let panel = world.run("Format").center();
    world.click([panel[0] as i32, panel[1] as i32 - 35]);
    world.pump(Vec::new());
    world.click_text("Center Point");
    world.pump(Vec::new());
}
pub(super) fn set_center_point_format(world: &mut ApplicationWorld, enabled: bool) {
    assert!(
        world.state().sketch_selection.entities.is_empty(),
        "expected no selected geometry"
    );
    if world.state().center_point_format != enabled {
        toggle_center_point_format(world);
    }
    assert_eq!(
        world.state().center_point_format,
        enabled,
        "Center Point mode"
    );
}
pub(super) fn open_context_menu(world: &mut ApplicationWorld, at: [i32; 2]) {
    world.right_click(at);
    world.pump(Vec::new());
}
pub(super) fn choose_center_point(world: &mut ApplicationWorld) {
    world.click_text("Center Point");
    world.pump(Vec::new());
    world.hover(EMPTY);
}
fn placed_point_pixels(world: &mut ApplicationWorld) -> Vec<[i32; 2]> {
    let geometry = world.edited_geometry();
    let mut positions: Vec<[f64; 2]> = geometry
        .points()
        .iter()
        .filter(|point| point.position != [0., 0.])
        .map(|point| point.position)
        .collect();
    positions.sort_by(|a, b| a[0].total_cmp(&b[0]).then_with(|| a[1].total_cmp(&b[1])));
    positions
        .into_iter()
        .map(|pos| world.sketch_pixel_of(pos))
        .collect()
}
fn first_pair_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    placed_point_pixels(world)
        .into_iter()
        .next()
        .expect("expected first regular point in sketch")
}
fn second_pair_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    placed_point_pixels(world)
        .into_iter()
        .nth(1)
        .expect("expected second regular point in sketch")
}
fn expect_placed_points(world: &mut ApplicationWorld, count: usize) {
    let geometry = world.edited_geometry();
    let placed = geometry
        .points()
        .iter()
        .filter(|point| point.position != [0., 0.])
        .count();
    assert_eq!(placed, count, "placed points");
}

#[given(
    regex = r"^`(fixtures/cad/(?:planar-sketch-empty-xy|point/conversion-pair)\.opd)` is open with its XY sketch active and Ready$"
)]
fn open_xy_fixture_ready(world: &mut ApplicationWorld, relative: String) {
    open_xy_sketch_fixture(world, &relative);
}
#[given("Center Point is enabled in Format")]
fn center_point_enabled_in_format(world: &mut ApplicationWorld) {
    set_center_point_format(world, true);
}
#[given("the user enables Center Point and starts Point in center-point mode")]
fn enable_center_point_and_start(world: &mut ApplicationWorld) {
    set_center_point_format(world, true);
    world.select_point_tool();
    world.expect_status("Select center point");
}
#[given("the user starts Point in center-point mode")]
#[when("the user starts Point in center-point mode")]
fn start_point_in_center_mode(world: &mut ApplicationWorld) {
    set_center_point_format(world, true);
    world.select_point_tool();
    world.expect_status("Select center point");
}
#[given("the user starts Point")]
fn user_starts_point(world: &mut ApplicationWorld) {
    world.select_point_tool();
}
#[when("the user press Escape without placing a point")]
fn cancel_unplaced_point(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}
#[then("no new point marker is visible")]
fn no_marker_after_cancel(world: &mut ApplicationWorld) {
    world.expect_edited_sketch_retained();
    world.expect_point_mark(FIRST, PointMark::Absent);
    world.expect_point_mark(SECOND, PointMark::Absent);
}
#[then("the menu closes and Ready remains displayed")]
fn menu_closed_and_ready(world: &mut ApplicationWorld) {
    world.expect_no_text("Repeat Point");
    world.expect_ready();
}
// point-03
#[when("I press Escape twice without clicking the canvas")]
#[when("the user press Escape twice without clicking the canvas")]
fn escape_twice(world: &mut ApplicationWorld) {
    world.escape();
    world.escape();
    world.pump(Vec::new());
}
#[when("the user right-click empty canvas to inspect the refreshed state")]
#[when("I right-click empty canvas to inspect state")]
#[when("the user right-click empty canvas to inspect state")]
fn right_click_empty(world: &mut ApplicationWorld) {
    open_context_menu(world, EMPTY);
}
#[then("Ready is displayed and the menu offers Repeat Point, Center Point")]
#[then("the status is Ready and the menu offers Repeat Point, Center Point")]
fn ready_with_menu(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_text("Repeat Point");
    world.expect_text("Center Point");
}
#[then("no new point marker is retained")]
fn no_new_point(world: &mut ApplicationWorld) {
    expect_placed_points(world, 0);
}
#[then("the Ready-state menu closes")]
fn menu_closed(world: &mut ApplicationWorld) {
    world.expect_no_text("Repeat Point");
}
// point-04
#[when("the user starts Point and places one center point")]
fn start_point_and_place_one(world: &mut ApplicationWorld) {
    world.select_point_tool();
    world.sketch_click(FIRST);
    world.hover(EMPTY);
}
#[then("the center-point cross remains visible")]
fn center_point_cross_visible(world: &mut ApplicationWorld) {
    world.expect_point_mark(FIRST, PointMark::Cross);
}
#[then("the point cross disappears")]
fn cross_gone(world: &mut ApplicationWorld) {
    world.expect_point_mark(FIRST, PointMark::Absent);
}
#[then("the point cross returns at its prior visible location")]
fn cross_back(world: &mut ApplicationWorld) {
    world.expect_point_mark(FIRST, PointMark::Cross);
}
// point-05
#[given("the Format Center Point toggle is off")]
fn format_off(world: &mut ApplicationWorld) {
    set_center_point_format(world, false);
}
#[when("I invoke Point")]
#[when("the user invoke Point")]
fn invoke_point(world: &mut ApplicationWorld) {
    world.select_point_tool();
}
#[then("the prompt is Select Sketch Point")]
fn prompt_regular(world: &mut ApplicationWorld) {
    world.expect_status("Select Sketch Point");
}
#[when("I click two separate canvas positions")]
#[when("the user click two separate canvas positions")]
fn click_two(world: &mut ApplicationWorld) {
    world.sketch_click(FIRST);
    world.sketch_click(SECOND);
    world.hover(EMPTY);
}
#[then("both dot-style markers appear")]
fn both_dots(world: &mut ApplicationWorld) {
    world.expect_point_mark(FIRST, PointMark::Dot);
    world.expect_point_mark(SECOND, PointMark::Dot);
}
#[then("Point remains available after each placement")]
fn point_stays(world: &mut ApplicationWorld) {
    world.expect_status("Select Sketch Point");
}
#[then("Ready is displayed with both point markers retained")]
fn ready_with_both(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_point_mark(FIRST, PointMark::Dot);
    world.expect_point_mark(SECOND, PointMark::Dot);
}
fn expect_point_role(world: &mut ApplicationWorld, at: [i32; 2], center: bool) {
    let geometry = world.edited_geometry();
    let point = geometry
        .points()
        .iter()
        .find(|point| {
            let px = world.sketch_pixel_of(point.position);
            (px[0] - at[0]).abs() <= 2 && (px[1] - at[1]).abs() <= 2
        })
        .unwrap_or_else(|| panic!("point at {at:?}: expected an authored point"));
    assert_eq!(
        geometry.is_center_point(point.id),
        center,
        "point role at {at:?}"
    );
}
// point-06 and point-07
#[given("the first regular point is the conversion target and the second is the unchanged point")]
fn verify_conversion_pair(world: &mut ApplicationWorld) {
    let pixels = placed_point_pixels(world);
    assert_eq!(pixels.len(), 2, "expected two regular points in fixture");
    expect_point_role(world, pixels[0], false);
    expect_point_role(world, pixels[1], false);
}
#[when("the user right-click the first point and choose Center Point")]
#[when("I right-click the first point and choose Center Point")]
fn convert_first(world: &mut ApplicationWorld) {
    let first = first_pair_pixel(world);
    open_context_menu(world, first);
    choose_center_point(world);
}
#[then("its selected marker is a cross")]
#[then("the point is a Center Point again")]
fn first_is_cross(world: &mut ApplicationWorld) {
    let first = first_pair_pixel(world);
    expect_point_role(world, first, true);
    world.expect_point_mark(first, PointMark::Cross);
}
#[then("reopening its context menu shows Center Point checked")]
fn reopened_checked(world: &mut ApplicationWorld) {
    let first = first_pair_pixel(world);
    open_context_menu(world, first);
    assert!(
        world.checked("Center Point"),
        "expected Center Point checked"
    );
}
#[when("the user choose Center Point again")]
#[when("I choose Center Point again")]
fn choose_again(world: &mut ApplicationWorld) {
    choose_center_point(world);
}
#[then("the first point returns to a dot marker")]
#[then("the point returns to its dot marker")]
fn first_is_dot(world: &mut ApplicationWorld) {
    let first = first_pair_pixel(world);
    world.expect_point_mark(first, PointMark::Dot);
    expect_point_role(world, first, false);
}
#[then("the separate point retains its dot marker at its displayed location")]
fn second_is_dot(world: &mut ApplicationWorld) {
    let second = second_pair_pixel(world);
    world.expect_point_mark(second, PointMark::Dot);
    expect_point_role(world, second, false);
}
#[given("the user has converted the first regular point to Center Point")]
fn converted_first_pair(world: &mut ApplicationWorld) {
    verify_conversion_pair(world);
    convert_first(world);
    let first = first_pair_pixel(world);
    expect_point_role(world, first, true);
    world.expect_point_mark(first, PointMark::Cross);
}
#[when("the user reopen the point context menu")]
#[when("I reopen the point context menu")]
fn reopen_menu(world: &mut ApplicationWorld) {
    let first = first_pair_pixel(world);
    open_context_menu(world, first);
}
#[then("Center Point is checked")]
fn is_checked(world: &mut ApplicationWorld) {
    assert!(
        world.checked("Center Point"),
        "expected Center Point checked"
    );
}
// point-08
#[given("no geometry is selected and Center Point is enabled in Format")]
fn format_on(world: &mut ApplicationWorld) {
    set_center_point_format(world, true);
}
#[then("the prompt is Select center point")]
fn prompt_center(world: &mut ApplicationWorld) {
    world.expect_status("Select center point");
}
#[when("I click empty canvas and press Escape")]
#[when("the user click empty canvas and press Escape")]
fn click_and_escape(world: &mut ApplicationWorld) {
    world.sketch_click(FIRST);
    world.escape();
    world.pump(Vec::new());
    world.hover(EMPTY);
}
#[then("a center point remains at that location")]
fn center_remains(world: &mut ApplicationWorld) {
    world.expect_point_mark(FIRST, PointMark::Cross);
}
#[then("existing regular points retain their dot-style type")]
fn regular_retained(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let points: Vec<_> = geometry
        .points()
        .iter()
        .filter(|point| point.position != [0., 0.])
        .collect();
    let mut center_count = 0;
    let mut regular_count = 0;
    for point in points {
        let pixel = world.sketch_pixel_of(point.position);
        if (pixel[0] - FIRST[0]).abs() <= 2 && (pixel[1] - FIRST[1]).abs() <= 2 {
            assert!(geometry.is_center_point(point.id), "placed point role");
            center_count += 1;
        } else {
            assert!(!geometry.is_center_point(point.id), "existing point role");
            world.expect_point_mark(pixel, PointMark::Dot);
            regular_count += 1;
        }
    }
    assert_eq!(center_count, 1, "expected 1 newly placed center point");
    assert!(
        regular_count >= 1,
        "expected existing regular points to remain"
    );
}
// point-10
#[when("the user clicks the same sketch location twice and presses Escape")]
#[when("the user click the same canvas location twice and press Escape")]
fn click_twice(world: &mut ApplicationWorld) {
    world.sketch_click(FIRST);
    world.sketch_click(FIRST);
    world.escape();
    world.pump(Vec::new());
}
#[then("no validation dialog appears")]
fn no_dialog(world: &mut ApplicationWorld) {
    world.expect_no_text("Warning");
}
#[when("the user open Select Other at the overlapping location and expand its candidate list")]
fn open_select_other(world: &mut ApplicationWorld) {
    open_context_menu(world, FIRST);
    world.click_text("Select Other");
    world.pump(Vec::new());
}
#[then("the list contains two point candidates")]
fn two_candidates(world: &mut ApplicationWorld) {
    let row = world.run("Select Other").clone();
    let candidates = world
        .frame
        .runs
        .iter()
        .filter(|run| run.text == "Point" && run.minimum[0] > row.maximum[0])
        .filter(|run| run.minimum[1] > row.minimum[1] - CANDIDATE_LIST_ABOVE_ROW)
        .count();
    assert_eq!(candidates, 2, "candidates in {:?}", world.text());
}
// point-12
#[when("the user expand the Create panel")]
fn expand_create_for_point(world: &mut ApplicationWorld) {
    super::super::ribbon_panel_expansion::click_expansion_arrow(world, "Create");
    world.pump(Vec::new());
}
#[then("Precise Input is available")]
fn precise_input_available_for_point(world: &mut ApplicationWorld) {
    let command = world.run_in_window("##ribbon-additional-Create", "PreciseInput");
    assert_eq!(command.alpha, u8::MAX, "expected Precise Input enabled");
    world.expect_status("Select center point");
}
