// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Control-vertex spline steps (menu_and_visibility part b, #4306).

use super::{
    super::{dimensions_group::annotation, primitives_group::rect_shape::CHANGE_TIME},
    cv_planar, spline_draw,
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use cucumber::then;

/// The first spline of the sketch has the kind `kind` of the contract.
fn has_spline_kind(world: &BddWorld, kind: &str) {
    let kind_now = || {
        spline_draw::splines(world)
            .first()
            .map(|row| row.kind.clone())
    };
    wait_for(CHANGE_TIME, || {
        (kind_now().as_deref() == Some(kind)).then_some(())
    });
    assert_eq!(
        kind_now().as_deref(),
        Some(kind),
        "kind of the first spline"
    );
}

#[then("the dotted polygon and interior vertex markers return")]
fn polygon_and_markers_return(world: &mut BddWorld) {
    cv_planar::polygon_is_shown(world, true);
}

#[then("Geometry Properties opens with Default line color, type and weight")]
fn geom_props_defaults(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    expect::text_shown(world, &["Default"]);
}

#[then("Scale is unchecked with its 1.00 field disabled")]
fn geom_props_scale_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Scale"], false);
    expect::field_value(world, "Scale value", "1.00");
    expect::field_enabled(world, "Scale value", false);
}

#[then("Apply is disabled while OK and Cancel are enabled")]
fn geom_props_buttons(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Apply"], false);
    expect::widget_enabled(world, &["OK", "Cancel"], true);
}

#[then("no spline degree field is shown in this dialog")]
fn geom_props_no_degree(world: &mut BddWorld) {
    expect::text_absent(world, &["Degree"]);
}

#[then(regex = r"^the dialog closes and Ready shows (\d+) dimensions needed$")]
#[then(regex = r"^Ready returns with (85|92|133) dimensions needed$")]
fn dialog_closes_ready_dof(world: &mut BddWorld, dof: i64) {
    expect::dialog_open(world, false);
    expect::status(world, &["Ready"]);
    expect::dimensions_needed(world, dof);
}

#[then("points are shown on the curve in place of the off-curve control polygon")]
#[then("interpolation points return")]
fn spline_is_interpolation(world: &mut BddWorld) {
    has_spline_kind(world, "spline");
}

#[then("the control polygon returns")]
fn spline_is_control_again(world: &mut BddWorld) {
    has_spline_kind(world, "controlPointSpline");
    annotation::shape_unmoved(world);
    cv_planar::polygon_is_shown(world, true);
}
