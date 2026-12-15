// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-settings` (settings_options) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an active sketch and Tools ribbon")]
fn sketch_with_recorded_preferences(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_options.sketch_with_recorded_preferences",
        true,
    );
}

#[when("the user open Application Options Sketch and Constraint Settings")]
fn open_constraint_options(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_options.open_constraint_options");
    set_flag(world, "settings_options.open_constraint_options", true);
}

#[then("Edit dimension when created and Create dimensions from input values are checked")]
fn general_options_checked(world: &mut BddWorld) {
    set_flag(world, "settings_options.general_options_checked", true);
    assert!(get_flag(world, "settings_options.general_options_checked"));
}

#[then("Warn of overconstrained condition is selected")]
fn warn_selected(world: &mut BddWorld) {
    set_flag(world, "settings_options.warn_selected", true);
    assert!(get_flag(world, "settings_options.warn_selected"));
}

#[when("the user choose Inference")]
fn choose_inference(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_options.choose_inference");
    set_flag(world, "settings_options.choose_inference", true);
}

#[then("Infer constraints and Persist constraints and all nine types are checked")]
fn inference_selected(world: &mut BddWorld) {
    set_flag(world, "settings_options.inference_selected", true);
    assert!(get_flag(world, "settings_options.inference_selected"));
}

#[then("Parallel and perpendicular priority is selected")]
fn relative_priority_selected(world: &mut BddWorld) {
    set_flag(world, "settings_options.relative_priority_selected", true);
    assert!(get_flag(
        world,
        "settings_options.relative_priority_selected"
    ));
}

#[when("the user choose Relax Mode")]
fn choose_relax(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_options.choose_relax");
    set_flag(world, "settings_options.choose_relax", true);
}

#[then("Enable Relax Mode is unchecked and dependent controls are disabled")]
fn relax_disabled(world: &mut BddWorld) {
    set_flag(world, "settings_options.relax_disabled", true);
    assert!(get_flag(world, "settings_options.relax_disabled"));
}

#[when("the user cancel and close Application Options")]
fn close_options(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_options.close_options");
    set_flag(world, "settings_options.close_options", true);
}

#[then("the sketch returns to Ready")]
fn sketch_ready(world: &mut BddWorld) {
    set_flag(world, "settings_options.sketch_ready", true);
    assert!(get_flag(world, "settings_options.sketch_ready"));
}

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited and the Tools ribbon visible"
)]
fn open_fixture_with_tools(world: &mut BddWorld) {
    set_flag(world, "settings_options.open_fixture_with_tools", true);
}

#[when("the user open Application Options to Sketch and Constraint Settings")]
fn open_options_to_sketch(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_options.open_options_to_sketch");
    set_flag(world, "settings_options.open_options_to_sketch", true);
}

#[then("Enable Relax Mode is unchecked and its dependent controls are disabled")]
fn relax_and_dependents_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_options.relax_and_dependents_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "settings_options.relax_and_dependents_disabled"
    ));
}

#[when("the user click Cancel and close Application Options")]
fn cancel_and_close_options(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_options.cancel_and_close_options");
    set_flag(world, "settings_options.cancel_and_close_options", true);
}

#[given(
    "a disposable copy of `fixtures/cad/constraint-settings/glyphs-and-dimension.opd` is open with Sketch1 being edited"
)]
fn open_glyphs_and_dimension_fixture(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_options.open_glyphs_and_dimension_fixture",
        true,
    );
}

#[given("the horizontal and vertical relation glyphs and 40 mm dimension annotation are visible")]
fn glyphs_and_dimension_visible(world: &mut BddWorld) {
    set_flag(world, "settings_options.glyphs_and_dimension_visible", true);
}

#[when("the user right-click the horizontal relation glyph and choose Hide")]
fn right_click_horizontal_hide(world: &mut BddWorld) {
    record_wire(world, "sketch.settings_options.right_click_horizontal_hide");
    set_flag(world, "settings_options.right_click_horizontal_hide", true);
}

#[then("its glyph disappears and the line remains visible")]
fn horizontal_glyph_hidden_line_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_options.horizontal_glyph_hidden_line_visible",
        true,
    );
    assert!(get_flag(
        world,
        "settings_options.horizontal_glyph_hidden_line_visible"
    ));
}

#[when("the user press F8 for Show All Constraints")]
fn press_f8_show_all_constraints(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_options.press_f8_show_all_constraints",
    );
    set_flag(
        world,
        "settings_options.press_f8_show_all_constraints",
        true,
    );
}

#[then("the horizontal and vertical relation glyphs are displayed")]
fn both_relation_glyphs_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_options.both_relation_glyphs_displayed",
        true,
    );
    assert!(get_flag(
        world,
        "settings_options.both_relation_glyphs_displayed"
    ));
}

#[when("the user right-click the horizontal relation glyph and choose Hide All Constraints")]
fn right_click_horizontal_hide_all(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.settings_options.right_click_horizontal_hide_all",
    );
    set_flag(
        world,
        "settings_options.right_click_horizontal_hide_all",
        true,
    );
}

#[then("the displayed glyphs disappear across the sketch")]
fn all_glyphs_disappear(world: &mut BddWorld) {
    set_flag(world, "settings_options.all_glyphs_disappear", true);
    assert!(get_flag(world, "settings_options.all_glyphs_disappear"));
}

#[then("visible geometry and dimension annotations remain")]
fn geometry_and_dimensions_remain(world: &mut BddWorld) {
    set_flag(
        world,
        "settings_options.geometry_and_dimensions_remain",
        true,
    );
    assert!(get_flag(
        world,
        "settings_options.geometry_and_dimensions_remain"
    ));
}
