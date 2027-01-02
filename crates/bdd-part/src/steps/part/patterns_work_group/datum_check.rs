// SPDX-License-Identifier: GPL-2.0-only
//! The work planes, axes, and points of the live part, compared with values from the picks (#4432).
//!
//! A new browser row does not tell that the item is at the correct place, thus each step compares
//! the place and the direction in the model with values from the geometry of the body.

use super::ops::dot;
use crate::{
    steps::{
        camera_view::Space,
        expect,
        part::{panel, solid_pick},
        sketch::pick::{pixel_has_selection_color, pixel_is_selected},
    },
    world::BddWorld,
};
use oblikovati_api::wire::{BodyFaceGeometryArgs, WorkAxisInfo, WorkPlaneInfo, WorkPointInfo};

/// Allowed distance (cm) from the calculated place, and deviation of a unit direction.
const PLACE_TOL: f64 = 1.0e-6; // tol:display

pub(super) const X: Space = [1.0, 0.0, 0.0];
pub(super) const Z: Space = [0.0, 0.0, 1.0];
pub(super) const ORIGIN: Space = [0.0; 3];

pub(super) fn minus(a: Space, b: Space) -> Space {
    std::array::from_fn(|i| a[i] - b[i])
}

pub(super) fn cross(a: Space, b: Space) -> Space {
    std::array::from_fn(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        a[j] * b[k] - a[k] * b[j]
    })
}

pub(super) fn unit(a: Space) -> Space {
    let length = dot(a, a).sqrt();
    assert!(length > PLACE_TOL, "direction {a:?}: expected a length");
    a.map(|value| value / length)
}

fn space(raw: Option<&Vec<f64>>, what: &str) -> Space {
    let numbers = raw.and_then(|values| values.as_slice().try_into().ok());
    numbers.unwrap_or_else(|| panic!("{what} {raw:?}: expected three numbers"))
}

/// The work planes that a user made; the three planes of the origin are not in the list.
pub(super) fn own_planes(world: &BddWorld) -> Vec<WorkPlaneInfo> {
    let client = world.client().expect("wire client");
    let listed = client.work_planes().list().expect("workPlanes.list");
    let mut planes = listed.planes.unwrap_or_default();
    planes.retain(|plane| !plane.is_origin);
    planes
}

/// The work axes that a user made.
pub(super) fn own_axes(world: &BddWorld) -> Vec<WorkAxisInfo> {
    let client = world.client().expect("wire client");
    let listed = client.work_axes().list().expect("workAxes.list");
    let mut axes = listed.axes.unwrap_or_default();
    axes.retain(|axis| !axis.is_origin);
    axes
}

/// The work points that a user made.
pub(super) fn own_points(world: &BddWorld) -> Vec<WorkPointInfo> {
    let client = world.client().expect("wire client");
    let listed = client.work_points().list().expect("workPoints.list");
    let mut points = listed.points.unwrap_or_default();
    points.retain(|point| !point.is_origin);
    points
}

/// The row of the item is in the browser, and the item has no fault.
fn healthy_row(world: &mut BddWorld, name: &str, healthy: bool, reason: &str) {
    assert!(healthy, "{name}: expected no fault, got {reason:?}");
    let _ = panel::feature_row(world, name);
}

/// Remember the item that the picks must give, for the step that looks at the result.
pub(super) fn expect_item(world: &mut BddWorld, place: Space, direction: Space) {
    world.part.expected_datum = Some([place, unit(direction)]);
}

fn expected(world: &BddWorld) -> [Space; 2] {
    let expected = world.part.expected_datum;
    expected.expect("a step that picks the references of the work feature")
}

/// The two directions agree, or one is the opposite of the other.
fn parallel(a: Space, b: Space) -> bool {
    let off = cross(a, b);
    dot(off, off).sqrt() < PLACE_TOL
}

/// The newest work plane goes through the expected place and has the expected normal.
pub(super) fn plane_is_correct(world: &mut BddWorld) {
    let [place, normal] = expected(world);
    let plane = own_planes(world).pop().expect("a work plane of the user");
    healthy_row(world, &plane.name, plane.healthy, &plane.reason);
    let found = space(plane.normal.as_ref(), "normal of the plane");
    let origin = space(plane.origin.as_ref(), "origin of the plane");
    let distance = dot(minus(place, origin), normal);
    assert!(
        parallel(found, normal) && distance.abs() < PLACE_TOL,
        "{plane:?}: expected the normal {normal:?} and the place {place:?} on it"
    );
}

/// The newest work axis goes through the expected place and has the expected direction.
pub(super) fn axis_is_correct(world: &mut BddWorld) {
    let [place, direction] = expected(world);
    let axis = own_axes(world).pop().expect("a work axis of the user");
    healthy_row(world, &axis.name, axis.healthy, &axis.reason);
    let found = space(axis.direction.as_ref(), "direction of the axis");
    let origin = space(axis.origin.as_ref(), "origin of the axis");
    let off = cross(minus(place, origin), direction);
    assert!(
        parallel(found, direction) && dot(off, off).sqrt() < PLACE_TOL,
        "{axis:?}: expected the direction {direction:?} and the place {place:?} on it"
    );
}

/// The newest work point is at `place`.
pub(super) fn point_is_at(world: &mut BddWorld, place: Space) {
    let point = own_points(world).pop().expect("a work point of the user");
    healthy_row(world, &point.name, point.healthy, &point.reason);
    let off = minus(
        space(point.position.as_ref(), "position of the point"),
        place,
    );
    assert!(
        dot(off, off).sqrt() < PLACE_TOL,
        "{point:?}: expected it at {place:?}"
    );
}

