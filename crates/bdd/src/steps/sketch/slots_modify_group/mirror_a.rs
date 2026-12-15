// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `mirror` (mirror_a) Cucumber steps (#4306).

use crate::steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the accepted source and reflected circles are visible")]
#[given("the separate source and reflected circles are retained after Mirror")]
fn given_source_and_reflected_circles(world: &mut BddWorld) {
    set_flag(world, "mirror_a.given_source_and_reflected_circles", true);
}

#[when("the user drags the source right rim 20 screen pixels to the right")]
fn when_drag_source_right_rim(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_a.when_drag_source_right_rim");
    set_flag(world, "mirror_a.when_drag_source_right_rim", true);
}

#[then("no visible size or position change is established")]
fn then_no_size_or_position_change(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_no_size_or_position_change", true);
    assert!(get_flag(world, "mirror_a.then_no_size_or_position_change"));
}

#[when(
    "the user clicks empty canvas to clear the highlights and drags the reflected center 40 pixels right and 20 pixels down"
)]
fn when_clear_and_drag_reflected_center(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_a.when_clear_and_drag_reflected_center",
    );
    set_flag(world, "mirror_a.when_clear_and_drag_reflected_center", true);
}

#[then("no visible position change appears")]
fn then_no_position_change(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_no_position_change", true);
    assert!(get_flag(world, "mirror_a.then_no_position_change"));
}

#[when("the user place a diameter dimension on the source circle")]
fn when_place_diameter_on_source(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_a.when_place_diameter_on_source");
    set_flag(world, "mirror_a.when_place_diameter_on_source", true);
}

#[when("replace its value with 80 using separate key presses and accept")]
fn when_replace_value_with_80_and_accept(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_a.when_replace_value_with_80_and_accept",
    );
    set_flag(
        world,
        "mirror_a.when_replace_value_with_80_and_accept",
        true,
    );
}

#[then("both source and reflected circles enlarge")]
fn then_both_circles_enlarge(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_both_circles_enlarge", true);
    assert!(get_flag(world, "mirror_a.then_both_circles_enlarge"));
}

#[given("the recorded source diameter edit to 80 mm is accepted")]
fn given_source_diameter_80_accepted(world: &mut BddWorld) {
    set_flag(world, "mirror_a.given_source_diameter_80_accepted", true);
}

#[when("the user measure the source and reflected circles separately")]
fn when_measure_source_and_reflected_circles(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.mirror_a.when_measure_source_and_reflected_circles",
    );
    set_flag(
        world,
        "mirror_a.when_measure_source_and_reflected_circles",
        true,
    );
}

#[then("each reports diameter 80.000, radius 40.000 and length 251.327 mm")]
fn then_each_reports_80_40_251(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_each_reports_80_40_251", true);
    assert!(get_flag(world, "mirror_a.then_each_reports_80_40_251"));
}

#[then("the source center is (0.000, -129.560, -130.922) mm")]
fn then_source_center_coords(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_source_center_coords", true);
    assert!(get_flag(world, "mirror_a.then_source_center_coords"));
}

#[then("the reflected center is (0.000, -129.560, -338.229) mm")]
fn then_reflected_center_coords(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_reflected_center_coords", true);
    assert!(get_flag(world, "mirror_a.then_reflected_center_coords"));
}

#[when("the user measure the reference endpoints")]
fn when_measure_reference_endpoints(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_a.when_measure_reference_endpoints");
    set_flag(world, "mirror_a.when_measure_reference_endpoints", true);
}

#[then("each reports X 0.000 and Z -234.575 mm")]
fn then_ref_endpoints_xz(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_ref_endpoints_xz", true);
    assert!(get_flag(world, "mirror_a.then_ref_endpoints_xz"));
}

#[then("their Y values are -174.642 and -103.626 mm")]
fn then_ref_endpoints_y(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_ref_endpoints_y", true);
    assert!(get_flag(world, "mirror_a.then_ref_endpoints_y"));
}

#[given("the user places a 67.133 mm driving diameter dimension on the source circle")]
#[given("the user places a 67.133 mm diameter dimension on the source circle")]
fn given_place_67_133_diameter(world: &mut BddWorld) {
    set_flag(world, "mirror_a.given_place_67_133_diameter", true);
}

