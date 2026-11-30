// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for scenarios 01, 05, 06, 07, 08, and 09 of `slot-center-to-center`.
use super::super::ApplicationWorld;
use super::slot_center_to_center_helpers as h;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{LineRelation, PlanarConstraint};
use oblikovati_viewport::ViewportPhysicalKey;

fn count_lines_and_arcs(world: &mut ApplicationWorld) -> (usize, usize) {
    let g = world.edited_geometry();
    (g.lines().len(), g.arcs().len())
}

fn baseline_counts() -> (usize, usize, usize) {
    h::CTX.with(|slot| {
        let ctx = slot.borrow();
        (ctx.baseline_lines, ctx.baseline_arcs, ctx.baseline_dof)
    })
}

fn assert_slot_added(world: &mut ApplicationWorld) {
    let (base_lines, base_arcs, _) = baseline_counts();
    let (lines, arcs) = count_lines_and_arcs(world);
    assert_eq!(lines, base_lines + 3, "expected 2 slot sides + centerline");
    assert_eq!(arcs, base_arcs + 2, "expected 2 semicircular caps");
}

fn assert_no_slot_added(world: &mut ApplicationWorld) {
    let (base_lines, base_arcs, _) = baseline_counts();
    let (lines, arcs) = count_lines_and_arcs(world);
    assert_eq!(lines, base_lines, "expected no retained slot lines");
    assert_eq!(arcs, base_arcs, "expected no retained slot caps");
}

// slot-center-to-center-01
#[when("the user selects Center to Center Slot and supply two centers and a width point")]
fn select_and_place_pointer_slot(world: &mut ApplicationWorld) {
    h::record_baseline(world);
    h::start_slot_tool(world);
    world.sketch_click(h::FIRST_CENTER);
    world.sketch_click(h::SECOND_CENTER);
    world.sketch_click(h::WIDTH_POINT);
    world.hover(h::CLEAR_POINTER);
}

#[then(
    "a closed-looking slot with straight sides, rounded caps and construction centerline remains"
)]
fn verify_slot_topology(world: &mut ApplicationWorld) {
    assert_slot_added(world);
    let geom = world.edited_geometry();
    let boundary_lines = geom
        .lines()
        .iter()
        .filter(|l| !geom.is_construction(l.id).unwrap_or(false))
        .count();
    let construction_lines = geom
        .lines()
        .iter()
        .filter(|l| geom.is_construction(l.id).unwrap_or(false))
        .count();
    assert_eq!(boundary_lines, 2, "expected 2 straight boundary sides");
    assert_eq!(construction_lines, 1, "expected 1 construction centerline");
    assert_eq!(geom.arcs().len(), 2, "expected 2 rounded caps");
}

#[then("tangent and parallel glyphs are visible at commitment")]
fn verify_tangent_and_parallel_glyphs(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let tangents = geom
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineTangent { .. }))
        .count();
    let parallels = geom
        .constraints()
        .iter()
        .filter(|c| {
            matches!(
                c.relation,
                PlanarConstraint::Lines {
                    relation: LineRelation::Parallel,
                    ..
                }
            )
        })
        .count();
    assert_eq!(tangents, 4, "expected 4 tangent relations");
    assert_eq!(parallels, 1, "expected 1 parallel relation");
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
    let texts: Vec<&str> = world.frame.runs.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(
        texts.iter().filter(|t| **t == "T").count(),
        4,
        "expected 4 visible tangent T glyphs in {texts:?}"
    );
    assert_eq!(
        texts.iter().filter(|t| **t == "//").count(),
        2,
        "expected 2 visible // parallel glyphs in {texts:?}"
    );
}

// slot-center-to-center-05
#[given("the user starts Center to Center Slot and selects two distinct centers")]
fn start_and_select_two_centers(world: &mut ApplicationWorld) {
    h::record_baseline(world);
    h::start_slot_tool(world);
    world.sketch_click(h::FIRST_CENTER);
    world.sketch_click(h::SECOND_CENTER);
    world.expect_status("Select point on slot");
}

#[when("the user accepts the width")]
fn accept_width_pointer(world: &mut ApplicationWorld) {
    world.sketch_click(h::WIDTH_POINT);
}

#[then("the command returns to Select start center point")]
fn returns_to_start_center(world: &mut ApplicationWorld) {
    world.expect_status("Select start center point");
}

#[then("the accepted profile remains and Ready is shown")]
fn accepted_profile_and_ready(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_slot_added(world);
}

// slot-center-to-center-06
#[given("the sketch is Ready with 186 dimensions needed")]
fn ready_with_186(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(186);
}

#[when("the user starts Center to Center Slot and select its start center")]
fn start_and_select_start_center(world: &mut ApplicationWorld) {
    h::start_slot_tool(world);
    world.sketch_click(h::FIRST_CENTER);
}

