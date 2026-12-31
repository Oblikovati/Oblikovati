// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the deviation of a mesh from a surface (#4405).

use super::{
    collections::{add_flat_patch, add_level_patch},
    deviation_places::{
        assert_comb, assert_limits, assert_same_limits, assert_same_places, keep_limits,
        look_from_front,
    },
    drawn_panels::{click_place, look_down_at},
};
use crate::{
    steps::advanced_surfacing::{
        domain_checks::save_close_and_reopen_active_part,
        geometry_probe::Point3,
        locator_text::{assert_label_at, assert_label_count, row_count_of},
        shared::{click_ui_widget, start_named_tool},
        subd_mesh_ext::meshes::{add_mesh, grid},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const MESH: &str = "WorkMesh";
/// A place on the surface beside the mesh. The open panel covers the other side of the view.
const ON_SURFACE: Point3 = [10.5, 5.0, 0.0];
const ON_SLOPE: Point3 = [6.4, 2.6, 0.228];
/// Some needles in front of the other ones, at one half of their height.
const COMB: ([Point3; 2], i16) = ([[4.2, 0.0, 0.09], [5.8, 0.0, 0.106]], 3);
const MOST_NEEDLES: usize = 2000;

/// The mesh rises from 1 mm to 3 mm over the flat surface.
#[given("a scan mesh and a fitted surface")]
fn given_scan_mesh_and_fitted_surface(world: &mut BddWorld) {
    let slope = |x: f64, _: f64| 0.1 + 0.02 * x;
    let mesh = grid([0.0; 2], [10.0; 2], 10, slope, |_, _| true);
    add_mesh(world, MESH, &mesh);
    add_flat_patch(world, "Fitted", [-1.0, 11.0], [-1.0, 11.0]);
}

/// The open panel shows the locator, and the browser has it after OK.
fn measure_mesh(world: &mut BddWorld, on_mesh: Point3) {
    start_named_tool(world, "Mesh to Surface");
    look_down_at(world, [5.0, 5.0, 0.0]);
    for place in [on_mesh, ON_SURFACE] {
        click_place(world, place);
    }
}

#[when("I add a mesh-to-surface locator")]
fn when_add_mesh_to_surface_locator(world: &mut BddWorld) {
    measure_mesh(world, ON_SLOPE);
    click_ui_widget(world, "OK");
}

#[then("the locator reports the minimum and maximum deviations")]
fn then_locator_reports_min_max(world: &mut BddWorld) {
    assert_limits(world, [1.0, 3.0]);
    keep_limits(world);
    look_down_at(world, [5.0, 5.0, 0.0]);
    assert_same_places(world);
}

/// A grid of 316 x 316 cells has 317 x 317 corners.
#[given("a mesh with 100000 vertices")]
fn given_mesh_100000_verts(world: &mut BddWorld) {
    let mesh = grid([0.0; 2], [10.0; 2], 316, |_, _| 0.1, |_, _| true);
    add_mesh(world, MESH, &mesh);
    add_level_patch(world, "Fitted", [[-1.0, 11.0], [-1.0, 11.0]], 0.0);
}

/// The scenario has no step that measures, thus this step does it.
#[then("at most 2000 comb needles are drawn")]
fn then_at_most_2000_comb_needles(world: &mut BddWorld) {
    measure_mesh(world, [6.4, 2.6, 0.1]);
    click_ui_widget(world, "OK");
    let needles = row_count_of(world, "Needles: ");
    assert!(
        (MOST_NEEDLES / 2..=MOST_NEEDLES).contains(&needles),
        "expected at most {MOST_NEEDLES} needles over the full mesh, got {needles}"
    );
    look_from_front(world, [5.0, 0.0, 0.05]);
    assert_comb(world, ([[4.2, 0.0, 0.05], [5.8, 0.0, 0.05]], 3), true);
}

fn look_at_comb(world: &BddWorld) {
    look_from_front(world, [5.0, 0.0, 0.1]);
}

#[given("a mesh-to-surface locator made with Show Min on, Show Max on and Show Comb off")]
fn given_mesh_locator_without_comb(world: &mut BddWorld) {
    given_scan_mesh_and_fitted_surface(world);
    measure_mesh(world, ON_SLOPE);
    look_at_comb(world);
    assert_comb(world, COMB, true);
    click_ui_widget(world, "Show Comb");
    assert_comb(world, COMB, false);
    click_ui_widget(world, "OK");
}

#[then("the locator shows the minimum and the maximum label and no comb")]
fn then_limits_and_no_comb(world: &mut BddWorld) {
    look_at_comb(world);
    assert_comb(world, COMB, false);
    look_down_at(world, [5.0, 5.0, 0.0]);
    for label in ["Min: 1 mm", "Max: 3 mm"] {
        assert_label_count(world, label, 1);
    }
}

#[given("a saved document with a mesh-to-surface locator")]
fn given_saved_mesh_locator(world: &mut BddWorld) {
    given_scan_mesh_and_fitted_surface(world);
    when_add_mesh_to_surface_locator(world);
    assert_limits(world, [1.0, 3.0]);
    keep_limits(world);
    save_close_and_reopen_active_part(world);
}

#[then("the locator reports the same minimum and maximum deviations as before the save")]
fn then_same_deviations(world: &mut BddWorld) {
    assert_same_limits(world);
    look_down_at(world, [5.0, 5.0, 0.0]);
    assert_same_places(world);
    assert_label_at(world, "Min: 1 mm", [0.0, 0.0, 0.1]);
}
