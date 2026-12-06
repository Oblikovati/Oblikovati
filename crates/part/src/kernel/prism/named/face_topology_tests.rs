// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkmath::gp::{Direction3, Plane3, Point3};

#[test]
fn oriented_surface_frame_refuses_non_boundary_orientations() {
    let plane = Plane3::new(
        Point3::new(3., 4., 5.),
        Direction3::new(1., 0., 0.).unwrap(),
    )
    .unwrap();
    let forward = projected_plane(plane, Orientation::Forward).unwrap();
    let reversed = projected_plane(plane, Orientation::Reversed).unwrap();
    assert_eq!(forward.recipe().origin, [3., 0., 0.]);
    assert_eq!(forward.normal(), [1., 0., 0.]);
    assert_eq!(reversed.normal(), [-1., 0., 0.]);
    for orientation in [Orientation::Internal, Orientation::External] {
        assert!(projected_plane(plane, orientation).is_err());
    }
}
