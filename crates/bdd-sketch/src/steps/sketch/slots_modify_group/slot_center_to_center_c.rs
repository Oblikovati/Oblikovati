// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the command Center to Center Slot in the live window: the width dimension (#4430).

use super::{
    super::{
        dimensions_group::{annotation, round_tool},
        measure_tool,
        pick::{self, Target},
        primitives_group::rect_tool,
        shared::open_ribbon_tool,
    },
    common, slot_tool,
};
use crate::steps::expect;
use crate::steps::sketch::shared_asserts::active_sketch_entities;
use crate::steps::sketch::trace;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the numeric entry clears while the width stage remains active")]
fn numeric_entry_clears_while_width_stage_remains(world: &mut BddWorld) {
    slot_tool::asks_for_width(world);
    rect_tool::typed_size_is_gone(world, "Width");
}

#[then("Ready returns with 34 dimensions needed and no new visible slot")]
fn ready_returns_with_34_dimensions_needed_and(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    slot_tool::needs(world, 34);
    slot_tool::nothing_new(world);
}

#[given(
    "the user creates an oblique Center to Center Slot using numeric width 3 mm and exits the command"
)]
fn creates_an_oblique_center_to_center_slot(world: &mut BddWorld) {
    slot_tool::draw_with_width(world, "3");
    slot_tool::leave(world);
}

#[given("the oblique slot has numeric width 3")]
fn oblique_slot_has_numeric_width_3(world: &mut BddWorld) {
    slot_tool::is_drawn(world);
    annotation::shown(world, &["3"]);
}

#[when("the user activates Dimension and click its width annotation")]
#[given("the user opens the width annotation editor")]
fn activates_dimension_and_click_its_width_annotation(world: &mut BddWorld) {
    rect_tool::open_editor(world, "3");
}

#[then("Edit Dimension d18 displays 3 mm")]
#[then("d18 still displays 3 mm")]
fn edit_dimension_d18_displays_3_mm(world: &mut BddWorld) {
    round_tool::editor_holds(world, "d18", "3 mm");
}

#[when("the user enters 4 and press Escape")]
fn enters_4_and_press_escape(world: &mut BddWorld) {
    rect_tool::type_and_escape(world, "4");
}

#[when("the user reopens the same annotation")]
fn reopens_same_annotation(world: &mut BddWorld) {
    rect_tool::reopen(world);
}

#[when("the user enters 4 and press Return")]
fn enters_4_and_press_return(world: &mut BddWorld) {
    annotation::type_value(world, "4");
}

#[then("the editor closes and the slot visibly widens with annotation 4")]
fn editor_closes_and_slot_visibly_widens_with(world: &mut BddWorld) {
    round_tool::editor_closed(world);
    annotation::shown(world, &["4"]);
    slot_tool::is_wide(world, 4.0);
}

#[then("the centerline also moves on screen")]
fn centerline_also_moves_on_screen(world: &mut BddWorld) {
    slot_tool::centerline_moved(world);
}

#[then("Ready reports 38 dimensions needed and the wider slot remains")]
fn ready_reports_38_dimensions_needed_and_wider(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    slot_tool::needs(world, 38);
    slot_tool::is_wide(world, 4.0);
}

#[given(
    "the reconstructed oblique slot has fixed cap centers and a 3 mm width dimension named d18"
)]
fn reconstructed_oblique_slot_has_fixed_cap_centers(world: &mut BddWorld) {
    slot_tool::is_wide(world, 3.0);
    rect_tool::open_editor(world, "3");
    round_tool::editor_holds(world, "d18", "3 mm");
    slot_tool::leave(world);
}

#[given("the user edits the width annotation d18 to 4 mm and accepts it in this session")]
#[given("the user edits the width annotation from 3 mm to 4 mm and accepts it in this session")]
fn edits_width_annotation_d18_to_4_mm(world: &mut BddWorld) {
    rect_tool::change(world, "3", "4");
}

#[then("both report radius 2.000 mm, diameter 4.000 mm and arc length 6.283 mm")]
fn both_report_radius_2_000_mm_diameter(world: &mut BddWorld) {
    slot_tool::both_caps_report(
        world,
        &["Radius 2.000 mm", "Diameter 4.000 mm", "Length 6.283 mm"],
    );
}

#[then("both sweeps are 180.00 degrees")]
fn both_sweeps_are_180_00_degrees(world: &mut BddWorld) {
    slot_tool::both_caps_report(world, &["Angle 180.00 deg"]);
}

#[then("their center distance is 8.847 mm and maximum distance is 12.847 mm")]
fn their_center_distance_is_8_847_mm(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &["Center Distance 8.847 mm", "Maximum Distance 12.847 mm"],
    );
}

