// SPDX-License-Identifier: GPL-2.0-only
//! Real clicks on the faces and the edges of a body (#4432).
//!
//! A step that says "selects the top face" must move the pointer to a visible place of this face.

use super::patterns_work_group::ops::{body_count, dot, edge_keys, face_keys};
use super::preview_view::SIDES;
use crate::{
    steps::{
        camera_view::{Pixel, ScreenCamera, Space},
        shell::workspace_viewport_group::common::set_view_orientation,
    },
    world::BddWorld,
};
use oblikovati_api::types::Point;
use oblikovati_api::wire::{
    BodyEdgeEvaluateArgs, BodyRangeBoxArgs, FaceFacetsArgs, FindUsingRayArgs, LocatedEntityInfo,
    SetCameraArgs,
};

/// Chord tolerance (cm) of the triangles that give the places of a face.
const PLACE_TOLERANCE_CM: f64 = 0.05; // tol:display
/// Radius (cm) of the line of sight that finds an edge.
const EDGE_REACH_CM: f64 = 0.02; // tol:pick
/// A panel can hide the middle of a face, thus each triangle has a grid with this many steps.
const TRIANGLE_STEPS: u32 = 12;
/// The places of a face that a search tries in one view.
const MOST_PLACES: usize = 100;
/// A click nearer than this to a corner can select the corner.
const CORNER_REACH_PIXELS: f64 = 12.0;
/// Share of the parameter range of an edge for each place that a click can use.
const EDGE_PLACES: [f64; 9] = [0.5, 0.4, 0.6, 0.3, 0.7, 0.2, 0.8, 0.1, 0.9];

/// Click a visible place of the face `key`.
///
/// # Example
/// `solid_pick::click_face(world, 0, &top_planar_face(world, 0).key)`
pub(super) fn click_face(world: &mut BddWorld, body: usize, key: &str) {
    let places = face_places(world, body, key);
    let corners: Vec<_> = face_triangles(world, body, key)
        .into_iter()
        .flatten()
        .collect();
    let at = on_a_side(world, || {
        let inner = far_from(world, &corners, &places);
        visible_place(world, body, key, &inner, 0.0)
            .or_else(|| visible_place(world, body, key, &places, 0.0))
    });
    let at = at.unwrap_or_else(|| hidden_face(world, body, key, places.first().copied()));
    world.click_at(at).expect("click the face");
}

/// Click a visible place of the body, on one of its faces.
///
/// # Example
/// `solid_pick::click_body(world, 1)`
pub(super) fn click_body(world: &mut BddWorld, body: usize) {
    let keys = face_keys(world, body);
    let faces: Vec<_> = keys
        .iter()
        .map(|key| (key, face_places(world, body, key)))
        .collect();
    let at = on_a_side(world, || {
        let mut faces = faces.iter();
        faces.find_map(|(key, places)| visible_place(world, body, key, places, 0.0))
    });
    world
        .click_at(at.unwrap_or_else(|| hidden(body, "each face")))
        .expect("click the body");
}

/// Click a place of the model that is not on a body, for example a point of a sketch line.
///
/// # Example
/// `solid_pick::click_space(world, [0.3, 0.0, 0.0])`
pub(super) fn click_space(world: &mut BddWorld, place: Space) {
    let at = free_pixel(world, place);
    world.click_at(at).expect("click the place");
}

/// Turn the wheel over a place of the model: the view zooms in on it.
///
/// # Example
/// `solid_pick::zoom_in_on(world, [0.0, 0.0, 2.0], 5)`
pub(super) fn zoom_in_on(world: &mut BddWorld, place: Space, notches: i16) {
    let [x, y] = free_pixel(world, place);
    let turned = world.scroll_at(x, y, notches);
    turned.expect("turn the wheel over the place");
}

/// The pixel of a place that is in the view and not below a widget.
fn free_pixel(world: &BddWorld, place: Space) -> [i16; 2] {
    first_free(world, &[place])
}

/// Click the first of the places that no panel hides, for example one of the corners of a block.
///
/// # Example
/// `solid_pick::click_first_free(world, &[[0.0; 3], [1.0, 0.0, 0.0]])`
pub(super) fn click_first_free(world: &mut BddWorld, places: &[Space]) {
    let at = first_free(world, places);
    world.click_at(at).expect("click the place");
}

