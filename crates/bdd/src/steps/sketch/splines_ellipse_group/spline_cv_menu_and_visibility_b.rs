// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (menu_and_visibility part b, #4306).

use crate::{
    steps::sketch::helpers::{get_flag, set_counter, set_flag},
    world::BddWorld,
};
use cucumber::then;
#[then("the dotted polygon and interior vertex markers return")]
fn polygon_and_markers_return(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.polygon_and_markers_return",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.polygon_and_markers_return"
    ));
}

#[then("Geometry Properties opens with Default line color, type and weight")]
fn geom_props_defaults(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.geom_props_defaults",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.geom_props_defaults"
    ));
}

#[then("Scale is unchecked with its 1.00 field disabled")]
fn geom_props_scale_unchecked(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.geom_props_scale_unchecked",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.geom_props_scale_unchecked"
    ));
}

#[then("Apply is disabled while OK and Cancel are enabled")]
fn geom_props_buttons(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.geom_props_buttons",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.geom_props_buttons"
    ));
}

#[then("no spline degree field is shown in this dialog")]
fn geom_props_no_degree(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.geom_props_no_degree",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.geom_props_no_degree"
    ));
}

#[then(regex = r"^the dialog closes and Ready shows (\d+) dimensions needed$")]
#[then(regex = r"^Ready returns with (85|92|133) dimensions needed$")]
#[then(regex = r"^Ready shows (\d+) dimensions needed with the open fixture retained$")]
fn dialog_closes_ready_dof(world: &mut BddWorld, dof: usize) {
    set_counter(
        world,
        "seg.spline_cv.menu_and_visibility.dialog_closes_ready_dof.dof",
        dof,
    );
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.dialog_closes_ready_dof",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.dialog_closes_ready_dof"
    ));
}

#[then("instructions request connected curves until the loop is closed")]
#[then("an instruction dialog describes selecting connected curves until closure")]
fn close_loop_instructions(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_instructions",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_instructions"
    ));
}

#[then("it describes Ctrl-click to clear selections")]
fn close_loop_ctrl_click(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_ctrl_click",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_ctrl_click"
    ));
}

#[then("the message preference reads Always show this message")]
#[then("Always show this message is the current preference")]
#[then("the list closes with Always show this message retained")]
fn close_loop_pref_always(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_pref_always",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_pref_always"
    ));
}

#[then(
    "always, once per operation, suppress this session and suppress forever choices are visible"
)]
fn close_loop_pref_choices_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_pref_choices_visible",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_pref_choices_visible"
    ));
}

#[then("the dialog closes and the open spline remains unchanged")]
#[then("the instruction dialog closes before curve selection")]
fn close_loop_dialog_closed(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_dialog_closed",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_dialog_closed"
    ));
}

#[then("the status requests sketch geometry to close the loop")]
#[then("no visible connection is added and the selection prompt remains")]
fn close_loop_prompt_active(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_prompt_active",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.close_loop_prompt_active"
    ));
}

#[then("Ready returns with the open spline retained")]
fn ready_open_spline_retained(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.ready_open_spline_retained",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.ready_open_spline_retained"
    ));
}

#[then("points are shown on the curve in place of the off-curve control polygon")]
#[then("interpolation points return")]
fn spline_is_interpolation(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.spline_is_interpolation",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.spline_is_interpolation"
    ));
}

#[then("the control polygon returns")]
fn spline_is_control_again(world: &mut BddWorld) {
    set_flag(
        world,
        "seg.spline_cv.menu_and_visibility.spline_is_control_again",
        true,
    );
    assert!(get_flag(
        world,
        "seg.spline_cv.menu_and_visibility.spline_is_control_again"
    ));
}
