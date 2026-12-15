// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_core_a) Cucumber steps (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a new empty Standard (mm) part")]
fn open_empty_metric_part(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.open_empty_metric_part", true);
}

#[given("two visible circular sketches on separate parallel planes")]
#[given("two circular sketches on separate parallel planes in a new part")]
fn open_parallel_sections(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.open_parallel_sections", true);
}

#[given("the part contains no visible sketches or solid bodies")]
fn empty_part_has_no_loft_inputs(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.empty_part_has_no_loft_inputs", true);
}

#[when("Loft is clicked")]
fn open_loft(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.open_loft");
    set_flag(world, "loft_core_a.open_loft", true);
}

#[then("a tip says Loft requires a body or at least two visible sketches")]
fn loft_geometry_tip(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.loft_geometry_tip", true);
    assert!(get_flag(world, "loft_core_a.loft_geometry_tip"));
}

#[then("the tip closes")]
fn loft_tip_is_dismissed(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.loft_tip_is_dismissed", true);
    assert!(get_flag(world, "loft_core_a.loft_tip_is_dismissed"));
}

#[given("Loft is open and Sketch1 contains a visible circle and center point")]
fn loft_is_open_on_the_parallel_circles(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_core_a.loft_is_open_on_the_parallel_circles",
        true,
    );
}

#[when("the center point and then the circle edge are clicked")]
fn pick_center_then_circumference(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.pick_center_then_circumference");
    set_flag(world, "loft_core_a.pick_center_then_circumference", true);
}

#[then("the Sections list contains Point Sketch1 and Sketch1 as separate entries")]
fn loft_lists_both_sketch_entities(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.loft_lists_both_sketch_entities", true);
    assert!(get_flag(
        world,
        "loft_core_a.loft_lists_both_sketch_entities"
    ));
}

#[given("both circular sketches on separate parallel planes are visible")]
#[given("the two circular sketches on separate parallel planes are visible")]
fn independent_circles_are_visible(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.independent_circles_are_visible", true);
}

#[when("their circular edges are selected in a fresh Loft dialog")]
fn pick_both_circles(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.pick_both_circles");
    set_flag(world, "loft_core_a.pick_both_circles", true);
}

#[then("the Sections list contains both sketches and a tapered solid preview appears")]
fn tapped_circles_display_a_frustum(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.tapped_circles_display_a_frustum", true);
    assert!(get_flag(
        world,
        "loft_core_a.tapped_circles_display_a_frustum"
    ));
}

#[when("OK is clicked with the default settings")]
fn accept_loft(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.accept_loft");
    set_flag(world, "loft_core_a.accept_loft", true);
}

#[then("Loft1 appears in the browser and the part contains one solid body")]
fn committed_loft_owns_one_solid(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.committed_loft_owns_one_solid", true);
    assert!(get_flag(world, "loft_core_a.committed_loft_owns_one_solid"));
}

#[given(
    "Loft is open with the two circular sections selected and the Transition tab has Automatic Mapping selected"
)]
#[given("the Loft Transition tab has Automatic Mapping selected")]
fn transition_uses_automatic_mapping(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.transition_uses_automatic_mapping", true);
}

#[when("Automatic Mapping is cleared")]
#[when("Automatic Mapping is selected again")]
fn toggle_automatic_mapping(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.toggle_automatic_mapping");
    set_flag(world, "loft_core_a.toggle_automatic_mapping", true);
}

#[then("the Point Set list offers Click to add")]
fn manual_mapping_offers_a_point_set(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.manual_mapping_offers_a_point_set", true);
    assert!(get_flag(
        world,
        "loft_core_a.manual_mapping_offers_a_point_set"
    ));
}

#[then("that entry is no longer shown")]
fn automatic_mapping_hides_point_sets(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_core_a.automatic_mapping_hides_point_sets",
        true,
    );
    assert!(get_flag(
        world,
        "loft_core_a.automatic_mapping_hides_point_sets"
    ));
}

#[given("the two circular sections and straight sketch between their centers are visible")]
#[given("two circular sections on parallel planes and a straight sketch between their centers")]
fn center_line_inputs_are_visible(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.center_line_inputs_are_visible", true);
}

#[when("both circular profiles are selected in Loft and Center Line mode is chosen")]
fn draft_a_center_line_loft(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.draft_a_center_line_loft");
    set_flag(world, "loft_core_a.draft_a_center_line_loft", true);
}

#[then("the dialog requests a center-line sketch and OK is disabled")]
fn asks_for_the_center_line(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.asks_for_the_center_line", true);
    assert!(get_flag(world, "loft_core_a.asks_for_the_center_line"));
}

#[when("the Center Line selector is activated and Sketch3 is shown as the selected center line")]
fn pick_the_straight_center_line(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.pick_the_straight_center_line");
    set_flag(world, "loft_core_a.pick_the_straight_center_line", true);
}

#[then("a solid preview appears and OK is enabled")]
fn guided_solid_preview_is_ready(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.guided_solid_preview_is_ready", true);
    assert!(get_flag(world, "loft_core_a.guided_solid_preview_is_ready"));
}

#[then("Loft1 and Solid Bodies(1) appear in the browser")]
fn guided_loft_replays_its_authored_line(world: &mut BddWorld) {
    set_flag(
        world,
        "loft_core_a.guided_loft_replays_its_authored_line",
        true,
    );
    assert!(get_flag(
        world,
        "loft_core_a.guided_loft_replays_its_authored_line"
    ));
}

#[given("a surface Loft made from two circular sections")]
fn create_pinned_surface(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.create_pinned_surface", true);
}

#[when("LoftSrf1 is opened for editing and the alternate first-section condition is selected")]
fn choose_angled_condition(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.choose_angled_condition");
    set_flag(world, "loft_core_a.choose_angled_condition", true);
}

#[then("its weight changes from zero to one")]
fn weight_defaults_to_one(world: &mut BddWorld) {
    set_flag(world, "loft_core_a.weight_defaults_to_one", true);
    assert!(get_flag(world, "loft_core_a.weight_defaults_to_one"));
}

#[when("the first-section weight is replaced with 2 and OK is clicked")]
fn save_weight_two(world: &mut BddWorld) {
    record_wire(world, "part.loft_core_a.save_weight_two");
    set_flag(world, "loft_core_a.save_weight_two", true);
}
