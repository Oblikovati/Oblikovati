// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_a) Cucumber steps (#4306).

use super::{common, mirror_tool};
use crate::steps::expect;
use crate::steps::sketch::dimensions_group::{annotation, line_tool, round_tool};
use crate::steps::sketch::pick::{self, Target};
use crate::steps::sketch::{measure_tool, relation_checks, trace};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the accepted source and reflected circles are visible")]
#[given("the separate source and reflected circles are retained after Mirror")]
fn given_source_and_reflected_circles(world: &mut BddWorld) {
    expect::sketch_has(world, "circle", 2);
    relation_checks::relation_count(world, "equal", 1);
}

#[when("the user drags the source right rim 20 screen pixels to the right")]
fn when_drag_source_right_rim(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let Target::At(rim) = mirror_tool::rim(world, 0) else {
        unreachable!("a rim is a place")
    };
    mirror_tool::drag(world, rim, [20, 0]);
}

#[then("no visible size or position change is established")]
fn then_no_size_or_position_change(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when(
    "the user clicks empty canvas to clear the highlights and drags the reflected center 40 pixels right and 20 pixels down"
)]
fn when_clear_and_drag_reflected_center(world: &mut BddWorld) {
    pick::click(world, Target::Empty);
    expect::selected(world, 0);
    let center = mirror_tool::center(world, 1);
    mirror_tool::drag(world, center, [40, 20]);
}

#[then("no visible position change appears")]
fn then_no_position_change(world: &mut BddWorld) {
    trace::is_unchanged(world);
}

#[when("the user place a diameter dimension on the source circle")]
fn when_place_diameter_on_source(world: &mut BddWorld) {
    mirror_tool::add_diameter(world);
}

#[when("replace its value with 80 using separate key presses and accept")]
fn when_replace_value_with_80_and_accept(world: &mut BddWorld) {
    annotation::type_value(world, "80");
}

#[then("both source and reflected circles enlarge")]
fn then_both_circles_enlarge(world: &mut BddWorld) {
    mirror_tool::circles_are(world, "80", 80.0);
}

#[given("the recorded source diameter edit to 80 mm is accepted")]
fn given_source_diameter_80_accepted(world: &mut BddWorld) {
    mirror_tool::circles_are(world, "80", 80.0);
}

#[when("the user measure the source and reflected circles separately")]
fn when_measure_source_and_reflected_circles(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let rims = [0, 1].map(|number| mirror_tool::rim(world, number));
    measure_tool::select(world, &rims);
}

#[then("each reports diameter 80.000, radius 40.000 and length 251.327 mm")]
fn then_each_reports_80_40_251(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Diameter 80.000 mm",
            "Radius 40.000 mm",
            "Length 251.327 mm",
        ],
    );
}

#[then("the source center is (0.000, -129.560, -130.922) mm")]
fn then_source_center_coords(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, -129.560, -130.922"]);
}

#[then("the reflected center is (0.000, -129.560, -338.229) mm")]
fn then_reflected_center_coords(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, -129.560, -338.229"]);
}

#[when("the user measure the reference endpoints")]
fn when_measure_reference_endpoints(world: &mut BddWorld) {
    measure_tool::close(world);
    let ends = line_tool::both_ends(world, 0);
    measure_tool::select(world, &ends);
}

#[then("each reports X 0.000 and Z -234.575 mm")]
fn then_ref_endpoints_xz(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["0.000, -174.642, -234.575"]);
    measure_tool::reports_parts(world, &["0.000, -103.626, -234.575"]);
}

#[then("their Y values are -174.642 and -103.626 mm")]
fn then_ref_endpoints_y(world: &mut BddWorld) {
    measure_tool::reports_parts(world, &["-174.642"]);
    measure_tool::reports_parts(world, &["-103.626"]);
}

