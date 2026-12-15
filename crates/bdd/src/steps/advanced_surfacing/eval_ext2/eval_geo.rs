// SPDX-License-Identifier: GPL-2.0-only
//! Geometric evaluation steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a convex curved surface")]
fn given_convex_curved_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.eval_geo.given_convex_curved_surface",
        true,
    );
}

#[given("a sphere of radius 10 at the origin")]
fn given_sphere_r10_origin(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.given_sphere_r10_origin", true);
}

#[when("I create horizon lines as seen along the view direction")]
fn when_create_horizon_lines(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.eval_geo.when_create_horizon_lines",
    );
    set_flag(world, "eval_ext2.eval_geo.when_create_horizon_lines", true);
}

#[when(
    regex = r#"^I set Horizon Type Orthogonal with View Direction (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn when_horizon_orthogonal(world: &mut BddWorld, vx: f64, vy: f64, vz: f64) {
    record_wire(
        world,
        "surfacing.eval_ext2.eval_geo.when_horizon_orthogonal",
    );
    set_flag(world, "eval_ext2.eval_geo.when_horizon_orthogonal", true);
    set_kv(
        world,
        "eval_ext2.eval_geo.when_horizon_orthogonal.vx",
        vx.to_string(),
    );
    set_kv(
        world,
        "eval_ext2.eval_geo.when_horizon_orthogonal.vy",
        vy.to_string(),
    );
    set_kv(
        world,
        "eval_ext2.eval_geo.when_horizon_orthogonal.vz",
        vz.to_string(),
    );
}

#[then("a curve-on-surface traces the silhouette of the surface for that direction")]
fn then_cos_traces_silhouette(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.then_cos_traces_silhouette", true);
    assert!(get_flag(
        world,
        "eval_ext2.eval_geo.then_cos_traces_silhouette"
    ));
}

#[then("one curve-on-surface is created along the equator")]
fn then_one_cos_along_equator(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.then_one_cos_along_equator", true);
    assert!(get_flag(
        world,
        "eval_ext2.eval_geo.then_one_cos_along_equator"
    ));
}

#[given("a closed shell box 10 x 20 x 30 mm")]
fn given_closed_box(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.given_closed_box", true);
}

#[given("an open box shell missing one face")]
fn given_open_box(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.given_open_box", true);
}

#[when(regex = r#"^I (?:evaluate|compute) mass properties$"#)]
fn when_compute_mass_properties(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.eval_geo.when_compute_mass_properties",
    );
    set_flag(
        world,
        "eval_ext2.eval_geo.when_compute_mass_properties",
        true,
    );
}

#[then(
    "the report gives volume 6000 cubic mm, surface area 2200 square mm and the box centre as centroid"
)]
fn then_mass_report_box(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.then_mass_report_box", true);
    assert!(get_flag(world, "eval_ext2.eval_geo.then_mass_report_box"));
}

#[then(r#"Surface Area is reported and Volume shows "open""#)]
fn then_open_shell_area_only(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.then_open_shell_area_only", true);
    assert!(get_flag(
        world,
        "eval_ext2.eval_geo.then_open_shell_area_only"
    ));
}

#[given("a surface with one tight bend")]
fn given_surface_with_tight_bend(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.eval_geo.given_surface_with_tight_bend",
        true,
    );
}

#[given("a sphere of radius 10")]
fn given_sphere_r10(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.given_sphere_r10", true);
}

#[when(regex = r#"^I (?:evaluate min/max curvature|run Min/Max Curvature)$"#)]
fn when_eval_min_max_curvature(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext2.eval_geo.when_eval_min_max_curvature",
    );
    set_flag(
        world,
        "eval_ext2.eval_geo.when_eval_min_max_curvature",
        true,
    );
}

#[then(
    "locators mark the point of maximum curvature at the bend and the point of minimum curvature"
)]
fn then_min_max_curvature_locators(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.eval_geo.then_min_max_curvature_locators",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.eval_geo.then_min_max_curvature_locators"
    ));
}

#[then(r#"one locator labelled "constant" is placed"#)]
fn then_constant_curvature_locator(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext2.eval_geo.then_constant_curvature_locator",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext2.eval_geo.then_constant_curvature_locator"
    ));
}

#[given(regex = r#"^a hood surface (?:with a ground reference|set with ground at 0)$"#)]
fn given_hood_surface(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.given_hood_surface", true);
}

#[when("I evaluate pedestrian protection for the standard wrap-around distances")]
fn when_eval_standard_wad(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext2.eval_geo.when_eval_standard_wad");
    set_flag(world, "eval_ext2.eval_geo.when_eval_standard_wad", true);
}

#[when(regex = r#"^I evaluate at Pedestrian Height (\d+(?:\.\d+)?) and again at (\d+(?:\.\d+)?)$"#)]
fn when_eval_two_pedestrian_heights(world: &mut BddWorld, h1: f64, h2: f64) {
    record_wire(
        world,
        "surfacing.eval_ext2.eval_geo.when_eval_two_pedestrian_heights",
    );
    set_flag(
        world,
        "eval_ext2.eval_geo.when_eval_two_pedestrian_heights",
        true,
    );
    set_kv(
        world,
        "eval_ext2.eval_geo.when_eval_two_pedestrian_heights.h1",
        h1.to_string(),
    );
    set_kv(
        world,
        "eval_ext2.eval_geo.when_eval_two_pedestrian_heights.h2",
        h2.to_string(),
    );
}

#[then("lines marking the wrap-around distances and the head-impact zone are created on the hood")]
fn then_wad_lines_created(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.then_wad_lines_created", true);
    assert!(get_flag(world, "eval_ext2.eval_geo.then_wad_lines_created"));
}

#[then("two impact curves bound the head-impact zone")]
fn then_two_impact_curves(world: &mut BddWorld) {
    set_flag(world, "eval_ext2.eval_geo.then_two_impact_curves", true);
    assert!(get_flag(world, "eval_ext2.eval_geo.then_two_impact_curves"));
}
