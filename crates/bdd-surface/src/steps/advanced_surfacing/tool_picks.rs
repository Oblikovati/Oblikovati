// SPDX-License-Identifier: GPL-2.0-only
//! Picks into the selections of an open tool, and what the tool then made. A step that starts a
//! tool must use its panel, because another action proves nothing (review of #4453).

use super::{
    assertions::live_bodies,
    audit::{
        drawn_panels::{click_place, look_down_at},
        notes::{recall, remember},
    },
    geometry_probe::{Point3, body_edges, distance, live_faces},
    shared::{click_ui_widget, exec_cmd, list_model_features, start_named_tool},
};
use crate::{steps::expect, wait::wait_for, world::BddWorld};
use oblikovati_api::{
    types::{Point, Vector},
    wire::SetCameraArgs,
};
use std::time::Duration;

/// The open panel covers the left part of the view, thus a picked place is this far, in cm, to the
/// right of the middle.
const BESIDE_PANEL_CM: f64 = 7.0;
/// Distance in cm along each axis from the camera at the corner to the place that it looks at.
const CORNER_CM: f64 = 25.0;
/// A tool with a large body needs this time to finish.
const CLOSE_TIME: Duration = Duration::from_secs(20);
const BEFORE: &str = "features-before-tool";

/// Keep which features the model has, start `tool`, and wait for its panel.
///
/// # Example
/// `begin(world, "Surface.BoundaryPatch");`
pub(crate) fn begin(world: &mut BddWorld, tool: &str) {
    keep_features(world);
    // A command identifier is one word, and the command line would take it as a line of input.
    if tool.contains('.') {
        exec_cmd(world, tool);
    } else {
        start_named_tool(world, tool);
    }
    expect::dialog_open(world, true);
}

/// The panel does not accept the value of a field, and it shows the `limits` of the value.
///
/// # Example
/// `assert_value_refused(world, &["0.1", "2.0"]);`
pub(crate) fn assert_value_refused(world: &BddWorld, limits: &[&str]) {
    expect::text_shown(world, limits);
    expect::widget_enabled(world, &["OK"], false);
}

/// Keep which features the model has, for `made` and `assert_nothing_made`.
///
/// # Example
/// `keep_features(world);`
pub(crate) fn keep_features(world: &mut BddWorld) {
    let features = list_model_features(world);
    let ids: Vec<f64> = features.iter().map(|feature| feature.id as f64).collect();
    remember(world, BEFORE, &ids);
}

/// Accept the open panel, and make sure that it closes. The failure has the reason of the tool.
///
/// # Example
/// `accept(world);`
pub(crate) fn accept(world: &mut BddWorld) {
    click_ui_widget(world, "OK");
    let is_closed = wait_for(CLOSE_TIME, || {
        let nodes = world.query_widgets().ok()?;
        (!nodes.iter().any(|node| node.role == "dialog")).then_some(())
    });
    assert!(
        is_closed.is_some(),
        "the panel stays open: {}",
        refusal(world)
    );
}

/// The status line, which gives the reason when a tool does not accept its panel.
fn refusal(world: &BddWorld) -> String {
    let client = world.client().expect("wire client");
    client.status().text().expect("status.getText").text
}

/// Names of the features that the model has now and did not have when the tool started.
///
/// # Example
/// `assert_eq!(new_features(world).len(), 2);`
pub(crate) fn new_features(world: &BddWorld) -> Vec<String> {
    let before = recall(world, BEFORE);
    let is_new = |id: u64| !before.contains(&(id as f64));
    let features = list_model_features(world).into_iter();
    let new = features.filter(|feature| is_new(feature.id));
    new.map(|feature| feature.name).collect()
}

/// Name of the one feature that the tool made.
///
/// # Example
/// `let blend = made(world);`
pub(crate) fn made(world: &BddWorld) -> String {
    let mut names = new_features(world);
    assert_eq!(names.len(), 1, "features that the tool made: {names:?}");
    names.remove(0)
}

/// The model has only the features that it had when the tool started.
///
/// # Example
/// `assert_nothing_made(world);`
pub(crate) fn assert_nothing_made(world: &BddWorld) {
    let names = new_features(world);
    assert!(names.is_empty(), "expected no new feature, got {names:?}");
}

/// Make the selection `field` of the open panel active, and click the place `at` in cm.
///
/// # Example
/// `pick_at(world, "Edges or Profile", [5.0, 0.0, 0.0]);`
pub(crate) fn pick_at(world: &mut BddWorld, field: &str, at: Point3) {
    look_down_at(world, [at[0] - BESIDE_PANEL_CM, at[1], at[2]]);
    pick_in_view(world, field, at);
}

