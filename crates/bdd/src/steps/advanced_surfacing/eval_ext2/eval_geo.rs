// SPDX-License-Identifier: GPL-2.0-only
//! Geometric evaluation steps (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_cv_curve, ensure_part_doc, ensure_surface_patch, type_ui_text,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a convex curved surface")]
fn given_convex_curved_surface(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a sphere of radius 10 at the origin")]
fn given_sphere_r10_origin(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I create horizon lines as seen along the view direction")]
fn when_create_horizon_lines(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(
    regex = r#"^I set Horizon Type Orthogonal with View Direction (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_horizon_orthogonal(world: &mut BddWorld, vx: f64, vy: f64, vz: f64) {
    type_ui_text(world, "Surfacing");
    assert!(vx.is_finite(), "expected finite numeric parameter");
    assert!(vy.is_finite(), "expected finite numeric parameter");
    assert!(vz.is_finite(), "expected finite numeric parameter");
}

#[then("a curve-on-surface traces the silhouette of the surface for that direction")]
fn then_cos_traces_silhouette(_world: &mut BddWorld) {
    expect::not_implemented(
        "a curve-on-surface traces the silhouette of the surface for that direction",
    );
}

#[then("one curve-on-surface is created along the equator")]
fn then_one_cos_along_equator(_world: &mut BddWorld) {
    expect::not_implemented("one curve-on-surface is created along the equator");
}

#[given("a closed shell box 10 x 20 x 30 mm")]
fn given_closed_box(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("an open box shell missing one face")]
fn given_open_box(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when(regex = r#"^I (?:evaluate|compute) mass properties$"#)]
fn when_compute_mass_properties(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(
    "the report gives volume 6000 cubic mm, surface area 2200 square mm and the box centre as centroid"
)]
fn then_mass_report_box(_world: &mut BddWorld) {
    expect::not_implemented(
        "the report gives volume 6000 cubic mm, surface area 2200 square mm and the box centre as centroid",
    );
}

#[then(r#"Surface Area is reported and Volume shows "open""#)]
fn then_open_shell_area_only(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("a surface with one tight bend")]
fn given_surface_with_tight_bend(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[given("a sphere of radius 10")]
fn given_sphere_r10(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I (?:evaluate min/max curvature|run Min/Max Curvature)$"#)]
fn when_eval_min_max_curvature(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(
    "locators mark the point of maximum curvature at the bend and the point of minimum curvature"
)]
fn then_min_max_curvature_locators(_world: &mut BddWorld) {
    expect::not_implemented(
        "locators mark the point of maximum curvature at the bend and the point of minimum curvature",
    );
}

#[then(r#"one locator labelled "constant" is placed"#)]
fn then_constant_curvature_locator(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given(regex = r#"^a hood surface (?:with a ground reference|set with ground at 0)$"#)]
fn given_hood_surface(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I evaluate pedestrian protection for the standard wrap-around distances")]
fn when_eval_standard_wad(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when(regex = r#"^I evaluate at Pedestrian Height (\d+(?:\.\d+)?) and again at (\d+(?:\.\d+)?)$"#)]
fn when_eval_two_pedestrian_heights(world: &mut BddWorld, h1: f64, h2: f64) {
    click_ui(world, "OK");
    assert!(h1.is_finite(), "expected finite numeric parameter");
    assert!(h2.is_finite(), "expected finite numeric parameter");
}

#[then("lines marking the wrap-around distances and the head-impact zone are created on the hood")]
fn then_wad_lines_created(_world: &mut BddWorld) {
    expect::not_implemented(
        "lines marking the wrap-around distances and the head-impact zone are created on the hood",
    );
}

#[then("two impact curves bound the head-impact zone")]
fn then_two_impact_curves(_world: &mut BddWorld) {
    expect::not_implemented("two impact curves bound the head-impact zone");
}
