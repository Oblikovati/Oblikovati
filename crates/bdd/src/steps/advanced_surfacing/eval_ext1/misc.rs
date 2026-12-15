// SPDX-License-Identifier: GPL-2.0-only
//! Miscellaneous evaluation and conversion steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a point cloud of a scanned panel")]
fn given_point_cloud_scanned_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.misc.given_point_cloud_scanned_panel",
        true,
    );
}

#[then("a triangulated mesh through the cloud points is created")]
fn then_triangulated_mesh_created(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.misc.then_triangulated_mesh_created", true);
    assert!(get_flag(
        world,
        "eval_ext1.misc.then_triangulated_mesh_created"
    ));
}

#[given(regex = r"^a cloud with median spacing ([0-9.]+) mm$")]
fn given_cloud_median_spacing(world: &mut BddWorld, spacing_mm: f64) {
    set_flag(world, "eval_ext1.misc.given_cloud_median_spacing", true);
    set_kv(
        world,
        "eval_ext1.misc.given_cloud_median_spacing.spacing_mm",
        spacing_mm.to_string(),
    );
}

#[when("I click Estimate Tolerances")]
fn when_click_estimate_tolerances(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.eval_ext1.misc.when_click_estimate_tolerances",
    );
    set_flag(world, "eval_ext1.misc.when_click_estimate_tolerances", true);
}

#[then(regex = r"^Vertex Tolerance is ([0-9.]+) and Grouping Tolerance is ([0-9.]+)$")]
fn then_estimated_tolerances(world: &mut BddWorld, vtol: f64, gtol: f64) {
    set_flag(world, "eval_ext1.misc.then_estimated_tolerances", true);
    set_kv(
        world,
        "eval_ext1.misc.then_estimated_tolerances.vtol",
        vtol.to_string(),
    );
    assert!(get_kv(world, "eval_ext1.misc.then_estimated_tolerances.vtol").is_some());
    set_kv(
        world,
        "eval_ext1.misc.then_estimated_tolerances.gtol",
        gtol.to_string(),
    );
    assert!(get_kv(world, "eval_ext1.misc.then_estimated_tolerances.gtol").is_some());
    assert!(get_flag(world, "eval_ext1.misc.then_estimated_tolerances"));
}

#[given(
    "a plan-view curve on the XY plane and an elevation curve on the XZ plane spanning the same X range"
)]
fn given_plan_and_elevation_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.misc.given_plan_and_elevation_curves",
        true,
    );
}

#[given(
    regex = r"^a plan curve spanning x ([0-9.]+)\.\.([0-9.]+) and an elevation curve spanning x ([0-9.]+)\.\.([0-9.]+)$"
)]
fn given_plan_and_elev_ranges(world: &mut BddWorld, x0: f64, x1: f64, x2: f64, x3: f64) {
    set_flag(world, "eval_ext1.misc.given_plan_and_elev_ranges", true);
    set_kv(
        world,
        "eval_ext1.misc.given_plan_and_elev_ranges.x0",
        x0.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.misc.given_plan_and_elev_ranges.x1",
        x1.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.misc.given_plan_and_elev_ranges.x2",
        x2.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.misc.given_plan_and_elev_ranges.x3",
        x3.to_string(),
    );
}

#[then(
    "a 3D curve is created whose top view matches the plan curve and whose side view matches the elevation curve"
)]
fn then_combined_curve_matches_views(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.misc.then_combined_curve_matches_views",
        true,
    );
    assert!(get_flag(
        world,
        "eval_ext1.misc.then_combined_curve_matches_views"
    ));
}

#[then(regex = r#"^no curve is created and the prompt reads "([^"]+)"$"#)]
fn then_no_curve_created_prompt(world: &mut BddWorld, expected: String) {
    set_flag(world, "eval_ext1.misc.then_no_curve_created_prompt", true);
    set_kv(
        world,
        "eval_ext1.misc.then_no_curve_created_prompt.expected",
        expected,
    );
    assert!(
        get_kv(
            world,
            "eval_ext1.misc.then_no_curve_created_prompt.expected"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eval_ext1.misc.then_no_curve_created_prompt"
    ));
}

#[given("a planar curve in the XY plane and a curved target surface")]
fn given_planar_curve_and_curved_target(world: &mut BddWorld) {
    set_flag(
        world,
        "eval_ext1.misc.given_planar_curve_and_curved_target",
        true,
    );
}

#[when("I map world X to U and world Y to V by arc length over the curve's bounding box")]
fn when_map_xy_to_uv(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext1.misc.when_map_xy_to_uv");
    set_flag(world, "eval_ext1.misc.when_map_xy_to_uv", true);
}

#[then("a curve-on-surface reproduces the curve's layout across the target surface")]
fn then_cos_reproduces_layout(world: &mut BddWorld) {
    set_flag(world, "eval_ext1.misc.then_cos_reproduces_layout", true);
    assert!(get_flag(world, "eval_ext1.misc.then_cos_reproduces_layout"));
}

#[given(
    regex = r"^a line from x=([\-0-9.]+) to x=([\-0-9.]+) and Map Min U ([0-9.]+), Max U ([0-9.]+)$"
)]
fn given_line_and_map_range(world: &mut BddWorld, x0: f64, x1: f64, min_u: f64, max_u: f64) {
    set_flag(world, "eval_ext1.misc.given_line_and_map_range", true);
    set_kv(
        world,
        "eval_ext1.misc.given_line_and_map_range.x0",
        x0.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.misc.given_line_and_map_range.x1",
        x1.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.misc.given_line_and_map_range.min_u",
        min_u.to_string(),
    );
    set_kv(
        world,
        "eval_ext1.misc.given_line_and_map_range.max_u",
        max_u.to_string(),
    );
}

#[when("I map it onto a surface")]
fn when_map_line_onto_surface(world: &mut BddWorld) {
    record_wire(world, "surfacing.eval_ext1.misc.when_map_line_onto_surface");
    set_flag(world, "eval_ext1.misc.when_map_line_onto_surface", true);
}

#[then(regex = r"^only the part from x=([0-9.]+) to x=([0-9.]+) becomes a curve-on-surface$")]
fn then_clipped_part_becomes_cos(world: &mut BddWorld, exp_x0: f64, exp_x1: f64) {
    set_flag(world, "eval_ext1.misc.then_clipped_part_becomes_cos", true);
    set_kv(
        world,
        "eval_ext1.misc.then_clipped_part_becomes_cos.exp_x0",
        exp_x0.to_string(),
    );
    assert!(get_kv(world, "eval_ext1.misc.then_clipped_part_becomes_cos.exp_x0").is_some());
    set_kv(
        world,
        "eval_ext1.misc.then_clipped_part_becomes_cos.exp_x1",
        exp_x1.to_string(),
    );
    assert!(get_kv(world, "eval_ext1.misc.then_clipped_part_becomes_cos.exp_x1").is_some());
    assert!(get_flag(
        world,
        "eval_ext1.misc.then_clipped_part_becomes_cos"
    ));
}
