// SPDX-License-Identifier: GPL-2.0-only
//! A draft flange on a curve inside a surface, which has no edge there (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::add_flat_patch,
            drawn_marks::{assert_marks_here, remember_marks_here},
            geometry_probe::{Point3, body_edges, feature_body},
            shared::click_ui_widget,
            tool_picks::{accept, begin, made, pick_at},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{Point, Vector},
    wire::SetCameraArgs,
};

const PATCH: &str = "DraftPatch";
const DRAFT_FLANGE: &str = "Surface.RuledSurface";
/// The place of the click. It is nearer to the curve at x = 4 cm than to a curve along X.
const INSIDE: Point3 = [4.1, 5.4, 0.0];
/// The constant coordinate in cm of the selected curve.
const CURVE_X: f64 = 4.0;
/// Length of the flange in cm.
const LENGTH: f64 = 6.0;

#[given("a disposable surface patch is open")]
fn given_surface_patch(world: &mut BddWorld) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
}

#[given("Multi-Surface Draft is active")]
fn given_multi_surface_draft(world: &mut BddWorld) {
    begin(world, DRAFT_FLANGE);
    fill_field(world, "Distance", "60 mm");
}

#[when("I select an isoparametric curve in the interior of the patch")]
fn when_select_isoparametric_curve(world: &mut BddWorld) {
    pick_at(world, "Edges or Profile", INSIDE);
    expect::text_shown(world, &[&format!("{PATCH}: Isoparametric")]);
}

/// Look along the X axis at the places above and below the curve, where only the flange can be. The
/// open panel covers the left part of the view, thus the camera looks at a place to the left.
fn look_along_x(world: &BddWorld) {
    let target = Point {
        x: CURVE_X,
        y: -2.0,
        z: 0.0,
    };
    let camera = SetCameraArgs {
        eye: Point { x: 40.0, ..target },
        target,
        up: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    client.view().set_camera(&camera).expect("view.setCamera");
}

/// The preview goes to the other side of the patch with Flip, thus the picture changes on the two
/// sides of the curve. The accepted flange has one edge on the curve, along all of the patch.
#[then("a flange is previewed along that isoparametric curve")]
fn then_flange_previewed_on_curve(world: &mut BddWorld) {
    look_along_x(world);
    let sides = [1.0, -1.0].map(|side| [CURVE_X, 5.0, side * LENGTH / 2.0]);
    remember_marks_here(world, PATCH, &sides);
    click_ui_widget(world, "Flip");
    assert_marks_here(world, PATCH, &sides, true);
    accept(world);
    let flange = made(world);
    let body = feature_body(world, &flange);
    let edges = body_edges(world, body, 9);
    let is_on_curve = |at: &Point3| (at[0] - CURVE_X).abs() < 1e-6 && at[2].abs() < 1e-6;
    let base = edges.iter().find(|edge| edge.iter().all(is_on_curve));
    let base = base.unwrap_or_else(|| panic!("no edge on x = {CURVE_X} cm: {edges:?}"));
    let length = (base[8][1] - base[0][1]).abs();
    assert!((length - 10.0).abs() < 1e-6, "{length} cm along the patch");
}
