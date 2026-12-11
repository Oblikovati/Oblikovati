// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn sample_triangle(coordinate: f64) -> [[f64; 3]; 3] {
    [[coordinate, 1., 2.], [3., 4., 5.], [6., 7., 8.]]
}

#[test]
fn conversion_preserves_face_triangle_order_and_coordinates() {
    let scene = ViewportScene::from_shaded_triangles(
        [0., 0., 1.],
        [(sample_triangle(0.5), None, [0., 1., 0., 1.], Some(0))],
    )
    .unwrap();
    assert_eq!(scene.triangles.len(), 1);
    assert_eq!(
        scene.triangles[0].positions,
        [[0.5, 1., 2.], [3., 4., 5.], [6., 7., 8.]]
    );
    assert_eq!(scene.triangles[0].color, [0., 1., 0., 1.]);
    assert_eq!(scene.background, [0., 0., 1.]);
}

#[test]
fn invalid_coordinates_or_display_channels_are_declined() {
    for coordinate in [f64::MAX, f64::NAN, f64::INFINITY] {
        assert!(
            ViewportScene::from_shaded_triangles(
                [0.; 3],
                [(sample_triangle(coordinate), None, [1.; 4], Some(0))],
            )
            .unwrap_err()
            .contains("representable as finite display floats")
        );
    }
    assert!(
        ViewportScene::from_shaded_triangles(
            [-1.; 3],
            [(sample_triangle(1.), None, [1.; 4], Some(0))],
        )
        .is_err()
    );
    assert!(
        ViewportScene::from_shaded_triangles(
            [0.; 3],
            [(sample_triangle(1.), None, [2.; 4], Some(0))],
        )
        .is_err()
    );
}

#[test]
fn colored_triangles_preserve_each_color_and_refuse_invalid_coordinates() {
    let triangle = [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.]];
    let scene = ViewportScene::from_colored_triangles(
        [0.; 3],
        &[(triangle, [0., 0.8, 0.6, 1.]), (triangle, [1., 0., 0., 1.])],
    )
    .unwrap();
    assert_eq!(scene.triangles[0].color, [0., 0.8, 0.6, 1.]);
    assert_eq!(scene.triangles[1].color, [1., 0., 0., 1.]);
    assert!(
        ViewportScene::from_colored_triangles([0.; 3], &[([[f64::NAN; 3]; 3], [1.; 4])]).is_err()
    );
}
