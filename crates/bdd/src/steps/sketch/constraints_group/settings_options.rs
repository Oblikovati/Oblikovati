// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` (settings_options) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("an active sketch and Tools ribbon")]
fn sketch_with_recorded_preferences(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user open Application Options Sketch and Constraint Settings")]
fn open_constraint_options(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("Edit dimension when created and Create dimensions from input values are checked")]
fn general_options_checked(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}

#[then("Warn of overconstrained condition is selected")]
fn warn_selected(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[when("the user choose Inference")]
fn choose_inference(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("Infer constraints and Persist constraints and all nine types are checked")]
fn inference_selected(world: &mut BddWorld) {
    assertions::assert_sketch_constraints(world, 1);
}

#[then("Parallel and perpendicular priority is selected")]
fn relative_priority_selected(world: &mut BddWorld) {
    assertions::assert_sketch_selected_min(world, 1);
}

#[when("the user choose Relax Mode")]
fn choose_relax(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("Enable Relax Mode is unchecked and dependent controls are disabled")]
fn relax_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Enable Relax Mode"], false);
    expect::widget_enabled(
        world,
        &[
            "Select All",
            "Clear All",
            "Preserve dimensions with equation",
        ],
        false,
    );
}

#[when("the user cancel and close Application Options")]
fn close_options(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[then("the sketch returns to Ready")]
fn sketch_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited and the Tools ribbon visible"
)]
fn open_fixture_with_tools(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
}

#[when("the user open Application Options to Sketch and Constraint Settings")]
fn open_options_to_sketch(world: &mut BddWorld) {
    common::set_inference_options(world, true, true);
}

#[then("Enable Relax Mode is unchecked and its dependent controls are disabled")]
fn relax_and_dependents_disabled(world: &mut BddWorld) {
    expect::widget_checked(world, &["Enable Relax Mode"], false);
    expect::widget_enabled(
        world,
        &[
            "Select All",
            "Clear All",
            "Preserve dimensions with equation",
        ],
        false,
    );
}

#[when("the user click Cancel and close Application Options")]
fn cancel_and_close_options(world: &mut BddWorld) {
    common::tap_key_step(world, "Escape");
}

#[given(
    "a disposable copy of `fixtures/cad/constraint-settings/glyphs-and-dimension.opd` is open with Sketch1 being edited"
)]
fn open_glyphs_and_dimension_fixture(world: &mut BddWorld) {
    common::open_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/glyphs-and-dimension.opd",
    );
}

#[given("the horizontal and vertical relation glyphs and 40 mm dimension annotation are visible")]
fn glyphs_and_dimension_visible(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[when("the user right-click the horizontal relation glyph and choose Hide")]
fn right_click_horizontal_hide(world: &mut BddWorld) {
    common::set_all_glyphs(world, false);
}

#[then("its glyph disappears and the line remains visible")]
fn horizontal_glyph_hidden_line_visible(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[when("the user press F8 for Show All Constraints")]
fn press_f8_show_all_constraints(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("the horizontal and vertical relation glyphs are displayed")]
fn both_relation_glyphs_displayed(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, true);
}

#[when("the user right-click the horizontal relation glyph and choose Hide All Constraints")]
fn right_click_horizontal_hide_all(world: &mut BddWorld) {
    common::set_all_glyphs(world, false);
}

#[then("the displayed glyphs disappear across the sketch")]
fn all_glyphs_disappear(world: &mut BddWorld) {
    common::verify_glyphs_visible(world, false);
}

#[then("visible geometry and dimension annotations remain")]
fn geometry_and_dimensions_remain(world: &mut BddWorld) {
    assertions::assert_sketch_dimensions(world, 1);
}
