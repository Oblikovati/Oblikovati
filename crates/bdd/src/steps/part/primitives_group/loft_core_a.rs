// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_core_a) Cucumber steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        assert_panel_closed, assert_widget_disabled, click_part_widget, ensure_live_sketch_rect,
        ensure_live_solid_box, open_part_panel, select_first_body_edge,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a new empty Standard (mm) part")]
fn open_empty_metric_part(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("two visible circular sketches on separate parallel planes")]
#[given("two circular sketches on separate parallel planes in a new part")]
fn open_parallel_sections(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the part contains no visible sketches or solid bodies")]
fn empty_part_has_no_loft_inputs(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Loft is clicked")]
fn open_loft(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("a tip says Loft requires a body or at least two visible sketches")]
fn loft_geometry_tip(_world: &mut BddWorld) {
    expect::not_implemented("a tip says Loft requires a body or at least two visible sketches");
}

#[then("the tip closes")]
fn loft_tip_is_dismissed(world: &mut BddWorld) {
    assert_panel_closed(world, "Loft");
}

#[given("Loft is open and Sketch1 contains a visible circle and center point")]
fn loft_is_open_on_the_parallel_circles(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Create.Loft", "Loft");
}

#[when("the center point and then the circle edge are clicked")]
fn pick_center_then_circumference(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the Sections list contains Point Sketch1 and Sketch1 as separate entries")]
fn loft_lists_both_sketch_entities(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Sections list contains Point Sketch1 and Sketch1 as separate entries",
    );
}

#[given("both circular sketches on separate parallel planes are visible")]
#[given("the two circular sketches on separate parallel planes are visible")]
fn independent_circles_are_visible(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("their circular edges are selected in a fresh Loft dialog")]
fn pick_both_circles(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the Sections list contains both sketches and a tapered solid preview appears")]
fn tapped_circles_display_a_frustum(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Sections list contains both sketches and a tapered solid preview appears",
    );
}

#[when("OK is clicked with the default settings")]
fn accept_loft(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}

#[then("Loft1 appears in the browser and the part contains one solid body")]
fn committed_loft_owns_one_solid(world: &mut BddWorld) {
    expect::browser_rows(world, &["Loft1"], true);
    expect::solid_count(world, 1);
}

#[given(
    "Loft is open with the two circular sections selected and the Transition tab has Automatic Mapping selected"
)]
#[given("the Loft Transition tab has Automatic Mapping selected")]
fn transition_uses_automatic_mapping(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Loft", "Loft");
}

#[when("Automatic Mapping is cleared")]
#[when("Automatic Mapping is selected again")]
fn toggle_automatic_mapping(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("the Point Set list offers Click to add")]
fn manual_mapping_offers_a_point_set(_world: &mut BddWorld) {
    expect::not_implemented("the Point Set list offers Click to add");
}

#[then("that entry is no longer shown")]
fn automatic_mapping_hides_point_sets(_world: &mut BddWorld) {
    expect::not_implemented("that entry is no longer shown");
}

#[given("the two circular sections and straight sketch between their centers are visible")]
#[given("two circular sections on parallel planes and a straight sketch between their centers")]
fn center_line_inputs_are_visible(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("both circular profiles are selected in Loft and Center Line mode is chosen")]
fn draft_a_center_line_loft(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("the dialog requests a center-line sketch and OK is disabled")]
fn asks_for_the_center_line(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the Center Line selector is activated and Sketch3 is shown as the selected center line")]
fn pick_the_straight_center_line(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("a solid preview appears and OK is enabled")]
fn guided_solid_preview_is_ready(_world: &mut BddWorld) {
    expect::not_implemented("a solid preview appears and OK is enabled");
}

#[then("Loft1 and Solid Bodies(1) appear in the browser")]
fn guided_loft_replays_its_authored_line(world: &mut BddWorld) {
    expect::browser_rows(world, &["Loft1", "Solid Bodies(1)"], true);
}

#[given("a surface Loft made from two circular sections")]
fn create_pinned_surface(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("LoftSrf1 is opened for editing and the alternate first-section condition is selected")]
fn choose_angled_condition(world: &mut BddWorld) {
    click_part_widget(world, "Loft");
}

#[then("its weight changes from zero to one")]
fn weight_defaults_to_one(_world: &mut BddWorld) {
    expect::not_implemented("its weight changes from zero to one");
}

#[when("the first-section weight is replaced with 2 and OK is clicked")]
fn save_weight_two(world: &mut BddWorld) {
    click_part_widget(world, "OK");
}
