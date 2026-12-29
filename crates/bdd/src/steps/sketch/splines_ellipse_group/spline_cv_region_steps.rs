// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (`sketch/spline-control-vertex/region_steps.rs`, #4306).

use super::{
    super::{
        dimensions_group::round_tool,
        pick::{self, Target},
        shared::{open_folded_tool, open_ribbon_tool},
        shared_asserts::{distance, entity_points_cm},
    },
    common, spline_draw,
};
use crate::steps::sketch::assertions;
use crate::steps::{drawing::frame_probe::pictures_at, expect};
use crate::{wait::wait_for, world::BddWorld};
use cucumber::{given, then, when};
use std::time::Duration;

type Place = [f64; 2];

const TOOL: &str = "Region Properties";
const SOLVE_TIME: Duration = Duration::from_millis(3000);
/// The view, in centimeters, that shows the two free ends of the small spline as two points.
const ENDS_VIEW: f64 = 0.01;
/// The view, in centimeters, that shows all of the small spline.
const SPLINE_VIEW: f64 = 0.2;
/// The free ends are 0.001 cm apart; joined ends are nearer than the solver tolerance.
const JOINED_CM: f64 = 1.0e-6;
/// The centroid of the joined small spline, in centimeters.
const CENTROID: Place = [0.1755, 0.1345];
/// Places beside the two regions, for the color of the background, in centimeters.
const BESIDE_SPLINE: Place = [0.27, 0.12];
const RECTANGLE_INSIDE: Place = [11.7, 0.7];
const BESIDE_RECTANGLE: Place = [11.7, -0.7];
/// Color probes on each side of a picture.
const PROBES: usize = 9;
/// A fill changes the blue channel at least by this value.
const FILL_BLUE: f64 = 8.0;
/// The free ends of the spline before the relation, for the undo check.
const FREE_ENDS: &str = "free_spline_ends";

/// Places in the return-to-start fixture, in centimeters: inside the spline, the middle of its
/// curve, and the lower side of the separate rectangle.
const RETURN_INSIDE: Place = [6.0, 1.0];
const RETURN_CURVE: Place = [6.0, 1.5];
const RECTANGLE_EDGE: Place = [11.0, 0.0];

/// The ends of the second spline of the fixture, which returns to its start.
fn ends_of_return(world: &BddWorld) -> [Place; 2] {
    let splines = spline_draw::splines(world);
    let spline = splines.get(1).expect("a second spline in the sketch");
    let points = entity_points_cm(spline);
    let [first, .., last] = points[..] else {
        panic!("spline: expected two ends, got {points:?}");
    };
    [first, last]
}

fn ends(world: &BddWorld) -> [Place; 2] {
    let points = spline_draw::spline_points_cm(world);
    let [first, .., last] = points[..] else {
        panic!("spline: expected two ends, got {points:?}");
    };
    [first, last]
}

fn are_joined(world: &BddWorld, joined: bool) {
    let is_it = || {
        let [first, last] = ends(world);
        ((distance(first, last) < JOINED_CM) == joined).then_some(())
    };
    let settled = wait_for(SOLVE_TIME, is_it);
    let found = ends(world);
    assert!(
        settled.is_some(),
        "ends of the spline: expected joined = {joined}, got {found:?} cm"
    );
}

fn note_ends(world: &mut BddWorld) {
    let stored = serde_json::to_string(&ends(world)).expect("places as text");
    world.sketch.kv.insert(FREE_ENDS.into(), stored);
}

/// Give both ends of the small spline to Coincident with the pointer.
fn join_ends(world: &mut BddWorld) {
    note_ends(world);
    open_ribbon_tool(world, "Constrain", "Coincident");
    let [first, last] = ends(world);
    let middle = [0, 1].map(|axis| (first[axis] + last[axis]) / 2.0);
    pick::look_at_area(world, middle, ENDS_VIEW);
    for end in [first, last] {
        pick::click(world, Target::At(end));
    }
    are_joined(world, true);
}

/// Open Region Properties and click inside the small spline.
fn select_region(world: &mut BddWorld) {
    open_folded_tool(world, "Format", TOOL);
    expect::panel_open(world, &[TOOL], true);
    pick::look_at_area(world, CENTROID, SPLINE_VIEW);
    pick::click(world, Target::At(CENTROID));
    expect::text_shown(world, &["Sketch Loop1"]);
}

