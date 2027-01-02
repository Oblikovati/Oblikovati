// SPDX-License-Identifier: GPL-2.0-only
//! Project Tangent through its panel, with a check of the end of the new curve (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{collections::add_centred_patch, reopened_surfaces::edit_last_feature},
            edit_panel::{set_open_choice, show_field},
            geometry_probe::{Point3, SAME_POINT_CM, distance, edge_poles},
            shared::{click_ui_widget, create_cv_curve},
            tool_picks::{accept, begin, made, pick_edge_near, pick_face_near},
            tool_windows::set_checked,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const PROJECT_TANGENT: &str = "Project Tangent";
const SURFACE: &str = "ProjTanSrf";
const CURVE: &str = "ProjTanCrv";
/// The surface is flat and its middle is the contact (cm).
const CONTACT: Point3 = [0.0; 3];
/// The start of the straight line (cm).
const LINE_START: Point3 = [3.0, 0.0, 3.0];

#[given("a free curve whose end touches a surface")]
fn given_curve_end_on_surface(world: &mut BddWorld) {
    add_curve_above_surface(world, 0.0);
}

#[given("a curve ending 1 mm away from a surface")]
fn given_curve_end_away_from_surface(world: &mut BddWorld) {
    add_curve_above_surface(world, 0.1);
}

/// Add a flat surface, and a curve that ends `height` cm above its middle.
fn add_curve_above_surface(world: &mut BddWorld, height: f64) {
    add_centred_patch(world, SURFACE);
    let cvs = [
        [4.0, 0.0, height + 3.0],
        [3.0, 0.0, height + 3.0],
        [1.0, 0.0, height + 1.0],
        [0.0, 0.0, height],
    ];
    create_cv_curve(world, CURVE, &cvs);
}

#[given("a straight line with two CVs whose end touches a surface")]
fn given_line_on_surface(world: &mut BddWorld) {
    add_centred_patch(world, SURFACE);
    let args = json!({ "points": [LINE_START, CONTACT], "degree": 1 });
    crate::steps::advanced_surfacing::shared::add_named_feature(world, "cvCurve", args, CURVE);
    assert_eq!(edge_poles(world, CURVE, 0).len(), 2);
}

/// Start the tool, and pick the curve and the surface.
fn pick_end(world: &mut BddWorld) {
    begin(world, PROJECT_TANGENT);
    pick_edge_near(world, "Curve", [2.0, 0.0, 2.0]);
    show_field(world, "Surface");
    pick_face_near(world, "Surface", CONTACT);
}

#[when("I project tangent at that end with curvature continuity")]
fn when_project_tangent_g2(world: &mut BddWorld) {
    pick_end(world);
    set_open_choice(world, "Transform Control", "Curvature");
    accept(world);
}

#[when("I project tangent at that end with Transform Control Tangent")]
fn when_project_tangent_g1(world: &mut BddWorld) {
    pick_end(world);
    show_field(world, "Transform Control");
    expect::field_value(world, "Transform Control", "Tangent");
    accept(world);
}

#[when("I pick its end")]
fn when_pick_curve_end(world: &mut BddWorld) {
    pick_end(world);
    click_ui_widget(world, "OK");
}

#[given("a curve end made tangent to a surface with keep tangent length on")]
fn given_projected_tangent(world: &mut BddWorld) {
    given_line_on_surface(world);
    pick_end(world);
    show_field(world, "Keep Tangent Length");
    set_checked(world, "Keep Tangent Length", true);
    accept(world);
    assert_contact(world, 2);
}

/// The last `flat` control points are in the surface, and the last one is the contact. Two of them
/// give the tangent, and three of them the curvature of a flat surface.
fn assert_contact(world: &BddWorld, flat: usize) {
    let poles = edge_poles(world, &made(world), 0);
    let end = poles[poles.len() - 1];
    assert!(distance(end, CONTACT) <= SAME_POINT_CM, "{end:?}");
    let tail = &poles[poles.len() - flat..];
    let is_flat = tail.iter().all(|pole| pole[2].abs() <= SAME_POINT_CM);
    assert!(is_flat, "expected {flat} points at Z = 0, got {poles:?}");
    let length = distance(poles[poles.len() - 2], end);
    assert!(length > SAME_POINT_CM, "an end without a direction");
}

#[then("the curve's end tangent lies in the surface's tangent plane and its curvature matches")]
fn then_tangent_and_curvature(world: &mut BddWorld) {
    assert_contact(world, 3);
}

#[then("the curve has four CVs")]
fn then_curve_has_four_cvs(world: &mut BddWorld) {
    let poles = edge_poles(world, &made(world), 0);
    assert_eq!(poles.len(), 4, "{poles:?}");
}

#[then("its end lies on the surface and its end tangent lies in the surface's tangent plane")]
fn then_end_is_tangent(world: &mut BddWorld) {
    assert_contact(world, 2);
}

#[then(
    "Edit Feature shows position and tangent matching on, curvature matching off and keep tangent length on"
)]
fn then_panel_shows_matching(world: &mut BddWorld) {
    edit_last_feature(world);
    for field in ["Match Position", "Match Tangent", "Keep Tangent Length"] {
        show_field(world, field);
        expect::widget_checked(world, &[field], true);
    }
    show_field(world, "Transform Control");
    expect::field_value(world, "Transform Control", "Tangent");
}

#[then("the feature still refers to the same surface and the same contact point on it")]
fn then_same_surface_and_contact(world: &mut BddWorld) {
    reveal(world, "Picks of Surface");
    expect::field_value(world, "Picks of Surface", SURFACE);
    assert_contact(world, 2);
}
