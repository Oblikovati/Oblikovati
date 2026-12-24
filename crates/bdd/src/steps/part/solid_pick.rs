// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on the faces and the edges of a body (#4432).
//!
//! A step that says "selects the top face" must move the pointer to a visible place of this face.

use crate::{
    steps::camera_view::{Pixel, ScreenCamera, Space},
    world::BddWorld,
};
use oblikovati_api::wire::{BodyEdgeEvaluateArgs, FaceFacetsArgs, FindUsingRayArgs};

/// Chord tolerance (cm) of the triangles that give the places of a face.
const PLACE_TOLERANCE_CM: f64 = 0.05; // tol:display
/// Radius (cm) of the line of sight that finds an edge.
const EDGE_REACH_CM: f64 = 0.02; // tol:pick
/// A panel can hide the middle of a face, thus each triangle has a grid with this many steps.
const TRIANGLE_STEPS: u32 = 12;
/// Share of the parameter range of an edge for each place that a click can use.
const EDGE_PLACES: [f64; 9] = [0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8, 0.1, 0.9];

/// Click a visible place of the face `key`.
///
/// # Example
/// `solid_pick::click_face(world, 0, &top_planar_face(world, 0).key)`
pub(super) fn click_face(world: &mut BddWorld, body: usize, key: &str) {
    let places = face_places(world, body, key);
    let at = visible_place(world, body, key, places, 0.0);
    world.click_at(at).expect("click the face");
}

/// Click a visible place of the edge `key`, away from its ends.
///
/// # Example
/// `solid_pick::click_edge(world, 0, &key)`
pub(super) fn click_edge(world: &mut BddWorld, body: usize, key: &str) {
    let places = edge_places(world, body, key);
    let at = visible_place(world, body, key, places, EDGE_REACH_CM);
    world.click_at(at).expect("click the edge");
}

/// Places in each triangle of a face, the largest triangle first and its middle before the rest.
fn face_places(world: &BddWorld, body: usize, key: &str) -> Vec<Space> {
    let args = FaceFacetsArgs {
        body_index: wire_index(body),
        face_key: key.to_owned(),
        tolerance: PLACE_TOLERANCE_CM,
    };
    let client = world.client().expect("wire client");
    let facets = client.body().face_calculate_facets(&args);
    let facets = facets.unwrap_or_else(|cause| panic!("face.calculateFacets({key:?}): {cause}"));
    let points = triples(&facets.vertex_coordinates.unwrap_or_default());
    let indices = facets.vertex_indices.unwrap_or_default();
    let corner = |index: &i64| points[usize::try_from(*index).expect("vertex index")];
    let mut triangles: Vec<[Space; 3]> = indices
        .as_chunks::<3>()
        .0
        .iter()
        .map(|three| three.each_ref().map(corner))
        .collect();
    triangles.sort_by(|a, b| double_area(b).total_cmp(&double_area(a)));
    let shares = triangle_shares();
    let places = |t: &[Space; 3]| shares.iter().map(|share| place_in(t, *share)).collect();
    triangles
        .iter()
        .flat_map(|t| -> Vec<Space> { places(t) })
        .collect()
}

/// The shares of the three corners for a grid of places, the most central place first.
fn triangle_shares() -> Vec<Space> {
    let steps = TRIANGLE_STEPS;
    let rows = (1..steps).flat_map(|a| (1..steps - a).map(move |b| [a, b, steps - a - b]));
    let mut shares: Vec<[u32; 3]> = rows.collect();
    shares.sort_by_key(|share| std::cmp::Reverse(share.iter().min().copied()));
    let part = |count: u32| f64::from(count) / f64::from(steps);
    shares.iter().map(|share| share.map(part)).collect()
}

fn place_in(corners: &[Space; 3], shares: Space) -> Space {
    std::array::from_fn(|i| (0..3).map(|c| corners[c][i] * shares[c]).sum())
}

fn double_area([a, b, c]: &[Space; 3]) -> f64 {
    let (u, v): (Space, Space) = (
        std::array::from_fn(|i| b[i] - a[i]),
        std::array::from_fn(|i| c[i] - a[i]),
    );
    let (x, y) = (u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2]);
    x.hypot(y).hypot(u[0] * v[1] - u[1] * v[0])
}

fn edge_places(world: &BddWorld, body: usize, key: &str) -> Vec<Space> {
    let evaluate = |inputs: Option<Vec<f64>>| {
        let args = BodyEdgeEvaluateArgs {
            body_index: wire_index(body),
            edge_key: key.to_owned(),
            inputs,
            ..Default::default()
        };
        let client = world.client().expect("wire client");
        let found = client.body().edge_evaluate(&args);
        found.unwrap_or_else(|cause| panic!("body.edgeEvaluate({key:?}): {cause}"))
    };
    let [start, end] = evaluate(None).param_range;
    let at = EDGE_PLACES.map(|share| start + (end - start) * share);
    let points = evaluate(Some(at.to_vec())).points;
    triples(&points.unwrap_or_default())
}

fn triples(values: &[f64]) -> Vec<Space> {
    values.as_chunks::<3>().0.to_vec()
}

fn wire_index(body: usize) -> i64 {
    i64::try_from(body).expect("body index")
}

/// The first place that no other part of the body and no panel hides.
fn visible_place(
    world: &BddWorld,
    body: usize,
    key: &str,
    places: Vec<Space>,
    reach: f64,
) -> [i16; 2] {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.getCamera");
    let window = world.shell.os_window.as_ref().expect("live OS window");
    let camera = ScreenCamera::new(&camera, window.bounds).expect("camera of the view");
    let covered = covered_areas(world);
    let count = places.len();
    let seen = places.into_iter().find_map(|place| {
        let pixel = camera.pixel(place).filter(|at| is_free(*at, &covered))?;
        is_first_on_sight(world, body, key, camera.sight(place), reach).then_some(pixel)
    });
    let pixel = seen.unwrap_or_else(|| {
        panic!("{key:?} of body {body}: expected a visible place, none of {count} is visible")
    });
    pixel.map(|value| value.round() as i16)
}

fn is_first_on_sight(
    world: &BddWorld,
    body: usize,
    key: &str,
    [origin, direction]: [Space; 2],
    reach: f64,
) -> bool {
    let args = FindUsingRayArgs {
        body_index: wire_index(body),
        origin: Some(origin.to_vec()),
        direction: Some(direction.to_vec()),
        radius: reach,
        find_first_only: false,
    };
    let client = world.client().expect("wire client");
    let hits = client
        .body()
        .find_using_ray(&args)
        .expect("body.findUsingRay");
    let hits = hits.hits.unwrap_or_default();
    let nearest = hits.iter().map(|hit| hit.distance).fold(f64::MAX, f64::min);
    let on_it = hits.iter().find(|hit| hit.key == key);
    on_it.is_some_and(|hit| hit.distance <= nearest + reach + PLACE_TOLERANCE_CM)
}

/// The areas of the window that are not the view: docks, bars, and open panels.
/// The place of each widget on the screen: left, top, width, and height.
pub(super) fn covered_areas(world: &BddWorld) -> Vec<[f64; 4]> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let nodes = nodes.into_iter().filter(|node| node.role != "frame");
    let areas = nodes.filter_map(|node| node.bounds);
    areas.map(|area| area.map(f64::from)).collect()
}

fn is_free([x, y]: Pixel, covered: &[[f64; 4]]) -> bool {
    let inside = |[left, top, width, height]: &[f64; 4]| {
        (*left..=left + width).contains(&x) && (*top..=top + height).contains(&y)
    };
    !covered.iter().any(inside)
}