fn pick_in_view(world: &mut BddWorld, field: &str, at: Point3) {
    let pressed = world.click_widget_with_role(field, "button");
    pressed.unwrap_or_else(|e| panic!("press {field:?}: {e}"));
    click_place(world, at);
}

/// As `pick_at`, but the camera looks from the corner of the model with the largest X, Y and Z,
/// because a camera that looks down shows a vertical edge as one point.
///
/// # Example
/// `pick_from_corner(world, "Edges", [10.0, 10.0, 5.0]);`
pub(crate) fn pick_from_corner(world: &mut BddWorld, field: &str, at: Point3) {
    pick_from_side(world, field, at, 1.0);
}

/// As `pick_from_corner`, but from the opposite corner, which has the lowest X, Y and Z.
///
/// # Example
/// `pick_from_low_corner(world, "Surfaces", [5.0, 5.0, 0.0]);`
pub(crate) fn pick_from_low_corner(world: &mut BddWorld, field: &str, at: Point3) {
    pick_from_side(world, field, at, -1.0);
}

fn pick_from_side(world: &mut BddWorld, field: &str, at: Point3, side: f64) {
    // The right side of this view is the direction (-1, 1, 0), or its opposite from below.
    let shift = side * BESIDE_PANEL_CM / std::f64::consts::SQRT_2;
    let [x, y, z] = [at[0] + shift, at[1] - shift, at[2]];
    let away = side * CORNER_CM;
    let camera = SetCameraArgs {
        eye: Point {
            x: x + away,
            y: y + away,
            z: z + away,
        },
        target: Point { x, y, z },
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
    pick_in_view(world, field, at);
}

/// Pick the edge or the curve that is nearest to `near` into the selection `field`.
///
/// # Example
/// `pick_edge_near(world, "Edges or Profile", [10.0, 5.0, 0.0]);`
pub(crate) fn pick_edge_near(world: &mut BddWorld, field: &str, near: Point3) {
    let edges = all_edges(world);
    let at = nearest(edges.iter().flat_map(|edge| inner(edge)).collect(), near);
    pick_at(world, field, at);
}

/// Pick the face whose middle is nearest to `near` into the selection `field`.
///
/// # Example
/// `pick_face_near(world, "Surfaces", [5.0, 5.0, 0.0]);`
pub(crate) fn pick_face_near(world: &mut BddWorld, field: &str, near: Point3) {
    let middles = live_faces(world).into_iter().map(|face| face.point);
    let at = nearest(middles.collect(), near);
    pick_at(world, field, at);
}

/// Nine points on the edge or the curve that is nearest to `near`.
///
/// # Example
/// `let profile = edge_near(world, [11.0, 5.0, 1.0]);`
pub(crate) fn edge_near(world: &BddWorld, near: Point3) -> Vec<Point3> {
    let edges = all_edges(world);
    let at = nearest(edges.iter().flat_map(|edge| inner(edge)).collect(), near);
    let has_place = |edge: &Vec<Point3>| edge.contains(&at);
    let found = edges.into_iter().find(has_place);
    found.expect("the edge of the nearest place")
}

fn all_edges(world: &BddWorld) -> Vec<Vec<Point3>> {
    let bodies = live_bodies(world).into_iter();
    bodies.flat_map(|body| body_edges(world, body, 9)).collect()
}

/// The places of an edge without its ends, because two edges have the same end.
fn inner(edge: &[Point3]) -> Vec<Point3> {
    edge[1..edge.len() - 1].to_vec()
}

fn nearest(places: Vec<Point3>, near: Point3) -> Point3 {
    let closest = |a: &Point3, b: &Point3| distance(*a, near).total_cmp(&distance(*b, near));
    let found = places.into_iter().min_by(closest);
    found.unwrap_or_else(|| panic!("expected geometry near {near:?} cm, got an empty model"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_nearest_place_is_picked() {
        let places = vec![[0.0; 3], [4.0, 0.0, 0.0], [9.0, 0.0, 0.0]];
        assert_eq!(nearest(places, [5.0, 1.0, 0.0]), [4.0, 0.0, 0.0]);
    }

    #[test]
    #[should_panic(expected = "empty model")]
    fn an_empty_model_has_no_place_to_pick() {
        nearest(Vec::new(), [0.0; 3]);
    }
}
