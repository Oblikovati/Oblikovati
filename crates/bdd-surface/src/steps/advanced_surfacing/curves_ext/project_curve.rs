// SPDX-License-Identifier: GPL-2.0-only
//! Project through its panel. Each check measures the places of the projected curve (#4405).

use super::project_inputs::{
    ABOVE, AXIS_ROW, GUIDE_DIRECTION, PATCH, SOURCE, add_arch, add_beside, add_vector_object,
    look_along, pick_row,
};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::drawn_panels::look_down_at,
            edit_panel::{self, set_open_choice},
            geometry_probe::{
                Point3, SAME_POINT_CM, body_edges, distance, edge_samples, feature_body, minus,
                nearest_on_edge, nearest_on_surface,
            },
            shared::{click_ui_widget, create_cv_curve},
            tool_picks::{accept, begin, made, pick_edge_near, pick_face_near},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::scroll_to,
        shell::live_controls::control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::UpdateDocumentArgs;

pub(super) const PROJECT: &str = "Surface.ProjectCos";
pub(super) const VECTOR_OPTIONS: &str = "Vector Options";
const LIMITS_MM: [(&str, f64); 2] = [("Positive Distance", 17.5), ("Negative Distance", 18.5)];
const DOWN: Point3 = [0.0, 0.0, -1.0];
const SAMPLES: usize = 9;

pub(super) fn add_above(world: &mut BddWorld) {
    add_arch(world);
    create_cv_curve(world, SOURCE, &ABOVE);
}

fn pick_inputs(world: &mut BddWorld) {
    let places = edge_samples(world, SOURCE, 0, 3);
    pick_edge_near(world, "Curve", places[1]);
    pick_face_near(world, "Surface", [4.5, 4.5, 2.0]);
}

/// All places of the projection `name`, which must be on the patch.
fn places_on_patch(world: &BddWorld, name: &str) -> Vec<Point3> {
    let places = projected_places(world, name);
    let (gap, _) = nearest_on_surface(world, PATCH, &places);
    assert!(gap <= SAME_POINT_CM, "{name:?} is {gap} cm off the patch");
    places
}

pub(super) fn projected_places(world: &BddWorld, name: &str) -> Vec<Point3> {
    let edges = body_edges(world, feature_body(world, name), SAMPLES);
    assert!(!edges.is_empty(), "{name:?}: expected a projected curve");
    edges.concat()
}

/// A line along `direction` through each place meets the source, which has the same value `level`
/// for the coordinate `axis` at each place.
pub(super) fn assert_projected_along(
    world: &BddWorld,
    places: &[Point3],
    direction: Point3,
    (axis, level): (usize, f64),
) {
    let back = moved_to_level(places, direction, (axis, level));
    let hit = nearest_on_edge(world, SOURCE, 0, &back);
    let gap = hit.distances.iter().copied().fold(0.0, f64::max);
    assert!(
        gap <= SAME_POINT_CM,
        "{gap} cm between the source and the lines along {direction:?} through {places:?}"
    );
    let reached = |end: f64| hit.params.iter().any(|at| (at - end).abs() < 1e-3);
    assert!(
        reached(0.0) && reached(1.0),
        "expected both ends of the source, got {:?}",
        hit.params
    );
}

fn moved_to_level(
    places: &[Point3],
    direction: Point3,
    (axis, level): (usize, f64),
) -> Vec<Point3> {
    let moved = |at: &Point3| {
        let length = (level - at[axis]) / direction[axis];
        std::array::from_fn(|i| at[i] + length * direction[i])
    };
    places.iter().map(moved).collect()
}

pub(super) fn assert_below_source(world: &BddWorld) {
    let places = places_on_patch(world, &made(world));
    assert_projected_along(world, &places, DOWN, (2, ABOVE[0][2]));
}

fn assert_along_from_beside(world: &BddWorld, direction: Point3) {
    let places = places_on_patch(world, &made(world));
    let level = edge_samples(world, SOURCE, 0, 2)[0][0];
    assert_projected_along(world, &places, direction, (0, level));
}

#[given("a curve above a curved patch, viewed from the top")]
fn given_curve_above_patch(world: &mut BddWorld) {
    add_above(world);
    look_down_at(world, [4.5, 4.5, 0.0]);
}

#[given("a curve above a curved patch and Create set to Curves")]
fn given_create_curves(world: &mut BddWorld) {
    add_above(world);
    begin(world, PROJECT);
    set_open_choice(world, "Create", "Curves");
}