#[given("the user places a 67.133 mm driving diameter dimension on the source circle")]
#[given("the user places a 67.133 mm diameter dimension on the source circle")]
fn given_place_67_133_diameter(world: &mut BddWorld) {
    mirror_tool::add_diameter(world);
    annotation::type_value(world, "67.133");
    round_tool::leave(world);
    mirror_tool::circles_are(world, "67.133", 67.133);
}

#[given("the user edits that dimension to 80 mm and accepts it")]
fn given_edit_diameter_to_80(world: &mut BddWorld) {
    round_tool::change(world, "67.133", "80");
}

#[when("the user undoes the diameter edit without opening Measure")]
fn when_undo_diameter_without_measure(world: &mut BddWorld) {
    common::undo_step(world);
}

#[then("the dimension returns to 67.133 mm and both circles return to their smaller size")]
#[then("the 67.133 annotation and smaller circle pair return")]
fn then_returns_to_67_133(world: &mut BddWorld) {
    mirror_tool::circles_are(world, "67.133", 67.133);
}

#[when("the user redoes the edit")]
#[when("the user redo once")]
fn when_redo_once(world: &mut BddWorld) {
    common::redo_step(world);
}

#[then("the dimension returns to 80 mm and both circles enlarge")]
#[then("the 80 annotation and larger circle pair return")]
fn then_returns_to_80(world: &mut BddWorld) {
    mirror_tool::circles_are(world, "80", 80.0);
}

#[given(
    "the user edits that dimension to 80 mm and measures the source and reflected circles in this session"
)]
fn given_edit_to_80_and_measure_circles(world: &mut BddWorld) {
    round_tool::change(world, "67.133", "80");
    when_measure_source_and_reflected_circles(world);
}

#[given(
    "the user measures the mirror reference curve and then its lower and upper endpoints, clearing the measurement between selections"
)]
fn given_measure_ref_and_endpoints(world: &mut BddWorld) {
    let [lower, upper] = line_tool::both_ends(world, 0);
    for target in [line_tool::curve(world, 0), lower, upper] {
        measure_tool::clear(world);
        pick::click(world, target);
    }
}

#[when("the user close Measure and undo once")]
fn when_close_measure_and_undo_once(world: &mut BddWorld) {
    measure_tool::close(world);
    common::undo_step(world);
}

#[then("the 80 annotation remains in the settled frame")]
fn then_80_annotation_remains(world: &mut BddWorld) {
    mirror_tool::circles_are(world, "80", 80.0);
}

#[when("the user undo again")]
fn when_undo_again(world: &mut BddWorld) {
    common::undo_step(world);
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/sketch-mirror/[^`]+)` is open with Sketch1 being edited in (RIGHT|TOP) view$"
)]
fn open_mirror_fixture_step(world: &mut BddWorld, path: String, view: String) {
    common::open_fixture_on_sketch(world, &path, "Sketch1");
    common::set_view_orientation(world, &view);
}

#[given("a sketch with an ellipse and a separate mirror line")]
fn sketch_has_ellipse_and_mirror_line(world: &mut BddWorld) {
    expect::sketch_has(world, "ellipse", 1);
    expect::sketch_has(world, "line", 5);
}

#[given("a sketch with asymmetric seed geometry and a separate mirror line")]
fn sketch_has_asymmetric_seed_and_mirror_line(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
}

#[given("the user opens Mirror and selects the independent source segment")]
fn given_open_mirror_select_segment(world: &mut BddWorld) {
    let source = mirror_tool::source(world);
    mirror_tool::select(world, &[source]);
}

#[given("Mirror is open with only the independent source segment selected")]
fn given_mirror_open_only_segment(world: &mut BddWorld) {
    expect::panel_open(world, &["Mirror"], true);
    mirror_tool::picks_are(world, 1);
}

#[given(
    "the user opens Mirror, selects the independent source segment and then the rectangle edge used as mirror line"
)]
fn given_open_mirror_select_segment_and_edge(world: &mut BddWorld) {
    let targets = [mirror_tool::source(world), mirror_tool::edge(world)];
    mirror_tool::select(world, &targets);
}
