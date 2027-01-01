// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn the_file_has_the_curves_in_mm_with_y_down() {
    let curve = vec![
        [[0.0, 0.0], [1.0, 2.0], [3.0, 2.0], [4.0, 0.0]],
        [[4.0, 0.0], [5.0, -2.0], [6.0, -2.0], [8.0, 0.0]],
    ];
    let text = svg_text(&[curve]);
    let data = "d=\"M 0.000000 0.000000 C 1.000000 -2.000000 3.000000 -2.000000 4.000000 \
                0.000000 C 5.000000 2.000000";
    assert!(text.contains(data), "{text}");
    assert!(text.contains("width=\"8.176000mm\""), "{text}");
}

#[test]
fn the_directions_follow_the_camera() {
    let camera = CameraState {
        eye: [0.0, 0.0, 10.0],
        target: [0.0; 3],
        up: [0.0, 2.0, 0.0],
        ..Default::default()
    };
    assert_eq!(
        view_directions(&camera),
        Ok([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]])
    );
    let blind = CameraState {
        up: [0.0, 0.0, 1.0],
        ..camera
    };
    assert!(view_directions(&blind).is_err());
}
