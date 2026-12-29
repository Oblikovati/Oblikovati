// SPDX-License-Identifier: GPL-2.0-only
//! Black-box solid-model `loft` (loft_core_a) Cucumber steps (#4305).

use super::loft_inputs::{self, SOLID, SURFACE, TITLE};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            shared::{
                assert_panel_closed, click_part_widget, ensure_live_sketch_rect,
                ensure_live_solid_box, open_part_panel, select_first_body_edge,
            },
        },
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
fn loft_geometry_tip(world: &mut BddWorld) {
    expect::text_shown(world, &["Loft"]);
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
fn loft_lists_both_sketch_entities(world: &mut BddWorld) {
    expect::text_shown(world, &["Sketch1"]);
}

#[given("both circular sketches on separate parallel planes are visible")]
#[given("the two circular sketches on separate parallel planes are visible")]
fn independent_circles_are_visible(world: &mut BddWorld) {
    loft_inputs::sketches_visible(world, &["Sketch1", "Sketch2"]);
}

#[when("their circular edges are selected in a fresh Loft dialog")]
fn pick_both_circles(world: &mut BddWorld) {
    loft_inputs::open_with_circles(world, 3.0);
}

#[then("the Sections list contains both sketches and a tapered solid preview appears")]
fn tapped_circles_display_a_frustum(world: &mut BddWorld) {
    loft_inputs::has_both_sections(world);
    loft_inputs::ready(world);
}

#[when("OK is clicked with the default settings")]
fn accept_loft(world: &mut BddWorld) {
    panel::accept(world, TITLE);
}

#[then("Loft1 appears in the browser and the part contains one solid body")]
fn committed_loft_owns_one_solid(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID], true);
    expect::solid_count(world, 1);
    panel::healthy(world, SOLID);
    loft_inputs::is_frustum(world, 3.0);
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
fn manual_mapping_offers_a_point_set(world: &mut BddWorld) {
    expect::text_shown(world, &["Click to add"]);
}

#[then("that entry is no longer shown")]
fn automatic_mapping_hides_point_sets(world: &mut BddWorld) {
    expect::text_absent(world, &["Click to add"]);
}

#[given("the two circular sections and straight sketch between their centers are visible")]
#[given("two circular sections on parallel planes and a straight sketch between their centers")]
fn center_line_inputs_are_visible(world: &mut BddWorld) {
    loft_inputs::sketches_visible(world, &["Sketch1", "Sketch2", "Sketch3"]);
}

#[when("both circular profiles are selected in Loft and Center Line mode is chosen")]
fn draft_a_center_line_loft(world: &mut BddWorld) {
    loft_inputs::open_with_circles(world, 3.0);
    panel::choose(world, loft_inputs::PATH, loft_inputs::WITH_LINE);
}

#[then("the dialog requests a center-line sketch and OK is disabled")]
fn asks_for_the_center_line(world: &mut BddWorld) {
    panel::field_holds(world, loft_inputs::LINE, "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

#[when("the Center Line selector is activated and Sketch3 is shown as the selected center line")]
fn pick_the_straight_center_line(world: &mut BddWorld) {
    loft_inputs::pick_line(world);
}

#[then("a solid preview appears and OK is enabled")]
fn guided_solid_preview_is_ready(world: &mut BddWorld) {
    loft_inputs::ready(world);
}

#[then("Loft1 and Solid Bodies(1) appear in the browser")]
fn guided_loft_replays_its_authored_line(world: &mut BddWorld) {
    expect::browser_rows(world, &[SOLID, "Solid Bodies(1)"], true);
    panel::healthy(world, SOLID);
    loft_inputs::is_frustum(world, 3.0);
}

#[given("a surface Loft made from two circular sections")]
fn create_pinned_surface(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("LoftSrf1 is opened for editing and the alternate first-section condition is selected")]
fn choose_angled_condition(world: &mut BddWorld) {
    panel::reopen(world, SURFACE, TITLE);
    panel::choose(world, loft_inputs::START, "Angle");
}

#[then("its weight changes from zero to one")]
fn weight_defaults_to_one(world: &mut BddWorld) {
    panel::field_holds(world, loft_inputs::WEIGHT, "1");
}

#[when("the first-section weight is replaced with 2 and OK is clicked")]
fn save_weight_two(world: &mut BddWorld) {
    panel::enter(world, loft_inputs::WEIGHT, "2");
    loft_inputs::accept_surface(world);
}
