// SPDX-License-Identifier: GPL-2.0-only
//! Construction planes that must keep their frame, name and visibility through a save and a
//! reopen of the document (#4405).

use super::super::{
    domain_checks::save_close_and_reopen_active_part,
    geometry_probe::{Point3, SAME_POINT_CM, distance},
    menu_studio2::plane_editor::{assert_listed, open_row},
    shared::{ensure_part_doc, list_model_features, rename_feature},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::WORK_PLANE_OFFSET;
use oblikovati_api::wire::{
    CreateSketchArgs, CreateWorkPlaneArgs, RedefineWorkPlaneArgs, ScalarEdit,
    SketchCoordinateFrameArgs, WorkPlaneInfo,
};

/// Origin in cm of the tilted plane, for the position 1 2 3 mm.
const TILTED_ORIGIN: Point3 = [0.1, 0.2, 0.3];

/// The sizes along X and Y of a scaled plane.
const SIZES_CM: [f64; 2] = [0.3, 0.2];

/// Tilt of the plane about its X axis.
const TILT_DEG: f64 = 25.0;

/// X and Y axis of a plane that is tilted by `TILT_DEG` about its X axis.
fn tilted_axes() -> [Point3; 2] {
    let (sin, cos) = TILT_DEG.to_radians().sin_cos();
    [[1.0, 0.0, 0.0], [0.0, cos, sin]]
}

/// The planes that a step made. The list leaves out the planes of the origin.
fn made_planes(world: &BddWorld) -> Vec<WorkPlaneInfo> {
    let client = world.client().expect("wire client");
    let planes = client.work_planes().list().expect("workPlanes.list").planes;
    let made = |plane: &WorkPlaneInfo| !plane.is_origin;
    planes
        .unwrap_or_default()
        .into_iter()
        .filter(made)
        .collect()
}

/// Make a fixed plane at `origin` in cm with the given X and Y axis.
///
/// # Example
/// `create_plane(world, [5.0, 0.0, 0.0], [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], true);`
pub(crate) fn create_plane(
    world: &mut BddWorld,
    origin: Point3,
    [x, y]: [Point3; 2],
    visible: bool,
) {
    ensure_part_doc(world);
    let args = CreateWorkPlaneArgs {
        kind: "fixed-frame".into(),
        origin: Some(origin.to_vec()),
        x_axis: Some(x.to_vec()),
        y_axis: Some(y.to_vec()),
        visible: Some(Box::new(visible)),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let plane = client.work_planes().create(&args);
    let plane = plane.unwrap_or_else(|e| panic!("workPlanes.create({args:?}): {e}"));
    assert!(plane.healthy, "expected a healthy plane, got {plane:?}");
}

/// Make a level plane at `height` cm, and rename its feature.
///
/// # Example
/// `create_named_plane(world, "roof datum", 4.0);`
pub(crate) fn create_named_plane(world: &mut BddWorld, name: &str, height: f64) {
    let level = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    create_plane(world, [0.0, 0.0, height], level, true);
    name_new_plane(world, name);
}

pub(super) fn name_new_plane(world: &mut BddWorld, name: &str) {
    let features = list_model_features(world);
    let id = features.last().expect("the feature of the new plane").id;
    rename_feature(world, id, name);
}

/// Make a visible plane on the XY plane of the origin that can move along its normal.
pub(super) fn create_offset_plane(world: &mut BddWorld, name: &str) {
    let args = CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into(),
        refs: Some(vec!["origin/plane/xy".into()]),
        offset: "0 mm".into(),
        visible: Some(Box::new(true)),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let made = client.work_planes().create(&args);
    made.unwrap_or_else(|e| panic!("workPlanes.create({args:?}): {e}"));
    name_new_plane(world, name);
}

/// Give the only plane of `create_offset_plane` the distance `offset`, such as "1 mm".
pub(super) fn move_offset_plane(world: &BddWorld, offset: &str) {
    let args = RedefineWorkPlaneArgs {
        index: only_plane(world).index,
        scalars: Some(vec![ScalarEdit {
            index: 0,
            value: offset.into(),
        }]),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let moved = client.work_planes().redefine(&args);
    let moved = moved.unwrap_or_else(|e| panic!("workPlanes.redefine({args:?}): {e}"));
    assert!(moved.plane.healthy, "expected a healthy plane: {moved:?}");
}

fn assert_plane_at(world: &BddWorld, name: &str, height: f64) {
    let planes = made_planes(world);
    let plane = planes.iter().find(|plane| plane.name == name);
    let plane = plane.unwrap_or_else(|| panic!("expected a plane {name:?}, got {planes:?}"));
    let origin = triple(plane.origin.as_deref());
    assert!(
        distance(origin, [0.0, 0.0, height]) <= SAME_POINT_CM,
        "{name:?}: expected the height {height} cm, got {plane:?}"
    );
}

fn triple(value: Option<&[f64]>) -> Point3 {
    let value = value.unwrap_or_default();
    <[f64; 3]>::try_from(value).unwrap_or_else(|_| panic!("{value:?}: expected 3 coordinates"))
}

fn only_plane(world: &BddWorld) -> WorkPlaneInfo {
    let mut planes = made_planes(world);
    assert_eq!(planes.len(), 1, "expected one plane, got {planes:?}");
    planes.remove(0)
}

/// X and Y axis that a new sketch on `plane` gets. The list of planes shows only the normal,
/// thus it does not show a turn about the normal.
fn sketch_axes_on(world: &BddWorld, plane: &WorkPlaneInfo) -> [Point3; 2] {
    let args = CreateSketchArgs {
        plane: plane.ref_.clone(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let sketches = client.sketch();
    let made = sketches.create(&args);
    let sketch_index = made
        .unwrap_or_else(|e| panic!("sketch.create({args:?}): {e}"))
        .sketch_index;
    let frame = sketches.coordinate_frame(&SketchCoordinateFrameArgs { sketch_index });
    let frame = frame.unwrap_or_else(|e| panic!("sketch.coordinateFrame({sketch_index}): {e}"));
    [frame.x_axis, frame.y_axis].map(|axis| triple(axis.as_deref()))
}

#[given("a construction plane with origin 1 2 3 that is tilted about its X axis")]
fn given_tilted_plane(world: &mut BddWorld) {
    create_plane(world, TILTED_ORIGIN, tilted_axes(), true);
}

#[then("the plane has origin 1 2 3 and the same X, Y and Z axes")]
fn then_plane_frame_is_kept(world: &mut BddWorld) {
    let plane = only_plane(world);
    let [x, y] = tilted_axes();
    let normal = [0.0, -y[2], y[1]];
    let [read_x, read_y] = sketch_axes_on(world, &plane);
    let origin = triple(plane.origin.as_deref());
    let read = [origin, triple(plane.normal.as_deref()), read_x, read_y];
    for (read, wanted) in read.into_iter().zip([TILTED_ORIGIN, normal, x, y]) {
        assert!(
            distance(read, wanted) <= SAME_POINT_CM,
            "expected {wanted:?}, got {read:?} in {plane:?}"
        );
    }
}

#[given("a construction plane")]
fn given_construction_plane(world: &mut BddWorld) {
    given_tilted_plane(world);
}

/// The sizes are in mm, as the places of the other steps.
#[when("I scale it to 3 along its X axis and 2 along its Y axis, save the document and reopen it")]
fn when_scale_plane_and_reopen(world: &mut BddWorld) {
    let [x, y] = tilted_axes();
    let corner = |sign: f64| {
        let at = |i: usize| {
            TILTED_ORIGIN[i] + sign * (0.5 * SIZES_CM[0] * x[i] + 0.5 * SIZES_CM[1] * y[i])
        };
        Some((0..3).map(at).collect())
    };
    let args = RedefineWorkPlaneArgs {
        index: only_plane(world).index,
        size: Some(vec![corner(-1.0), corner(1.0)]),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let scaled = client.work_planes().redefine(&args);
    scaled.unwrap_or_else(|e| panic!("workPlanes.redefine({args:?}): {e}"));
    save_close_and_reopen_active_part(world);
}

#[then("the plane is drawn 3 along its X axis and 2 along its Y axis")]
fn then_plane_keeps_sizes(world: &mut BddWorld) {
    let plane = only_plane(world);
    let size = plane.size.as_deref().expect("the corners of the plane");
    let [low, high] = [0, 1].map(|end| triple(size[end].as_deref()));
    for (axis, wanted) in tilted_axes().into_iter().zip(SIZES_CM) {
        let side: f64 = (0..3).map(|i| (high[i] - low[i]) * axis[i]).sum();
        assert!(
            (side - wanted).abs() <= SAME_POINT_CM,
            "{wanted} cm: {plane:?}"
        );
    }
}

#[then("its origin and axes are unchanged by the scaling")]
fn then_scaled_plane_keeps_frame(world: &mut BddWorld) {
    then_plane_frame_is_kept(world);
}

#[given("a construction plane renamed to \"seat datum\"")]
fn given_plane_renamed(world: &mut BddWorld) {
    create_named_plane(world, "seat datum", 2.0);
}

#[then("the plane is named \"seat datum\"")]
fn then_plane_keeps_its_name(world: &mut BddWorld) {
    assert_plane_at(world, "seat datum", 2.0);
}

#[given("two construction planes renamed to \"seat datum\" and \"roof datum\"")]
fn given_two_planes_renamed(world: &mut BddWorld) {
    create_named_plane(world, "seat datum", 2.0);
    create_named_plane(world, "roof datum", 9.0);
}

#[then("the editor lists the planes \"seat datum\" and \"roof datum\"")]
fn then_both_planes_are_listed(world: &mut BddWorld) {
    assert_plane_at(world, "seat datum", 2.0);
    assert_plane_at(world, "roof datum", 9.0);
    open_row(world, "roof datum");
    assert_listed(world, "seat datum");
}

#[given("a construction plane with Visible off")]
fn given_hidden_plane(world: &mut BddWorld) {
    let level = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    create_plane(world, [0.0, 0.0, 2.0], level, false);
}

#[then("the plane is listed with Visible off and is not drawn")]
fn then_plane_stays_hidden(world: &mut BddWorld) {
    let plane = only_plane(world);
    assert!(!plane.visible, "expected a hidden plane, got {plane:?}");
    open_row(world, &plane.name);
    crate::steps::expect::widget_checked(world, &["Visible"], false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tilted_axes_are_square_and_of_unit_length() {
        let [x, y] = tilted_axes();
        let lengths = [x, y].map(|axis| distance(axis, [0.0; 3]));
        assert!(lengths.iter().all(|length| (length - 1.0).abs() < 1e-12));
        assert!((x[0] * y[0] + x[1] * y[1] + x[2] * y[2]).abs() < 1e-12);
    }

    #[test]
    #[should_panic(expected = "expected 3 coordinates")]
    fn a_missing_origin_is_refused() {
        triple(None);
    }
}