#[then("their displayed centers are (0.000, -1.248, 9.383) and (0.000, -3.723, 0.889) mm")]
fn their_displayed_centers_are_0_000_1(world: &mut BddWorld) {
    measure_tool::reports(
        world,
        &[
            "Center Point (0.000, -1.248, 9.383) mm",
            "Center Point (0.000, -3.723, 0.889) mm",
        ],
    );
}

#[given("the reconstructed slot outline is visible")]
fn reconstructed_slot_outline_is_visible(world: &mut BddWorld) {
    slot_tool::has_caps(world);
}

#[given("the user opens and closes Measure and presses Escape")]
fn opens_and_closes_measure_and_presses_escape(world: &mut BddWorld) {
    measure_tool::open(world);
    measure_tool::close(world);
    common::tap_key_step(world, "Escape");
}

#[then("the narrower profile and width annotation 3 return")]
fn narrower_profile_and_width_annotation_3_return(world: &mut BddWorld) {
    slot_tool::is_wide(world, 3.0);
    annotation::shown(world, &["3"]);
}

#[then("the wider profile and width annotation 4 return")]
fn wider_profile_and_width_annotation_4_return(world: &mut BddWorld) {
    slot_tool::is_wide(world, 4.0);
    annotation::shown(world, &["4"]);
}

#[then("the readout remains 38 dimensions needed")]
fn readout_remains_38_dimensions_needed(world: &mut BddWorld) {
    slot_tool::needs(world, 38);
}

#[given(
    "an arch-shaped spline and two reconstructed straight-slot outlines are visible with 39 dimensions needed"
)]
fn an_arch_shaped_spline_and_two_reconstructed(world: &mut BddWorld) {
    slot_tool::needs(world, 39);
    slot_tool::has_caps(world);
}

#[given("an arch-shaped spline and two reconstructed straight-slot outlines are visible")]
fn an_arch_shaped_spline_and_two_reconstructed_2(world: &mut BddWorld) {
    slot_tool::has_caps(world);
}

#[given("the arch is the retained result of Mirror with Self Symmetric enabled")]
fn arch_is_retained_result_of_mirror_with(world: &mut BddWorld) {
    let has_spline = active_sketch_entities(world)
        .iter()
        .any(|e| e.kind.to_ascii_lowercase().contains("spline"));
    assert!(
        has_spline,
        "expected an arch-shaped spline in the active sketch"
    );
}

fn start_slot_on_existing_curve(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let mid = active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "line" && !e.construction)
        .and_then(|e| {
            let pts = common::entity_points_cm(&e);
            (pts.len() >= 2).then(|| [(pts[0][0] + pts[1][0]) * 0.5, (pts[0][1] + pts[1][1]) * 0.5])
        })
        .expect("a non-construction line in the sketch for the slot start center");
    open_ribbon_tool(world, "Sketch", "Slot");
    slot_tool::asks_for_start(world);
    pick::click(world, Target::At(mid));
    slot_tool::asks_for_end(world);
}

#[given(
    "the user starts Center to Center Slot, clicks the first center at (1500, 900), enters length 10, angle 0 and width 4, and accepts the trial"
)]
fn starts_slot_enters_10_0_4_accepts(world: &mut BddWorld) {
    start_slot_on_existing_curve(world);
    rect_tool::keys(world, &["10", "Tab", "0", "Return"]);
    slot_tool::asks_for_width(world);
    rect_tool::keys(world, &["4", "Return"]);
    slot_tool::asks_for_start(world);
}

#[given("the user exits the command with Escape")]
fn exits_command_with_escape(world: &mut BddWorld) {
    slot_tool::leave(world);
}

#[when("the user starts Center to Center Slot and clicks the first center at (1500, 900)")]
fn starts_center_to_center_slot_and_clicks(world: &mut BddWorld) {
    start_slot_on_existing_curve(world);
}

#[then("lower geometry appears with a changed outline of the earlier spline")]
fn lower_geometry_appears_with_a_changed_outline(world: &mut BddWorld) {
    trace::is_changed(world);
}

#[then("the lower geometry and loop-like spline outline return with readout 40")]
fn lower_geometry_returns(world: &mut BddWorld) {
    trace::is_changed(world);
    slot_tool::needs(world, 40);
}

#[then("the lower trial geometry disappears and the earlier arch returns with readout 39")]
#[then("the earlier arch and readout 39 return as the final retained state")]
fn earlier_arch_returns(world: &mut BddWorld) {
    trace::is_unchanged(world);
    slot_tool::needs(world, 39);
}

#[then("the changed state remains and Ready reports 40 dimensions needed")]
fn changed_state_remains_and_ready_reports_40(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    slot_tool::needs(world, 40);
}
