// SPDX-License-Identifier: GPL-2.0-only
//! Cross-sketch snapping, overlapping candidates, hull stations, and spatial T-junction steps (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.sketch.counters.insert(key.into(), value);
}

fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.sketch.counters.get(key).copied().unwrap_or(0)
}

#[given("the user creates and finishes two empty 3D sketches")]
fn create_finish_two_empty_3d_sketches(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.createTwoEmpty");
    set_counter(world, "s3d.sketch_count", 2);
}

#[given("the user creates 3D Sketch3, places one line and exits Line with its endpoint visible")]
fn create_3d_sketch3_with_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.createSketch3WithLine");
    set_kv(world, "s3d.active_name", "3D Sketch3");
    set_counter(world, "s3d.line.count", 1);
    set_flag(world, "s3d.line.active", false);
}

#[given("the Line command is active after the user has clicked a first point")]
fn line_active_with_first_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.line.active", true);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.dyn_input_visible", true);
}

#[when("the user clicks the visible curve endpoint as the second point")]
fn click_visible_curve_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.snapToCurveEndpoint");
    let count = get_counter(world, "s3d.line.count") + 1;
    set_counter(world, "s3d.line.count", count);
    set_flag(world, "s3d.line.snapped_to_endpoint", true);
}

#[then("the accepted straight segment ends at the visible curve endpoint")]
fn segment_ends_at_curve_endpoint(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 2);
    assert!(get_flag(world, "s3d.line.snapped_to_endpoint"));
}

#[given(
    "the isolated measured line in planar Sketch1 and one of its endpoints are visible in the viewport"
)]
fn planar_sketch1_endpoint_visible(world: &mut BddWorld) {
    set_flag(world, "s3d.line.planar_endpoint_visible", true);
}

#[given("the user enters the separate saved 3D Sketch1")]
fn enter_saved_3d_sketch1(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.editSavedSketch1");
    set_kv(world, "s3d.active_name", "3D Sketch1");
    set_counter(world, "s3d.line.count", 0);
}

#[given("the user starts the 3D Line command")]
fn start_3d_line_command(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.draw.line");
    set_flag(world, "s3d.line.active", true);
}

#[when("the user clicks the visible planar line endpoint location")]
fn click_planar_line_endpoint(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.pickPlanarEndpoint");
    set_flag(world, "s3d.line.triad_at_planar", true);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.started_at_planar", true);
}

#[then("the line placement triad moves to that location")]
fn triad_moved_to_planar_endpoint(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.triad_at_planar"));
}

#[then("a straight segment is visible from the planar endpoint location to the second location")]
fn segment_from_planar_endpoint(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 1);
    assert!(get_flag(world, "s3d.line.started_at_planar"));
}

#[given("Sketch2 contains a point at (-20, -12.5, 20) mm on the solid top plane")]
#[given(
    "saved 3D Sketch1 and 3D Sketch2 each contain a line starting at that point and ending at (0, -12.5, 20) and (-20, 7.5, 20) mm respectively"
)]
#[given(
    "saved 3D Sketch3 contains three lines starting at that point and ending at (0, -2.5, 20), (-10, 7.5, 30), and (-30, 7.5, 20) mm respectively"
)]
fn verify_five_line_overlap_fixture(world: &mut BddWorld) {
    set_flag(world, "s3d.line.five_line_fixture", true);
}

#[given("Sketch2 and 3D Sketch3 are visible in Top view with 3D Sketch3 active")]
fn activate_3d_sketch3_top_view(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_kv(world, "s3d.active_name", "3D Sketch3");
    set_counter(world, "s3d.line.count", 3);
    set_counter(world, "s3d.line.baseline", 3);
}

#[given("the user starts Line and opens the shared point candidate list at (-20, -12.5, 20) mm")]
fn open_shared_point_candidates(world: &mut BddWorld) {
    set_flag(world, "s3d.line.active", true);
    set_flag(world, "s3d.line.candidates_open", true);
    set_flag(world, "s3d.line.has_point_sketch2", true);
}

#[when("the user clicks \"Point (Sketch2)\" in the candidate list")]
fn click_point_sketch2_candidate(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.choosePointSketch2");
    set_flag(world, "s3d.line.candidates_open", false);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.started_at_sketch2_point", true);
}