#[given("a curve near a curved patch and Vector Options set to Normal")]
fn given_vector_normal(world: &mut BddWorld) {
    add_above(world);
    begin(world, PROJECT);
    set_open_choice(world, VECTOR_OPTIONS, "Normal");
}

#[given("a construction vector object and a curve above a curved patch")]
fn given_vector_object(world: &mut BddWorld) {
    add_beside(world);
    add_vector_object(world);
}

#[given("a projection made along a picked vector object")]
fn given_projection_along_object(world: &mut BddWorld) {
    given_vector_object(world);
    when_project_along_object(world);
    assert_along_from_beside(world, GUIDE_DIRECTION);
}

#[given(
    "a projection made with Create Curves, Vector Options Z, Limit Projection on, Positive Distance 17.5 and Negative Distance 18.5"
)]
fn given_limited_projection(world: &mut BddWorld) {
    given_create_curves(world);
    click_ui_widget(world, "Limit Projection");
    for (field, value) in LIMITS_MM {
        fill_field(world, field, &format!("{value} mm"));
    }
    when_project_along_z(world);
    assert_below_source(world);
}

#[given("a projection made with Vector Options View")]
fn given_view_projection(world: &mut BddWorld) {
    given_curve_above_patch(world);
    when_project_along_view(world);
    assert_below_source(world);
}

#[when("I project the curve onto the patch along the view direction")]
fn when_project_along_view(world: &mut BddWorld) {
    begin(world, PROJECT);
    expect::field_value(world, VECTOR_OPTIONS, "View");
    pick_inputs(world);
    accept(world);
}

#[when("I project the curve onto the patch along Z")]
fn when_project_along_z(world: &mut BddWorld) {
    set_open_choice(world, VECTOR_OPTIONS, "Z");
    when_project(world);
}

#[when("I project the curve onto the patch")]
fn when_project(world: &mut BddWorld) {
    pick_inputs(world);
    accept(world);
}

#[when("I project the curve along the picked vector object")]
fn when_project_along_object(world: &mut BddWorld) {
    project_along_object(world);
}

/// Project the source along the picked row of the vector.
pub(super) fn project_along_object(world: &mut BddWorld) {
    begin(world, PROJECT);
    set_open_choice(world, VECTOR_OPTIONS, "Picked");
    pick_inputs(world);
    pick_row(world, "Vector", AXIS_ROW);
    accept(world);
}

#[when(regex = "^I edit the feature and change Vector Options to (X|View)$")]
fn when_change_vector(world: &mut BddWorld, option: String) {
    // From this side the view goes along X, where the patch is.
    look_along(world, [1.0, 0.0, 0.0], [4.5, 4.5, 1.0]);
    let name = made(world);
    edit_panel::set_choice(world, &name, VECTOR_OPTIONS, &option);
}

#[when("I turn the view and rebuild the document")]
fn when_turn_and_rebuild(world: &mut BddWorld) {
    look_along(world, [1.0, 1.0, -1.0], [4.5, 4.5, 1.0]);
    let client = world.client().expect("wire client");
    let rebuilt = client.documents().rebuild(&UpdateDocumentArgs::default());
    rebuilt.unwrap_or_else(|e| panic!("documents.rebuild: {e}"));
}

/// The projection is on the patch, and the patch has no new edge or curve of its own.
#[then("a curve-on-surface lies on the patch directly below the curve")]
fn then_curve_on_patch(world: &mut BddWorld) {
    assert_below_source(world);
    assert_kind(world, "CurveOnSurface");
}

#[then("a free curve in space lies on the patch below the original curve")]
fn then_free_curve_below(world: &mut BddWorld) {
    assert_below_source(world);
}

#[then("no curve-on-surface is added to the patch")]
fn then_no_curve_on_surface(world: &mut BddWorld) {
    assert_kind(world, "ProjectedCurve");
}

fn assert_kind(world: &BddWorld, expected: &str) {
    let name = made(world);
    assert!(
        name.starts_with(expected),
        "expected a feature of the kind {expected:?}, got {name:?}"
    );
}

