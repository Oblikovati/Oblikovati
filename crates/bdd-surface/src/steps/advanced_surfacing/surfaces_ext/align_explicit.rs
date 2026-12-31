// SPDX-License-Identifier: GPL-2.0-only
//! Explicit Control of Align Surface: the user gives the degree and the spans (#4405).

use super::surface_edit::body_spline;
use crate::{
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            edit_panel::{self, set_open_choice},
            eval::align::{PICKS, open_align, pick_sides, show_two_patches},
            geometry_probe::feature_body,
            joints::assert_curvature_with_others,
            shared::click_ui_widget,
            tool_picks::{accept, made},
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const EXPLICIT: &str = "Explicit Control";
const STRUCTURE: [(&str, &str); 2] = [("Degree", "3"), ("Spans", "1")];

fn assert_structure(world: &mut BddWorld) {
    reveal(world, EXPLICIT);
    expect::widget_checked(world, &[EXPLICIT], true);
    for (field, value) in STRUCTURE {
        reveal(world, field);
        expect::field_value(world, field, value);
    }
}

#[given("a single-span degree-3 surface with Explicit Control on")]
fn given_explicit_surface(world: &mut BddWorld) {
    show_two_patches(world);
    open_align(world, "G0");
    reveal(world, EXPLICIT);
    click_ui_widget(world, EXPLICIT);
    assert_structure(world);
}

#[when("I align its edge to a second surface with Continuity G3")]
fn when_align_to_second(world: &mut BddWorld) {
    reveal(world, "Continuity");
    set_open_choice(world, "Continuity", "G3");
    reveal(world, PICKS);
    pick_sides(world);
    accept(world);
}

/// The surface keeps its four rows of four CVs: without Explicit Control the tool can add some.
#[then("the alignment definition shows the requested continuity G3")]
fn then_requested(world: &mut BddWorld) {
    let aligned = made(world);
    assert_feature_healthy(world, &aligned);
    let spline = body_spline(world, &feature_body(world, &aligned));
    let shape = [spline.degree_u, spline.degree_v];
    assert_eq!(shape, [3, 3], "{spline:?}");
    let poles = spline.poles.as_ref().map(Vec::len);
    assert_eq!(poles, Some(16), "{spline:?}");
    edit_panel::open(world, &aligned);
    reveal(world, "Continuity");
    expect::field_value(world, "Continuity", "G3");
    assert_structure(world);
}

/// The value in the panel must agree with the curvature of the two faces.
#[then("it shows the continuity that was reached as a separate value")]
fn then_reached(world: &mut BddWorld) {
    reveal(world, "Reached Continuity");
    expect::field_value(world, "Reached Continuity", "G3");
    edit_panel::close_with(world, "Cancel");
    let aligned = made(world);
    assert_curvature_with_others(world, &aligned, 1);
}