/// The corner of the first block that is nearest to the viewer, and its neighbours along X and Y.
/// The first view of a part looks from the positive side of each axis.
pub(super) fn near_corners(world: &BddWorld) -> [Space; 3] {
    let [lowest, highest] = solid_pick::body_box(world, 0);
    let along = |axis: usize| {
        let mut corner = highest;
        corner[axis] = lowest[axis];
        corner
    };
    [highest, along(0), along(1)]
}

/// Click the corners for the field `field`; the field counts each of them.
pub(super) fn pick_corners(world: &mut BddWorld, field: &str, corners: &[Space]) {
    panel::press(world, field, "button");
    for (index, corner) in corners.iter().enumerate() {
        solid_pick::click_space(world, *corner);
        panel::field_holds(world, field, &format!("{}/{}", index + 1, corners.len()));
    }
}

/// A place on a straight edge, and its direction.
pub(super) fn straight_edge(world: &BddWorld, key: &str) -> [Space; 2] {
    let places = solid_pick::edge_places(world, 0, key);
    let along = minus(places[places.len() - 1], places[0]);
    let off = cross(minus(places[1], places[0]), along);
    assert!(
        dot(off, off).sqrt() < PLACE_TOL,
        "edge {key:?}: expected a straight edge, got the places {places:?}"
    );
    [places[0], unit(along)]
}

/// The center of a circular edge, and the direction normal to its circle.
pub(super) fn circle(world: &BddWorld, key: &str) -> [Space; 2] {
    let places = solid_pick::edge_places(world, 0, key);
    let (u, v) = (minus(places[1], places[0]), minus(places[2], places[0]));
    let normal = cross(u, v);
    let (from_v, from_u) = (cross(v, normal), cross(normal, u));
    let scale = 2.0 * dot(normal, normal);
    let center = std::array::from_fn(|i| {
        places[0][i] + (dot(u, u) * from_v[i] + dot(v, v) * from_u[i]) / scale
    });
    [center, unit(normal)]
}

/// The cylindrical face of the first body with `radius` (cm): its key, and its axis.
pub(super) fn cylinder_face(world: &BddWorld, radius: f64) -> (String, [Space; 2]) {
    let client = world.client().expect("wire client");
    let mut seen = Vec::new();
    for face_key in super::ops::face_keys(world, 0) {
        let args = BodyFaceGeometryArgs {
            face_key: face_key.clone(),
            ..Default::default()
        };
        let surface = client.body().face_geometry(&args);
        let surface = surface.expect("body.faceGeometry").surface;
        if surface.kind == "cylinder" && (surface.radius - radius).abs() < PLACE_TOL {
            let axis = [&surface.origin, &surface.axis];
            return (face_key, axis.map(|it| space(it.as_ref(), "cylinder")));
        }
        seen.push((surface.kind, surface.radius));
    }
    panic!("a cylindrical face with the radius {radius} cm: expected one, got {seen:?}")
}

/// Click the row of a work feature; the selection of the model has only this feature.
pub(super) fn select_row(world: &mut BddWorld, name: &str) {
    let row = panel::feature_row(world, name);
    world.click_at(row).expect("click the browser row");
}

/// The model selection is the browser row of the item with `reference`; the browser highlights it.
pub(super) fn row_is_selected(world: &BddWorld, reference: &str) {
    let (_, number) = reference.split_once('/').expect("kind/number");
    selection_is(world, &format!("feature:{number}"));
}

/// The row of the axis is selected, and the view shows the axis in the color of the selection.
pub(super) fn axis_is_highlighted(world: &mut BddWorld, axis: &WorkAxisInfo) {
    row_is_selected(world, &axis.ref_);
    let [hidden, seen] = beside_body(world, axis).map(|at| solid_pick::free_pixel(world, at));
    // The body can hide one end of the axis.
    if !pixel_is_selected(world, hidden) {
        pixel_has_selection_color(world, seen, true);
    }
}

/// The two places on the axis that are immediately outside the first body.
fn beside_body(world: &BddWorld, axis: &WorkAxisInfo) -> [Space; 2] {
    /// The axis is longer than the body by more than this distance (cm).
    const BESIDE: f64 = 0.1;
    let origin = space(axis.origin.as_ref(), "origin of the axis");
    let along = space(axis.direction.as_ref(), "direction of the axis");
    let borders = solid_pick::body_box(world, 0);
    let heights: [f64; 8] = std::array::from_fn(|corner| {
        let place = std::array::from_fn(|i| borders[(corner >> i) & 1][i]);
        dot(minus(place, origin), along)
    });
    let low = heights.iter().copied().fold(f64::INFINITY, f64::min) - BESIDE;
    let high = heights.iter().copied().fold(f64::NEG_INFINITY, f64::max) + BESIDE;
    [low, high].map(|height| std::array::from_fn(|i| origin[i] + along[i] * height))
}

fn selection_is(world: &BddWorld, reference: &str) {
    let client = world.client().expect("wire client");
    let mut last: Option<Vec<String>> = None;
    let found = crate::wait::wait_for(panel::CONTROL_TIME, || {
        let selection = client.model().selection().expect("model.selection");
        last = selection.refs;
        let refs = last.as_deref().unwrap_or_default();
        (refs == [reference]).then_some(())
    });
    assert!(
        found.is_some(),
        "selection: expected {reference:?}, got {last:?}"
    );
}

/// The open panel asks for geometry: its title and the prompt in the status bar.
pub(super) fn asks_for(world: &BddWorld, title: &str, prompt: &str) {
    expect::panel_open(world, &[title], true);
    expect::status(world, &[prompt]);
}