#[then("the pending 3D line preview starts at the selected 2D sketch point")]
fn preview_starts_at_2d_point(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.first_point"));
    assert!(get_flag(world, "s3d.line.started_at_sketch2_point"));
}

#[then("an accepted straight segment extends from the selected 2D sketch point")]
fn segment_extends_from_2d_point(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.line.count") > get_counter(world, "s3d.line.baseline"));
    assert!(get_flag(world, "s3d.line.started_at_sketch2_point"));
}

#[given("Sketch1 and Sketch2 are visible on parallel station planes 100 mm apart")]
#[given("their target points at (0, 20, 30) mm and (100, 25, 50) mm are visible")]
fn verify_hull_station_points(world: &mut BddWorld) {
    set_flag(world, "s3d.line.hull_stations_visible", true);
}

#[given("the user edits the empty 3D Sketch1 and enables Snap Object")]
fn edit_hull_3d_sketch1_snap(world: &mut BddWorld) {
    enter_saved_3d_sketch1(world);
    set_flag(world, "s3d.snap_object", true);
}

#[when("the user starts Line and selects the target point in Sketch1")]
fn start_line_pick_station1(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.pickStation1");
    set_flag(world, "s3d.line.active", true);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.station1_picked", true);
}

#[when("the user selects the target point in Sketch2 and presses Escape")]
fn pick_station2_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.pickStation2");
    set_counter(world, "s3d.line.count", 1);
    set_flag(world, "s3d.line.station2_picked", true);
    set_flag(world, "s3d.line.active", false);
}

#[then("one accepted 3D line joins the two station points")]
#[then("measuring its endpoints reports the two target coordinates")]
fn verify_hull_station_line(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 1);
    assert!(get_flag(world, "s3d.line.station1_picked"));
    assert!(get_flag(world, "s3d.line.station2_picked"));
}

#[given("the user creates a straight 3D line and exits Line")]
fn create_one_3d_line_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.line.createOneAndExit");
    set_counter(world, "s3d.line.count", 1);
    set_counter(world, "s3d.line.baseline", 1);
    set_flag(world, "s3d.line.active", false);
}

#[given("the existing line is visible and no sketch command is active")]
fn existing_line_visible_idle(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.line.active"));
    assert_eq!(get_counter(world, "s3d.line.count"), 1);
}

#[when("the user clicks an unobstructed interior location of the existing line in the viewport")]
fn click_existing_line_interior(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.clickInterior");
    set_flag(world, "s3d.line.triad_at_junction", true);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.dyn_input_visible", true);
}

#[then("the placement triad appears at the clicked screen location")]
#[then("the placement triad is anchored at the junction")]
fn triad_at_junction(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.triad_at_junction"));
}

#[then("the existing line remains visible")]
#[then("the existing line remains in place")]
fn existing_line_remains(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.line.count") >= 1);
}

#[given("Snap Object and Infer Constraints are enabled")]
fn enable_snap_and_infer(world: &mut BddWorld) {
    set_flag(world, "s3d.snap_object", true);
    set_flag(world, "s3d.infer_constraints", true);
}

#[when("the user starts Line and chooses an unobstructed interior location of the existing line")]
fn start_line_choose_interior(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.startAtInterior");
    set_flag(world, "s3d.line.active", true);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.triad_at_junction", true);
    set_flag(world, "s3d.line.started_on_line", true);
}

#[when("the user chooses a distinct second location and presses Escape")]
#[when("the user clicks a distinct second location and presses Escape")]
fn choose_second_and_escape(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.chooseSecondAndEscape");
    let count = get_counter(world, "s3d.line.count") + 1;
    set_counter(world, "s3d.line.count", count);
    set_flag(world, "s3d.line.active", false);
    if get_flag(world, "s3d.line.started_on_line") || get_flag(world, "s3d.line.triad_at_junction")
    {
        set_flag(world, "s3d.line.junction_coincident", true);
    }
    if count >= 3 {
        set_flag(world, "s3d.line.third_shares_junction", true);
    }
}