fn first_free(world: &BddWorld, places: &[Space]) -> [i16; 2] {
    let covered = covered_areas(world);
    let camera = view_camera(world);
    let pixels: Vec<_> = places.iter().map(|place| camera.pixel(*place)).collect();
    let mut seen = pixels.iter().flatten();
    let at = seen.find(|at| is_free(**at, &covered)).unwrap_or_else(|| {
        panic!("places {places:?} at {pixels:?}: expected one in the view and free of widgets")
    });
    at.map(|value| value.round() as i16)
}

/// The places that a click near a corner does not reach: a field for a face or a point takes the
/// point when it is near.
fn far_from(world: &BddWorld, corners: &[Space], places: &[Space]) -> Vec<Space> {
    let camera = view_camera(world);
    let corners: Vec<_> = corners.iter().filter_map(|at| camera.pixel(*at)).collect();
    let is_far = |place: &&Space| {
        let at = camera.pixel(**place);
        at.is_some_and(|[x, y]| {
            let mut corners = corners.iter();
            corners.all(|[a, b]| (x - a).hypot(y - b) > CORNER_REACH_PIXELS)
        })
    };
    places.iter().filter(is_far).copied().collect()
}

/// Look for a place in the view as it is, and then from each side of the model, as a user turns
/// the view when another body or the panel hides the item.
fn on_a_side(world: &BddWorld, find: impl Fn() -> Option<[i16; 2]>) -> Option<[i16; 2]> {
    find().or_else(|| {
        SIDES.into_iter().find_map(|side| {
            set_view_orientation(world, side);
            find()
        })
    })
}

/// Stop with the reason why the middle of a face is not visible.
fn hidden_face(world: &BddWorld, body: usize, key: &str, middle: Option<Space>) -> ! {
    let Some(middle) = middle else {
        hidden(body, &format!("{key} without triangles"));
    };
    let camera = view_camera(world);
    let at = camera.pixel(middle);
    let covered = covered_areas(world);
    let is_open = at.is_some_and(|at| is_free(at, &covered));
    let hits = hits_of_body(world, body, camera.sight(middle), 0.0);
    let hits: Vec<_> = hits.iter().map(|hit| (&hit.key, hit.distance)).collect();
    hidden(
        body,
        &format!("{key} at {at:?} (free of widgets: {is_open}, on the sight: {hits:?})"),
    )
}

fn hidden(body: usize, what: &str) -> ! {
    panic!("{what:?} of body {body}: expected a visible place, found none")
}

/// Click a visible place of the edge `key`, away from its ends.
///
/// # Example
/// `solid_pick::click_edge(world, 0, &key)`
pub(super) fn click_edge(world: &mut BddWorld, body: usize, key: &str) {
    let places = edge_places(world, body, key);
    let at = on_a_side(world, || {
        visible_place(world, body, key, &places, EDGE_REACH_CM)
    });
    world
        .click_at(at.unwrap_or_else(|| hidden(body, key)))
        .expect("click the edge");
}

/// The edge whose middle is the farthest in `direction`.
///
/// # Example
/// `solid_pick::edge_toward(world, 0, [0.0, 1.0, 1.0])`
pub(super) fn edge_toward(world: &BddWorld, body: usize, direction: Space) -> String {
    let distance = |key: &String| dot(middle(&edge_places(world, body, key)), direction);
    let keys = edge_keys(world, body);
    let mut far = keys.into_iter().map(|key| (distance(&key), key));
    let first = far.next().expect("a body with an edge");
    far.fold(
        first,
        |best, next| if next.0 > best.0 { next } else { best },
    )
    .1
}

/// Turn the view until the camera looks at an edge from the outside of its body.
///
/// # Example
/// `solid_pick::look_at_edge(world, 0, &key)`
pub(super) fn look_at_edge(world: &mut BddWorld, body: usize, key: &str) {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.camera");
    let coordinates = |point: &Point| [point.x, point.y, point.z];
    let (eye, target) = (coordinates(&camera.eye), coordinates(&camera.target));
    let [lowest, highest] = body_box(world, body);
    // The middle of the body, not of the view: the origin of a part can be in one of its corners.
    let center: Space = std::array::from_fn(|i| (lowest[i] + highest[i]) / 2.0);
    let edge = middle_of(world, body, key);
    let toward: Space = std::array::from_fn(|i| {
        let (away, side) = (eye[i] - target[i], edge[i] - center[i]);
        if side.abs() > EDGE_REACH_CM {
            away.abs() * side.signum()
        } else {
            away
        }
    });
    let point = |[x, y, z]: Space| Point { x, y, z };
    let args = SetCameraArgs {
        eye: point(std::array::from_fn(|i| center[i] + toward[i])),
        target: point(center),
        up: camera.up,
        fov: camera.fov,
        projection: camera.projection,
        ..Default::default()
    };
    client.view().set_camera(&args).expect("view.setCamera");
}

