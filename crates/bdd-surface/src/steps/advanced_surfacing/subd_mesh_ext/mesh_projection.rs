// SPDX-License-Identifier: GPL-2.0-only
//! Curves on meshes along the view, a vector and the normals, and their history after the document is open again (#4405).

use super::meshes::{add_mesh, distance_to, grid, triangles_of};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                drawn_panels::look_down_at,
                notes::{recall, remember},
                reopened_surfaces::edit_last_feature,
            },
            domain_checks::save_close_and_reopen_active_part,
            edit_panel::{close_with, set_open_choice},
            geometry_probe::{Point3, edge_degree, edge_samples, edit_arguments, nearest_on_edge},
            shared::{create_cv_curve, list_model_features},
            tool_picks::{accept, begin, made, pick_at, pick_edge_near},
        },
        expect,
        part::panel_scroll::scroll_to,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{Point, Vector},
    wire::SetCameraArgs,
};
use serde_json::json;

const PROJECT_CURVE: &str = "Mesh Project Curve";
const PROJECT_NORMAL: &str = "Mesh Project Normal";
const CURVE: &str = "SourceCurve";
const MESH: &str = "WorkMesh";
/// Largest distance in cm of a place of the curve from the mesh.
const ON_CM: f64 = 1e-3;
/// The place in cm along X where the user moves the source curve to.
const MOVED_X: f64 = 2.0;

/// The mesh is a half pipe along X with a radius of 6 cm, and the curve goes across it.
fn pipe(_: f64, y: f64) -> f64 {
    (36.0 - (y - 5.0).powi(2)).sqrt() - 6.0
}

fn add_curve_over_mesh(world: &mut BddWorld) {
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [10.0; 2], 20, pipe, |_, _| true),
    );
    let line = [1.0, 4.0, 6.0, 9.0].map(|y| [5.0, y, 2.0]);
    create_cv_curve(world, CURVE, &line);
}

#[given("a curve above a mesh")]
#[given("a curve near a curved mesh")]
fn given_curve_above_mesh(world: &mut BddWorld) {
    add_curve_over_mesh(world);
}

fn project(world: &mut BddWorld, tool: &str, on_curve: Point3, on_mesh: Point3) {
    begin(world, tool);
    pick_edge_near(world, "Curves", on_curve);
    pick_at(world, "Meshes", on_mesh);
    accept(world);
}

#[when("I project it along the view direction")]
fn when_project_along_view(world: &mut BddWorld) {
    project(
        world,
        PROJECT_CURVE,
        [5.0, 5.0, 2.0],
        [1.3, 5.2, pipe(0.0, 5.2)],
    );
}

/// The new curve has degree 1 and all of it is on the mesh.
fn assert_curve_on_mesh(world: &BddWorld) -> Vec<Point3> {
    let curve = made(world);
    assert_eq!(edge_degree(world, &curve, 0), 1, "degree of {curve:?}");
    let places = edge_samples(world, &curve, 0, 21);
    let mesh = triangles_of(world, MESH);
    let worst = places
        .iter()
        .map(|at| distance_to(&mesh, *at))
        .fold(0.0, f64::max);
    assert!(worst < ON_CM, "{curve:?} is {worst} cm from the mesh");
    places
}

/// The camera looks down, thus the projection keeps X and the range of Y.
#[then("a curve lying on the mesh is created")]
fn then_curve_on_mesh_created(world: &mut BddWorld) {
    let places = assert_curve_on_mesh(world);
    let ends = [places[0][1], places[20][1]];
    let fits = places.iter().all(|at| (at[0] - 5.0).abs() < 0.01)
        && (ends[0].min(ends[1]) - 1.0).abs() < 0.01
        && (ends[0].max(ends[1]) - 9.0).abs() < 0.01;
    assert!(
        fits,
        "expected x = 5 cm and y from 1 to 9 cm, got {places:?}"
    );
}

#[given("a projected curve with history")]
fn given_projected_curve_with_history(world: &mut BddWorld) {
    add_curve_over_mesh(world);
    when_project_along_view(world);
    let places = edge_samples(world, &made(world), 0, 9).concat();
    remember(world, "projected-curve", &places);
}