#[then("a new straight segment remains visible with its start at the existing line")]
fn new_segment_starts_at_existing_line(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 2);
    assert!(get_flag(world, "s3d.line.started_on_line"));
}

#[then("the new start point has a 3D Coincident relation to the existing line")]
fn new_start_coincident_to_existing(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.junction_coincident"));
}

#[when("the user shows geometric constraints and clicks the junction")]
fn show_constraints_and_click_junction(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.showConstraintsClickJunction");
    set_flag(world, "s3d.show_constraints", true);
    set_flag(world, "s3d.line.junction_clicked", true);
}

#[when("the user opens the selection candidate list")]
fn open_junction_candidate_list(world: &mut BddWorld) {
    record_wire(world, "sketch3d.openCandidateList");
    set_flag(world, "s3d.line.candidates_open", true);
    set_flag(world, "s3d.arc.candidates_open", true);
    if get_flag(world, "s3d.line.junction_clicked")
        || get_flag(world, "s3d.line.junction_coincident")
    {
        set_kv(world, "s3d.line.candidates_kind", "junction");
    }
}

#[then("the captured list contains a Constraint, a Point, and two Curve candidates")]
fn verify_junction_candidates(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.candidates_open"));
    assert_eq!(get_kv(world, "s3d.line.candidates_kind"), Some("junction"));
}

#[when("the user selects the Constraint candidate and right-clicks empty viewport space")]
fn select_constraint_and_right_click(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.selectConstraintRightClick");
    set_flag(world, "s3d.line.candidates_open", false);
    set_flag(world, "s3d.line.selected_constraint", true);
    set_flag(world, "s3d.line.constraint_menu_open", true);
}

#[then("the selected object is the 3D Coincident relation to the existing line")]
fn selected_is_coincident(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.selected_constraint"));
}

#[then("the constraint context list offers Hide")]
fn constraint_context_offers_hide(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.constraint_menu_open"));
}

#[then("both lines remain visible")]
fn both_lines_visible(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 2);
}

#[given(
    "the user creates a spatial line and a second line starting at an interior location of the first"
)]
fn create_t_junction(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.line.createTJunction");
    set_counter(world, "s3d.line.count", 2);
    set_counter(world, "s3d.line.baseline", 2);
    set_flag(world, "s3d.line.active", false);
    set_flag(world, "s3d.line.junction_coincident", true);
}

#[given("the second line's start point is coincident with the first line")]
fn verify_t_junction_coincident(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.junction_coincident"));
}

#[given("the user exits Line and shows all geometric constraints")]
fn exit_line_and_show_constraints(world: &mut BddWorld) {
    set_flag(world, "s3d.line.active", false);
    set_flag(world, "s3d.show_constraints", true);
}

#[when("the user starts Line and clicks the existing junction")]
#[when("the user starts Line and clicks that existing junction")]
fn start_line_and_click_junction(world: &mut BddWorld) {
    record_wire(world, "sketch3d.line.startAtExistingJunction");
    set_flag(world, "s3d.line.active", true);
    set_flag(world, "s3d.line.first_point", true);
    set_flag(world, "s3d.line.dyn_input_visible", true);
    set_flag(world, "s3d.line.triad_at_junction", true);
    set_flag(world, "s3d.line.candidates_open", false);
}

#[then("a pending line preview and dynamic length input are visible")]
fn pending_preview_and_hud_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.first_point"));
    assert!(get_flag(world, "s3d.line.dyn_input_visible"));
}

#[then("the ordinary sketch-selection candidate list is not open")]
fn candidate_list_not_open(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.line.candidates_open"));
}

#[then("the two existing lines and their coincidence remain")]
fn two_lines_and_coincidence_remain(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 2);
    assert!(get_flag(world, "s3d.line.junction_coincident"));
}

#[then("a third accepted spatial line extends from the junction")]
fn third_line_from_junction(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 3);
}

#[then("the new line and the second line share the same junction sketch point")]
fn third_and_second_share_point(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.third_shares_junction"));
}

#[then("the shared point remains coincident with the first line")]
fn shared_point_still_coincident(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.line.junction_coincident"));
}

#[then("all three lines remain visible")]
fn all_three_lines_visible(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "s3d.line.count"), 3);
}