/// The lowest and the highest corner of the box around a body (cm).
pub(super) fn body_box(world: &BddWorld, body: usize) -> [Space; 2] {
    let args = BodyRangeBoxArgs {
        body_index: wire_index(body),
        precise: true,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let bounds = client.body().range_box(&args).expect("body.rangeBox");
    [bounds.min, bounds.max].map(|corner| {
        let corner = corner.expect("a corner of the box");
        corner.try_into().expect("three coordinates of a corner")
    })
}

/// The straight edges along `axis` where two sides of a block meet at a right angle:
/// they lie on two borders of the box around the body.
///
/// # Example
/// `solid_pick::sharp_upright_edges(world, [0.0, 0.0, 1.0])`
pub(super) fn sharp_upright_edges(world: &BddWorld, axis: Space) -> Vec<String> {
    let borders = body_box(world, 0);
    let is_border = |i: usize, at: f64| borders.iter().any(|side| (side[i] - at).abs() < 1.0e-6); // tol:pick
    let is_sharp = |places: &[Space]| {
        let (first, last) = (places[0], places[places.len() - 1]);
        let across = (0..3).filter(|i| axis[*i] == 0.0);
        let mut across = across.map(|i| is_border(i, first[i]) && is_border(i, last[i]));
        across.all(|at_border| at_border)
    };
    let mut edges = edge_keys(world, 0);
    edges.retain(|key| is_sharp(&edge_places(world, 0, key)));
    edges
}

/// The edge whose middle is the nearest to a point (cm).
///
/// # Example
/// `solid_pick::edge_near(world, 0, [1.5, 0.0, 1.0])`
pub(super) fn edge_near(world: &BddWorld, body: usize, point: Space) -> String {
    let distance = |key: &String| {
        let middle = middle_of(world, body, key);
        let offset: Space = std::array::from_fn(|i| middle[i] - point[i]);
        dot(offset, offset)
    };
    let keys = edge_keys(world, body).into_iter();
    let near = keys.map(|key| (distance(&key), key));
    near.min_by(|a, b| a.0.total_cmp(&b.0))
        .expect("a body with an edge")
        .1
}

/// The length (cm) of a straight edge.
pub(super) fn straight_length(world: &BddWorld, body: usize, key: &str) -> f64 {
    let places = edge_places(world, body, key);
    let at = |share: f64| {
        let index = EDGE_PLACES.iter().position(|place| *place == share);
        places[index.expect("a share in EDGE_PLACES")]
    };
    let (a, b) = (at(0.1), at(0.9));
    let along: Space = std::array::from_fn(|i| b[i] - a[i]);
    dot(along, along).sqrt() / 0.8
}

/// The middle of an edge (cm).
///
/// # Example
/// `solid_pick::middle_of(world, 0, &key)[2]`
pub(super) fn middle_of(world: &BddWorld, body: usize, key: &str) -> Space {
    middle(&edge_places(world, body, key))
}

fn middle(places: &[Space]) -> Space {
    let count = f64::from(u32::try_from(places.len()).expect("a few places"));
    std::array::from_fn(|i| places.iter().map(|place| place[i]).sum::<f64>() / count)
}

/// A place inside a face that is the same in each copy of this face.
///
/// # Example
/// `solid_pick::face_middle(world, 0, &disc.key)[1]`
pub(super) fn face_middle(world: &BddWorld, body: usize, key: &str) -> Space {
    middle(&face_places(world, body, key))
}

/// The lowest and the highest Z (cm) of a face.
///
/// # Example
/// `let [apex, _] = solid_pick::face_heights(world, 0, &cone);`
pub(super) fn face_heights(world: &BddWorld, body: usize, key: &str) -> [f64; 2] {
    let triangles = face_triangles(world, body, key);
    let heights = triangles.iter().flatten().map(|corner| corner[2]);
    heights.fold([f64::MAX, f64::MIN], |[low, high], z| {
        [low.min(z), high.max(z)]
    })
}

/// The area of a face (cm2) from its triangles; an open surface has no other measure in the API.
///
/// # Example
/// `solid_pick::face_area(world, 0, &wall.key) > 1.0`
pub(super) fn face_area(world: &BddWorld, body: usize, key: &str) -> f64 {
    let triangles = face_triangles(world, body, key);
    triangles.iter().map(double_area).sum::<f64>() / 2.0
}

/// Places in each triangle of a face, the largest triangle first and its middle before the rest.
fn face_places(world: &BddWorld, body: usize, key: &str) -> Vec<Space> {
    let mut triangles = face_triangles(world, body, key);
    triangles.sort_by(|a, b| double_area(b).total_cmp(&double_area(a)));
    let shares = triangle_shares();
    let places = |t: &[Space; 3]| shares.iter().map(|share| place_in(t, *share)).collect();
    triangles
        .iter()
        .flat_map(|t| -> Vec<Space> { places(t) })
        .collect()
}

fn face_triangles(world: &BddWorld, body: usize, key: &str) -> Vec<[Space; 3]> {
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
    let corners = indices.as_chunks::<3>().0.iter();
    corners.map(|three| three.each_ref().map(corner)).collect()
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

pub(super) fn view_camera(world: &BddWorld) -> ScreenCamera {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.getCamera");
    let window = world.shell.os_window.as_ref().expect("live OS window");
    ScreenCamera::new(&camera, window.bounds).expect("camera of the view")
}

/// The first place that no part of a solid body and no panel hides.
fn visible_place(
    world: &BddWorld,
    body: usize,
    key: &str,
    places: &[Space],
    reach: f64,
) -> Option<[i16; 2]> {
    let camera = view_camera(world);
    let covered = covered_areas(world);
    // Each place needs an answer of the application. A hidden face of a round body has thousands of
    // places, and they took a quarter of an hour.
    let step = places.len().div_ceil(MOST_PLACES).max(1);
    let seen = places.iter().step_by(step).find_map(|place| {
        let pixel = camera.pixel(*place).filter(|at| is_free(*at, &covered))?;
        is_first_on_sight(world, body, key, camera.sight(*place), reach).then_some(pixel)
    });
    seen.map(|pixel| pixel.map(|value| value.round() as i16))
}

fn is_first_on_sight(
    world: &BddWorld,
    body: usize,
    key: &str,
    sight: [Space; 2],
    reach: f64,
) -> bool {
    let hits: Vec<_> = (0..body_count(world))
        .map(|other| hits_of_body(world, other, sight, reach))
        .collect();
    let margin = reach + PLACE_TOLERANCE_CM;
    let nearest = |of_body: &Vec<LocatedEntityInfo>| {
        let distances = of_body.iter().map(|hit| hit.distance);
        distances.fold(f64::MAX, f64::min)
    };
    let others = hits.iter().enumerate().filter(|(other, _)| *other != body);
    // Two bodies can touch, and then a click at the common surface can select each of them.
    let is_clear = |hit: &LocatedEntityInfo| {
        let mut others = others.clone();
        others.all(|(_, of_body)| nearest(of_body) > hit.distance + margin)
    };
    let on_it = hits[body].iter().find(|hit| hit.key == key);
    if reach == 0.0 {
        let others = hits[body].iter().filter(|hit| hit.key != key);
        let other_face_nearest = others.map(|hit| hit.distance).fold(f64::MAX, f64::min);
        return on_it.is_some_and(|hit| {
            hit.distance + PLACE_TOLERANCE_CM < other_face_nearest && is_clear(hit)
        });
    }
    on_it.is_some_and(|hit| hit.distance <= nearest(&hits[body]) + margin && is_clear(hit))
}

fn hits_of_body(
    world: &BddWorld,
    body: usize,
    [origin, direction]: [Space; 2],
    reach: f64,
) -> Vec<LocatedEntityInfo> {
    let args = FindUsingRayArgs {
        body_index: wire_index(body),
        origin: Some(origin.to_vec()),
        direction: Some(direction.to_vec()),
        radius: reach,
        find_first_only: false,
    };
    let client = world.client().expect("wire client");
    let hits = client.body().find_using_ray(&args);
    hits.expect("body.findUsingRay").hits.unwrap_or_default()
}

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