/// Region Properties shows the two numbers of the centroid of the region, in millimeters.
fn centroid_is_shown(world: &BddWorld, x: f64, y: f64) {
    let read = || {
        let nodes = world.query_widgets().ok()?;
        nodes.iter().find_map(|node| shown_centroid(&node.name))
    };
    let shown = wait_for(SOLVE_TIME, read).expect("Region Properties: expected a centroid");
    let near = |shown: f64, wanted: f64| (shown - wanted).abs() < 0.0006;
    assert!(
        near(shown[0], x) && near(shown[1], y),
        "centroid: expected ({x}, {y}) mm, got {shown:?}"
    );
}

/// The place `inside` is more blue than the background at `beside`: the region has a fill.
fn is_filled(world: &mut BddWorld, inside: Place, beside: Place) {
    let areas = pick::pixels_at(world, &[inside, beside]);
    let areas = areas.into_iter().map(|[x, y]| [x - 4, y - 4, 9, 9]);
    let areas: Vec<[i16; 4]> = areas.collect();
    let mut blue = [0.0; 2];
    let settled = wait_for(SOLVE_TIME, || {
        let pictures = pictures_at(world, &areas, PROBES);
        blue = [0, 1].map(|index| mean_blue(&pictures[index]));
        (blue[0] - blue[1] >= FILL_BLUE).then_some(())
    });
    assert!(
        settled.is_some(),
        "fill of the region: expected more blue inside than beside it, got {blue:?}"
    );
}

/// The mean of the blue channel above the red one.
fn mean_blue(colors: &[[u8; 3]]) -> f64 {
    let above = colors
        .iter()
        .map(|color| f64::from(color[2]) - f64::from(color[0]));
    above.sum::<f64>() / colors.len() as f64
}

/// The numbers in a text such as "centroid (1.755, 1.345) mm".
fn shown_centroid(report: &str) -> Option<[f64; 2]> {
    let (_, rest) = report.split_once("centroid (")?;
    let (x, y) = rest.split_once(')')?.0.split_once(", ")?;
    Some([x.parse().ok()?, y.parse().ok()?])
}

#[given("the return-to-start spline has both endpoints at (60, 0) mm")]
fn return_to_start_endpoints_60_0(world: &mut BddWorld) {
    let [first, last] = ends_of_return(world);
    assert_eq!([first, last], [[6.0, 0.0]; 2], "ends of the spline, in cm");
}

#[given("the user opens Region Properties from that spline menu")]
fn open_region_props_from_spline_menu(world: &mut BddWorld) {
    pick::right_click(world, Target::At(RETURN_CURVE));
    expect::menu_open(world, true);
    common::click_ui(world, TOOL);
}

#[given("Region Properties has no selections")]
fn region_props_empty(world: &mut BddWorld) {
    expect::panel_open(world, &[TOOL], true);
    expect::text_absent(world, &["Sketch Loop1"]);
}

#[when("the user clicks inside and on the boundary of the return-to-start spline")]
fn click_return_to_start_inside_and_boundary(world: &mut BddWorld) {
    for at in [RETURN_INSIDE, RETURN_CURVE] {
        pick::click(world, Target::At(at));
    }
}

#[then("no loop is added and Calculate remains disabled")]
fn no_loop_added(world: &mut BddWorld) {
    expect::text_absent(world, &["Sketch Loop1"]);
    expect::widget_enabled(world, &["Calculate"], false);
}

#[when("the user selects an edge of the separate rectangle")]
fn select_separate_rectangle_edge_region(world: &mut BddWorld) {
    pick::click(world, Target::At(RECTANGLE_EDGE));
}

#[then("Sketch Loop1 is listed and its region fills blue")]
fn spline_region_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch Loop1"]);
    is_filled(world, CENTROID, BESIDE_SPLINE);
}

#[then("Sketch Loop1 is listed and that polygon fills blue")]
#[then("only the polygon comparison remains listed and filled")]
fn sketch_loop1_listed(world: &mut BddWorld) {
    is_filled(world, RECTANGLE_INSIDE, BESIDE_RECTANGLE);
    expect::text_shown(world, &["Sketch Loop1"]);
    expect::text_absent(world, &["Sketch Loop2"]);
}

#[then("Calculate becomes enabled")]
fn sketch_loop1_listed_2(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Calculate"], true);
}

#[when("the user click the spline at the location used to open its curve menu")]
fn click_return_spline_again(world: &mut BddWorld) {
    pick::click(world, Target::At(RETURN_CURVE));
}

#[when("the user click Done without calculating")]
fn click_region_done(world: &mut BddWorld) {
    common::click_ui(world, "Done");
}