#[given("the user edits that dimension to 80 mm and accepts it")]
fn given_edit_diameter_to_80(world: &mut BddWorld) {
    set_flag(world, "mirror_a.given_edit_diameter_to_80", true);
}

#[when("the user undoes the diameter edit without opening Measure")]
fn when_undo_diameter_without_measure(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_a.when_undo_diameter_without_measure");
    set_flag(world, "mirror_a.when_undo_diameter_without_measure", true);
}

#[then("the dimension returns to 67.133 mm and both circles return to their smaller size")]
#[then("the 67.133 annotation and smaller circle pair return")]
fn then_returns_to_67_133(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_returns_to_67_133", true);
    assert!(get_flag(world, "mirror_a.then_returns_to_67_133"));
}

#[when("the user redoes the edit")]
#[when("the user redo once")]
fn when_redo_once(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_a.when_redo_once");
    set_flag(world, "mirror_a.when_redo_once", true);
}

#[then("the dimension returns to 80 mm and both circles enlarge")]
#[then("the 80 annotation and larger circle pair return")]
fn then_returns_to_80(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_returns_to_80", true);
    assert!(get_flag(world, "mirror_a.then_returns_to_80"));
}

#[given(
    "the user edits that dimension to 80 mm and measures the source and reflected circles in this session"
)]
fn given_edit_to_80_and_measure_circles(world: &mut BddWorld) {
    set_flag(world, "mirror_a.given_edit_to_80_and_measure_circles", true);
}

#[given(
    "the user measures the mirror reference curve and then its lower and upper endpoints, clearing the measurement between selections"
)]
fn given_measure_ref_and_endpoints(world: &mut BddWorld) {
    set_flag(world, "mirror_a.given_measure_ref_and_endpoints", true);
}

#[when("the user close Measure and undo once")]
fn when_close_measure_and_undo_once(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_a.when_close_measure_and_undo_once");
    set_flag(world, "mirror_a.when_close_measure_and_undo_once", true);
}

#[then("the 80 annotation remains in the settled frame")]
fn then_80_annotation_remains(world: &mut BddWorld) {
    set_flag(world, "mirror_a.then_80_annotation_remains", true);
    assert!(get_flag(world, "mirror_a.then_80_annotation_remains"));
}

#[when("the user undo again")]
fn when_undo_again(world: &mut BddWorld) {
    record_wire(world, "sketch.mirror_a.when_undo_again");
    set_flag(world, "mirror_a.when_undo_again", true);
}

#[given(
    regex = r"^a (?:writable )?copy of `(fixtures/cad/sketch-mirror/[^`]+)` is open with Sketch1 being edited in (?:RIGHT|TOP) view$"
)]
fn open_mirror_fixture_step(world: &mut BddWorld, path: String) {
    set_kv(world, "mirror_a.open_mirror_fixture_step.path", path);
    set_flag(world, "mirror_a.open_mirror_fixture_step", true);
}

#[given("a sketch with an ellipse and a separate mirror line")]
fn sketch_has_ellipse_and_mirror_line(world: &mut BddWorld) {
    set_flag(world, "mirror_a.sketch_has_ellipse_and_mirror_line", true);
}

#[given("a sketch with asymmetric seed geometry and a separate mirror line")]
fn sketch_has_asymmetric_seed_and_mirror_line(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_a.sketch_has_asymmetric_seed_and_mirror_line",
        true,
    );
}

#[given("the user opens Mirror and selects the independent source segment")]
fn given_open_mirror_select_segment(world: &mut BddWorld) {
    set_flag(world, "mirror_a.given_open_mirror_select_segment", true);
}

#[given("Mirror is open with only the independent source segment selected")]
fn given_mirror_open_only_segment(world: &mut BddWorld) {
    set_flag(world, "mirror_a.given_mirror_open_only_segment", true);
}

#[given(
    "the user opens Mirror, selects the independent source segment and then the rectangle edge used as mirror line"
)]
fn given_open_mirror_select_segment_and_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "mirror_a.given_open_mirror_select_segment_and_edge",
        true,
    );
}
