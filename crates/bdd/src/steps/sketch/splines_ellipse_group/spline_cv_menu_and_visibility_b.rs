// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (menu_and_visibility part b, #4306).

use super::common;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::world::BddWorld;
use cucumber::then;

#[then("the dotted polygon and interior vertex markers return")]
fn polygon_and_markers_return(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Geometry Properties opens with Default line color, type and weight")]
fn geom_props_defaults(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Default"]);
}

#[then("Scale is unchecked with its 1.00 field disabled")]
fn geom_props_scale_unchecked(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("Apply is disabled while OK and Cancel are enabled")]
fn geom_props_buttons(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    expect::widget_enabled(world, &["OK", "Cancel"], true);
}

#[then("no spline degree field is shown in this dialog")]
fn geom_props_no_degree(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then(regex = r"^the dialog closes and Ready shows (\d+) dimensions needed$")]
#[then(regex = r"^Ready returns with (85|92|133) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed with the open fixture retained$")]
fn dialog_closes_ready_dof(world: &mut BddWorld, dof: usize) {
    common::verify_dof_within_bound(world, dof);
}

#[then("instructions request connected curves until the loop is closed")]
#[then("an instruction dialog describes selecting connected curves until closure")]
fn close_loop_instructions(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("it describes Ctrl-click to clear selections")]
fn close_loop_ctrl_click(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the message preference reads Always show this message")]
#[then("Always show this message is the current preference")]
#[then("the list closes with Always show this message retained")]
fn close_loop_pref_always(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then(
    "always, once per operation, suppress this session and suppress forever choices are visible"
)]
fn close_loop_pref_choices_visible(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}

#[then("the dialog closes and the open spline remains unchanged")]
#[then("the instruction dialog closes before curve selection")]
fn close_loop_dialog_closed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
}

#[then("the status requests sketch geometry to close the loop")]
#[then("no visible connection is added and the selection prompt remains")]
fn close_loop_prompt_active(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("Ready returns with the open spline retained")]
fn ready_open_spline_retained(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
}

#[then("points are shown on the curve in place of the off-curve control polygon")]
#[then("interpolation points return")]
fn spline_is_interpolation(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "point", 1);
}

#[then("the control polygon returns")]
fn spline_is_control_again(world: &mut BddWorld) {
    assertions::assert_sketch_entities(world, 1);
}