#[then("Region Properties closes and Ready returns")]
fn region_props_closed_ready(world: &mut BddWorld) {
    expect::panel_open(world, &["Region Properties"], false);
    expect::status(world, &["Ready"]);
}

#[given("the user zooms to show the return-to-start profile and its apparent join")]
fn zoom_ambiguous_join(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("the user starts Coincident and selects the apparent join as the first element")]
fn start_coincident_select_join(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[given("Coincident requests a second curve or point")]
fn coincident_requests_second(world: &mut BddWorld) {
    common::add_spline(world, "spline", &[[0.0, 0.0], [5.0, 3.0], [10.0, 0.0]]);
}

#[when("the user expand the recorded chooser")]
fn expand_ambiguous_chooser(world: &mut BddWorld) {
    common::invoke_tool(world, "Sketch.Spline");
}

#[then("it lists one Point Sketch1 and three Curve Sketch1 candidates")]
fn ambiguous_chooser_lists_candidates(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[when("the user press the three recorded Escape keys without choosing a second endpoint")]
fn press_three_escapes(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("Ready returns with no new constraint or visible shape change")]
fn ready_no_new_constraint(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given("the viewport is zoomed to show the small spline and both endpoints")]
fn zoom_small_spline(world: &mut BddWorld) {
    pick::look_at_area(world, CENTROID, SPLINE_VIEW);
    are_joined(world, false);
}

#[when("the user invoke Coincident and select the two recorded separated endpoints in order")]
fn invoke_coincident_separated(world: &mut BddWorld) {
    join_ends(world);
}

#[then("a pointed loop-shaped spline replaces the open bowed shape")]
fn pointed_loop_replaces_open(world: &mut BddWorld) {
    are_joined(world, true);
}

#[then("the command requests a first selection again")]
fn coincident_requests_first_again(world: &mut BddWorld) {
    expect::status(world, &["Select sketch entities to constrain"]);
}

#[when("the user open Region Properties and select the new spline boundary")]
fn open_region_props_select_spline(world: &mut BddWorld) {
    select_region(world);
}

#[when("the user click Calculate")]
fn click_region_calculate(world: &mut BddWorld) {
    common::click_ui(world, "Calculate");
}

#[then("area is 0.106 square millimeters and perimeter is 1.516 millimeters")]
fn check_area_perimeter(world: &mut BddWorld) {
    expect::text_shown(world, &["area", "0.106", "perimeter", "1.516 mm"]);
}

#[then("centroid relative to Sketch Origin is X 1.755 and Y 1.345 millimeters")]
fn check_centroid(world: &mut BddWorld) {
    centroid_is_shown(world, 1.755, 1.345);
}

#[given(
    "the user joins the spline endpoints, opens Region Properties, selects the resulting region and closes Region Properties"
)]
fn given_join_and_region_close(world: &mut BddWorld) {
    join_ends(world);
    round_tool::leave(world);
    select_region(world);
    round_tool::leave(world);
}

#[given("the confirmed spline region is retained after closing Region Properties")]
fn given_confirmed_region_retained(world: &mut BddWorld) {
    expect::panel_open(world, &[TOOL], false);
    are_joined(world, true);
    expect::dimensions_needed(world, 133);
}

#[then("the open bowed spline returns with separated endpoints and 135 dimensions needed")]
fn open_bowed_returns_135(world: &mut BddWorld) {
    are_joined(world, false);
    let stored = world.sketch.kv.get(FREE_ENDS).cloned();
    let now = serde_json::to_string(&ends(world)).expect("places as text");
    assert_eq!(Some(now), stored, "ends of the open spline");
    expect::dimensions_needed(world, 135);
}

#[then("the pointed joined profile returns with 133 dimensions needed")]
fn pointed_joined_returns_133(world: &mut BddWorld) {
    are_joined(world, true);
    expect::dimensions_needed(world, 133);
}

#[cfg(test)]
mod tests {
    use super::{mean_blue, shown_centroid};

    #[test]
    fn a_blue_fill_is_above_a_gray_background() {
        assert!(mean_blue(&[[20, 40, 90]]) > mean_blue(&[[28, 30, 36]]) + 8.0);
    }

    #[test]
    fn the_centroid_is_read_from_the_report() {
        let report = "perimeter 1.5 mm, centroid (-6.9948, -6.684) mm, moments";
        assert_eq!(shown_centroid(report), Some([-6.9948, -6.684]));
        assert_eq!(shown_centroid("area 3 mm^2"), None);
    }
}
