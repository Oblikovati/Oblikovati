// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn plane_intersection_resolves_origin_planes_and_offset_planes() {
    let xy = SketchPlane::xy();
    let xz = SketchPlane::xz();
    let axis = WorkAxisLine::plane_intersection(xy, xz).unwrap();
    assert!(axis.origin().iter().all(|c| c.abs() < 1e-12));
    assert!((axis.direction()[0].abs() - 1.0).abs() < 1e-12);
    assert!(axis.direction()[1].abs() < 1e-12);
    assert!(axis.direction()[2].abs() < 1e-12);

    let offset_xy = SketchPlane::from_directions(
        [0.0, 0.0, 4.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        Default::default(),
    )
    .unwrap();
    let offset_yz = SketchPlane::from_directions(
        [3.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        Default::default(),
    )
    .unwrap();
    let line = WorkAxisLine::plane_intersection(offset_xy, offset_yz).unwrap();
    assert!((line.origin()[0] - 3.0).abs() < 1e-12);
    assert!((line.origin()[2] - 4.0).abs() < 1e-12);
    assert!((line.direction()[1].abs() - 1.0).abs() < 1e-12);

    assert!(WorkAxisLine::plane_intersection(xy, offset_xy).is_err());
}

#[test]
fn normal_to_plane_and_parallel_to_line_validate_inputs() {
    let normal =
        WorkAxisLine::normal_to_plane_through_point(SketchPlane::xy(), [2.0, -3.0, 5.0]).unwrap();
    assert_eq!(normal.origin(), [2.0, -3.0, 5.0]);
    assert_eq!(normal.direction(), [0.0, 0.0, 1.0]);

    let z_axis = WorkAxisLine::new([0.0; 3], [0.0, 0.0, 1.0]).unwrap();
    let parallel = WorkAxisLine::parallel_to_line_through_point(z_axis, [1.5, -2.0, 4.0]).unwrap();
    assert_eq!(parallel.origin(), [1.5, -2.0, 4.0]);
    assert_eq!(parallel.direction(), [0.0, 0.0, 1.0]);

    let refused = WorkAxisLine::parallel_to_line_through_point(z_axis, [0.0, 0.0, 9.0]);
    let text = refused.expect_err("a point on the axis").to_string();
    assert!(text.contains("not on the selected line"), "{text}");
}