/// The places of the patch that are nearest to the source are on the projected curve.
#[then("the projection follows the surface normals")]
fn then_follows_normals(world: &mut BddWorld) {
    let name = made(world);
    let places = places_on_patch(world, &name);
    let (_, normals) = nearest_on_surface(world, PATCH, &places);
    let source = edge_samples(world, SOURCE, 0, 201);
    for (at, normal) in places.iter().zip(normals) {
        let gaps = source
            .iter()
            .map(|from| off_line(minus(*from, *at), normal));
        let gap = gaps.fold(f64::INFINITY, f64::min);
        assert!(
            gap < 0.02,
            "the normal at {at:?} is {gap} cm from the source"
        );
    }
}

/// Distance of the place `to` from the line through the origin along the unit vector `along`.
fn off_line(to: Point3, along: Point3) -> f64 {
    let length: f64 = (0..3).map(|i| to[i] * along[i]).sum();
    distance(to, along.map(|part| part * length))
}

#[then(
    "Edit Feature shows Vector Options Normal with no vector and with Limit Projection unavailable"
)]
fn then_normal_has_no_vector(world: &mut BddWorld) {
    edit_panel::open(world, &made(world));
    expect::field_value(world, VECTOR_OPTIONS, "Normal");
    for role in ["button", "text"] {
        let vector = control(world, role, "Vector");
        assert!(vector.is_err(), "a control for a vector: {vector:?}");
    }
    expect::widget_enabled(world, &["Limit Projection"], false);
    edit_panel::close_with(world, "Cancel");
}

#[then("Edit Feature shows Vector Options Picked with that vector object and its direction")]
fn then_shows_vector_object(world: &mut BddWorld) {
    assert_along_from_beside(world, GUIDE_DIRECTION);
    edit_panel::open(world, &made(world));
    expect::field_value(world, VECTOR_OPTIONS, "Picked");
    expect::field_value(world, "Vector", "1/1");
    let [x, y, z] = GUIDE_DIRECTION;
    let size = x.hypot(y).hypot(z);
    let [x, y, z] = [x / size, y / size, z / size];
    let direction = format!("Direction: {x:.3}, {y:.3}, {z:.3}");
    // The result is a text below the fields, which are higher than the panel.
    scroll_to(world, &direction, -2);
    expect::text_shown(world, &[&format!("Vector: {AXIS_ROW}"), &direction]);
}

#[then("the projection runs along X")]
fn then_runs_along_x(world: &mut BddWorld) {
    assert_along_from_beside(world, [1.0, 0.0, 0.0]);
}

/// The panel shows only the number of the selected objects, thus the new projection tells which
/// object it is.
#[then("changing Vector Options back to Picked offers the same vector object")]
fn then_offers_same_object(world: &mut BddWorld) {
    edit_panel::open(world, &made(world));
    set_open_choice(world, VECTOR_OPTIONS, "Picked");
    expect::field_value(world, "Vector", "1/1");
    edit_panel::close_with(world, "OK");
    assert_along_from_beside(world, GUIDE_DIRECTION);
}

#[then("the feature no longer refers to the vector object")]
fn then_no_vector_object(world: &mut BddWorld) {
    assert_along_from_beside(world, [1.0, 0.0, 0.0]);
    edit_panel::open(world, &made(world));
    expect::field_value(world, VECTOR_OPTIONS, "View");
    set_open_choice(world, VECTOR_OPTIONS, "Picked");
    expect::field_value(world, "Vector", "0/1");
    edit_panel::close_with(world, "Cancel");
}

#[then("Edit Feature shows the same Create, Vector Options, Limit Projection and distance values")]
fn then_same_options(world: &mut BddWorld) {
    edit_panel::open(world, &made(world));
    expect::field_value(world, "Create", "Curves");
    expect::field_value(world, VECTOR_OPTIONS, "Z");
    expect::widget_checked(world, &["Limit Projection"], true);
    for (field, value) in LIMITS_MM {
        let shown = expect::number_in_field(world, field);
        assert!(
            (shown - value).abs() < 1e-6,
            "{field}: {shown}, not {value}"
        );
    }
    edit_panel::close_with(world, "Cancel");
}

#[then("the projected curve does not move")]
fn then_does_not_move(world: &mut BddWorld) {
    assert_below_source(world);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_goes_back_along_the_direction_to_the_level_of_the_source() {
        let back = moved_to_level(&[[2.0, 1.0, 1.0]], [1.0, 0.0, 0.5], (0, -2.0));
        assert_eq!(back, [[-2.0, 1.0, -1.0]]);
    }

    #[test]
    fn the_distance_from_a_line_ignores_the_part_along_it() {
        assert_eq!(off_line([3.0, 0.0, 7.0], [0.0, 0.0, 1.0]), 3.0);
    }
}