#[then("the prompt changes to Select end center point")]
fn prompt_select_end_center(world: &mut ApplicationWorld) {
    world.expect_status("Select end center point");
}

#[then("Ready returns without a retained slot or centerline")]
fn ready_without_slot(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_no_slot_added(world);
}

#[then("the solver readout remains 186 dimensions needed")]
fn readout_remains_186(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(186);
}

// slot-center-to-center-07
#[given("the user starts Center to Center Slot and selects its start center")]
#[given("the user starts Center to Center Slot and selects a start center")]
fn given_start_and_select_start_center(world: &mut ApplicationWorld) {
    h::record_baseline(world);
    h::start_slot_tool(world);
    world.sketch_click(h::FIRST_CENTER);
    world.expect_status("Select end center point");
}

#[when("the user selects a distinct end center")]
fn select_distinct_end_center(world: &mut ApplicationWorld) {
    world.sketch_click(h::SECOND_CENTER);
    world.hover(h::WIDTH_POINT);
}

#[then("the prompt changes to Select point on slot with one size field")]
fn prompt_point_on_slot_one_field(world: &mut ApplicationWorld) {
    world.expect_status("Select point on slot");
    let hud = world
        .state()
        .sketch_hud
        .expect("expected active HUD field at width stage");
    assert_eq!(hud.fields.len(), 1, "expected exactly 1 width size field");
}

#[then("the partial profile and centerline are discarded")]
fn partial_discarded(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_no_slot_added(world);
}

#[then("the baseline solver readout returns")]
fn baseline_readout_returns(world: &mut ApplicationWorld) {
    let (_, _, base_dof) = baseline_counts();
    assert_eq!(world.dimensions_needed(), base_dof, "baseline DOF");
}

// slot-center-to-center-08
#[given("the user starts Center to Center Slot")]
fn given_start_slot(world: &mut ApplicationWorld) {
    h::start_slot_tool(world);
}

#[when("the user selects the start and end centers")]
fn when_select_start_and_end(world: &mut ApplicationWorld) {
    world.sketch_click(h::FIRST_CENTER);
    world.sketch_click(h::SECOND_CENTER);
    world.hover(h::WIDTH_POINT);
}

#[when("the user presses 3 and Enter in the point-on-slot field separately")]
fn press_3_and_enter_separately(world: &mut ApplicationWorld) {
    h::type_digits_separately(world, "3");
    h::press_enter(world);
}

#[then("the slot and construction centerline are committed")]
fn slot_and_centerline_committed(world: &mut ApplicationWorld) {
    assert_slot_added(world);
}

#[when("the user presses Escape and Ctrl+Z")]
fn escape_and_undo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_dimensions_needed(190);
    world.undo();
}

#[then("the new slot disappears and the readout returns from 190 to 186")]
fn slot_disappears_190_to_186(world: &mut ApplicationWorld) {
    assert_no_slot_added(world);
    world.expect_dimensions_needed(186);
}

#[then("the slot and centerline return with readout 190")]
fn slot_returns_with_190(world: &mut ApplicationWorld) {
    assert_slot_added(world);
    world.expect_dimensions_needed(190);
}

// slot-center-to-center-09
#[given(
    "the user creates a Center to Center Slot with width 3 mm and exits the command in this session"
)]
fn create_width_3_slot_and_exit(world: &mut ApplicationWorld) {
    h::record_baseline(world);
    h::create_oblique_slot_with_width(world, "3");
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[given("the user undoes and redoes the creation")]
fn undo_and_redo_creation(world: &mut ApplicationWorld) {
    world.undo();
    assert_no_slot_added(world);
    world.redo();
    assert_slot_added(world);
}

#[when("the user opens Measure and select the cap as a Curve away from point snaps")]
fn open_measure_select_cap(world: &mut ApplicationWorld) {
    h::frame_for_curve_pick(world, 30.0);
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let cap_px = h::arc_point_pixel(world, 0, 0.25);
    world.sketch_click(cap_px);
    world.pump(Vec::new());
}

#[then("its Radius is 1.500 mm and Diameter is 3.000 mm")]
fn verify_cap_radius_1_5_diameter_3(world: &mut ApplicationWorld) {
    world.expect_measure("Selection 1: Curve");
    world.expect_measure("Radius 1.500 mm");
    world.expect_measure("Diameter 3.000 mm");
}

#[then("its arc Length is 4.712 mm and Angle is 180.00 degrees")]
fn verify_cap_length_4_712_angle_180(world: &mut ApplicationWorld) {
    world.expect_measure("Length 4.712 mm");
    world.expect_measure("Sweep 180.00 deg");
}

#[then("Measure closes and the slot remains")]
fn measure_closes_slot_remains(world: &mut ApplicationWorld) {
    assert!(
        world.window_text("Measure").is_empty(),
        "expected Measure window to close"
    );
    assert_slot_added(world);
}
