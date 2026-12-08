// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn three_point_plane_builds_right_handed_frame_and_rejects_collinear() {
    let plane = ConstructionPlaneAid::from_three_points(
        "cplane#1",
        [1.0, 2.0, 3.0],
        [4.0, 2.0, 3.0],
        [1.0, 5.0, 3.0],
    )
    .unwrap();
    assert_eq!(plane.frame.recipe().origin, [1.0, 2.0, 3.0]);
    assert_eq!(plane.frame.recipe().x_axis, [1.0, 0.0, 0.0]);
    assert_eq!(plane.frame.recipe().y_axis, [0.0, 1.0, 0.0]);
    assert_eq!(plane.frame.normal(), [0.0, 0.0, 1.0]);

    let world = plane.local_to_world([2.0, 3.0, 4.0]);
    assert_eq!(world, [3.0, 5.0, 7.0]);
    assert_eq!(plane.world_to_local(world), [2.0, 3.0, 4.0]);

    let err = ConstructionPlaneAid::from_three_points(
        "bad",
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [2.0, 0.0, 0.0],
    )
    .unwrap_err();
    assert!(err.contains("points are collinear"));
}

#[test]
fn registry_activates_toggles_and_resolves_coordinates() {
    let mut reg = ConstructionAidRegistry::default();
    let name = reg.next_plane_name();
    assert_eq!(name, "cplane#1");
    let plane = ConstructionPlaneAid::from_three_points(
        name,
        [10.0, 0.0, 0.0],
        [11.0, 0.0, 0.0],
        [10.0, 1.0, 0.0],
    )
    .unwrap();
    let idx = reg.add_plane(plane);
    // Adding a plane does not activate it (P4).
    assert!(reg.active_plane().is_none());
    assert_eq!(
        reg.resolve_input_point([1.0, 2.0, 0.0], false),
        [1.0, 2.0, 0.0]
    );

    reg.set_active_plane(Some(idx)).unwrap();
    assert_eq!(
        reg.resolve_input_point([1.0, 2.0, 0.0], false),
        [11.0, 2.0, 0.0]
    );
    assert_eq!(
        reg.resolve_input_point([1.0, 2.0, 0.0], true),
        [1.0, 2.0, 0.0]
    );

    assert_eq!(reg.toggle_active_plane(), None);
    assert!(reg.active_plane().is_none());
    assert_eq!(reg.toggle_active_plane(), Some(idx));
    assert_eq!(reg.active_plane().unwrap().name, "cplane#1");
}

#[test]
fn slice_plane_falls_back_to_view_right_on_zero_drag() {
    let plane = ConstructionPlaneAid::from_slice(
        "slice#1",
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 0.0],
        [0.0, 0.0, -1.0],
        [1.0, 0.0, 0.0],
    )
    .unwrap();
    assert_eq!(plane.frame.recipe().x_axis, [1.0, 0.0, 0.0]);
    assert_eq!(plane.mode, ConstructionPlaneMode::Slice);
}

#[test]
fn construction_vector_computes_direction_and_tip() {
    let vec_aid =
        ConstructionVectorAid::from_points("cvec#1", [1.0, 0.0, 0.0], [1.0, 0.0, 5.0]).unwrap();
    assert_eq!(vec_aid.unit_direction(), [0.0, 0.0, 1.0]);
    assert_eq!(vec_aid.length, 5.0);
    assert_eq!(vec_aid.end_point(), [1.0, 0.0, 5.0]);
    assert!(ConstructionVectorAid::from_points("bad", [1.0; 3], [1.0; 3]).is_err());
}