#[when("I rotate the view")]
fn when_rotate_view(world: &mut BddWorld) {
    look_down_at(world, [5.0, 5.0, 0.0]);
    let axis = |x: f64, y: f64, z: f64| Point { x, y, z };
    let camera = SetCameraArgs {
        eye: axis(35.0, -20.0, 25.0),
        target: axis(5.0, 5.0, 0.0),
        up: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let set = client.view().set_camera(&camera);
    set.unwrap_or_else(|e| panic!("view.setCamera({camera:?}): {e}"));
}

#[then("the projected curve is unchanged")]
fn then_projected_curve_unchanged(world: &mut BddWorld) {
    let before = recall(world, "projected-curve");
    let after = edge_samples(world, &made(world), 0, 9).concat();
    assert_eq!(after, before, "places of the projected curve");
}

#[given("a curve 1 mm above a flat mesh")]
fn given_curve_1mm_above_mesh(world: &mut BddWorld) {
    add_mesh(
        world,
        MESH,
        &grid([0.0; 2], [10.0; 2], 8, |_, _| 0.0, |_, _| true),
    );
    let line = [1.0, 4.0, 6.0, 9.0].map(|y| [5.0, y, 0.1]);
    create_cv_curve(world, CURVE, &line);
}

#[when(regex = r"^I project it (?:normal to the mesh|by normal)$")]
fn when_project_normal(world: &mut BddWorld) {
    project(world, PROJECT_NORMAL, [5.0, 5.0, 1.0], [1.3, 5.2, 0.0]);
}

/// The place on the mesh that is nearest to a place of the curve is on the new curve.
#[then("a degree 1 curve on the mesh follows the closest positions")]
fn then_curve_follows_closest(world: &mut BddWorld) {
    assert_curve_on_mesh(world);
    let curve = made(world);
    assert_follows_closest(world, &curve);
}

fn assert_follows_closest(world: &BddWorld, curve: &str) {
    let mesh = triangles_of(world, MESH);
    let places = edge_samples(world, CURVE, 0, 21);
    let found = nearest_on_edge(world, curve, 0, &places).distances;
    for (at, gap) in places.iter().zip(found) {
        let shortest = distance_to(&mesh, *at);
        assert!(
            (gap - shortest).abs() < 0.01,
            "{at:?}: {gap} cm, and the mesh is {shortest} cm away"
        );
    }
}

#[then("the projected curve lies directly beneath it on the mesh")]
fn then_curve_beneath(world: &mut BddWorld) {
    for at in assert_curve_on_mesh(world) {
        let gap = nearest_on_edge(world, CURVE, 0, &[at]).distances[0];
        assert!(
            (gap - 0.1).abs() < ON_CM,
            "expected 0.1 cm from {at:?}, got {gap}"
        );
    }
}

#[when("I project it along a direction vector")]
fn when_project_along_vector(world: &mut BddWorld) {
    begin(world, PROJECT_CURVE);
    set_open_choice(world, "Direction", "Z");
    pick_edge_near(world, "Curves", [5.0, 5.0, 2.0]);
    pick_at(world, "Meshes", [1.3, 5.2, pipe(0.0, 5.2)]);
    accept(world);
}

/// The model has one new feature, and it has the curve.
#[then("the result is one group that holds the projected curves")]
fn then_one_group(world: &mut BddWorld) {
    let group = made(world);
    let mesh = triangles_of(world, MESH);
    for at in edge_samples(world, &group, 0, 21) {
        let gap = distance_to(&mesh, at);
        assert!(gap < ON_CM, "{at:?} is {gap} cm from the mesh");
    }
}

#[given("a curve projected onto a mesh along a direction vector, with history")]
fn given_projected_along_vector(world: &mut BddWorld) {
    add_curve_over_mesh(world);
    when_project_along_vector(world);
}

#[when("I save the document, reopen it and edit the projection feature")]
fn when_reopen_and_edit_projection(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    edit_last_feature(world);
}

#[then("the feature reports the same direction vector, source curve and mesh")]
fn then_same_sources(world: &mut BddWorld) {
    expect::field_value(world, "Direction", "Z");
    let (curve, mesh) = (format!("Curve: {CURVE}"), format!("Mesh: {MESH}"));
    for line in ["Direction: 0.000, 0.000, 1.000", &curve, &mesh] {
        scroll_to(world, line, -2);
        expect::text_shown(world, &[line]);
    }
    close_with(world, "Cancel");
}

#[given("a curve projected normal to a mesh, with history")]
fn given_projected_normal(world: &mut BddWorld) {
    add_curve_over_mesh(world);
    when_project_normal(world);
}

#[when("I save the document, reopen it and move the source curve")]
fn when_reopen_and_move_source(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    let points = [1.0, 4.0, 6.0, 9.0].map(|y| [MOVED_X, y, 2.0]);
    edit_arguments(world, CURVE, &json!({ "points": points, "degree": 3 }));
}

#[then("the projected curve updates to the new closest positions on the mesh")]
fn then_projection_follows(world: &mut BddWorld) {
    let features = list_model_features(world);
    let curve = &features.last().expect("the projection").name;
    assert_follows_closest(world, curve);
    let places = edge_samples(world, curve, 0, 21);
    let is_moved = places.iter().all(|at| (at[0] - MOVED_X).abs() < ON_CM);
    assert!(is_moved, "expected X = {MOVED_X} cm, got {places:?}");
}
