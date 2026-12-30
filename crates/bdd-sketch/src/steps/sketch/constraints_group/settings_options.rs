// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the constraint marks and the page General: `sketch/constraint-settings` 02 and 07
//! (#4430).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::{
    constraint_settings::{self as settings, GENERAL},
    dimensions_group::annotation,
    pick,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

const HORIZONTAL: &str = "Horizontal constraint";
const VERTICAL: &str = "Vertical constraint";
/// The text of the dimension of the horizontal line.
const SIZE: &str = "40";

#[given(
    "`fixtures/cad/planar-sketch-empty-xy.opd` is open with Sketch1 being edited and the Tools ribbon visible"
)]
fn open_fixture_with_tools(world: &mut BddWorld) {
    common::open_sketch_fixture(world, "fixtures/cad/planar-sketch-empty-xy.opd");
    common::click_ui(world, "Tools");
}

#[when("the user open Application Options to Sketch and Constraint Settings")]
fn open_options_to_sketch(world: &mut BddWorld) {
    common::open_ribbon_tool(world, "Tools", "Application Options");
    common::click_ui(world, "Sketch");
    common::click_ui(world, "Constraint Settings");
}

#[then("Edit dimension when created and Create dimensions from input values are checked")]
fn general_options_are_on(world: &mut BddWorld) {
    settings::open(world, GENERAL);
    let options = [
        "Edit Dimension When Created",
        "Create Dimensions From Typed Sizes",
    ];
    settings::are_checked(world, &options, true);
}

#[then("Warn of overconstrained condition is selected")]
fn warning_is_selected(world: &mut BddWorld) {
    expect::field_value(world, "Over-Constrained Dimension", "Warn");
}

#[when("the user click Cancel and close Application Options")]
fn cancel_and_close_options(world: &mut BddWorld) {
    settings::cancel(world);
    common::tap_key_step(world, "Escape");
    expect::panel_open(world, &["Application Options"], false);
}

#[then("the sketch returns to Ready")]
fn sketch_ready(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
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

fn both_marks_shown(world: &mut BddWorld) {
    for mark in [HORIZONTAL, VERTICAL] {
        expect::label_shown(world, mark);
    }
}

fn shape_is_kept(world: &mut BddWorld) {
    expect::sketch_has(world, "line", 2);
    annotation::shown(world, &[SIZE]);
}

#[given("the horizontal and vertical relation glyphs and 40 mm dimension annotation are visible")]
fn marks_and_size_shown(world: &mut BddWorld) {
    both_marks_shown(world);
    shape_is_kept(world);
}

fn choose_on_horizontal_mark(world: &mut BddWorld, row: &str) {
    pick::right_click_glyph(world, HORIZONTAL, None);
    annotation::choose_row(world, row);
}

#[when("the user right-click the horizontal relation glyph and choose Hide")]
fn hide_horizontal_mark(world: &mut BddWorld) {
    choose_on_horizontal_mark(world, "Hide");
}

#[then("its glyph disappears and the line remains visible")]
fn only_horizontal_mark_is_gone(world: &mut BddWorld) {
    expect::text_absent(world, &[HORIZONTAL]);
    expect::label_shown(world, VERTICAL);
    shape_is_kept(world);
}

#[when("the user press F8 for Show All Constraints")]
fn show_all_marks(world: &mut BddWorld) {
    common::tap_key_step(world, "F8");
}

#[then("the horizontal and vertical relation glyphs are displayed")]
fn both_marks_are_back(world: &mut BddWorld) {
    both_marks_shown(world);
}

#[when("the user right-click the horizontal relation glyph and choose Hide All Constraints")]
fn hide_all_marks(world: &mut BddWorld) {
    choose_on_horizontal_mark(world, "Hide All Constraints");
}

#[then("the displayed glyphs disappear across the sketch")]
fn no_mark_is_left(world: &mut BddWorld) {
    expect::text_absent(world, &[HORIZONTAL, VERTICAL]);
}

#[then("visible geometry and dimension annotations remain")]
fn geometry_and_size_remain(world: &mut BddWorld) {
    shape_is_kept(world);
}
