// SPDX-License-Identifier: GPL-2.0-only
//! The points of a laser scan on a real device.

use super::*;
use crate::{ViewportCloudPoint, ViewportTriangle};

const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

fn view() -> (ViewportRuntime, Viewport) {
    let runtime = ViewportRuntime::new(ViewportOptions {
        validation: !cfg!(target_os = "macos"),
        physical_device: None,
    })
    .expect("viewport runtime");
    let mut view = runtime.open_offscreen([64, 64]).expect("offscreen view");
    let camera = ViewportCamera {
        eye: [0., 0., 10.],
        target: [0.; 3],
        up: [0., 1., 0.],
        scale: 4.,
        near: 1.,
        far: 20.,
        perspective: false,
        ..ViewportCamera::default()
    };
    view.set_camera(camera).expect("camera from above");
    (runtime, view)
}

/// A dense square patch around the middle of the view at height `z`.
fn patch(z: f32, color: [u8; 3]) -> Vec<ViewportCloudPoint> {
    let step = |cell: i32| cell as f32 / 40.;
    let cells = (-40..=40).flat_map(|x| (-40..=40).map(move |y| (x, y)));
    let points = cells.map(|(x, y)| ViewportCloudPoint {
        at: [step(x), step(y), z],
        color,
    });
    points.collect()
}

fn pixel(view: &mut Viewport, at: [usize; 2]) -> [u8; 3] {
    let shot = view.redraw().expect("redraw");
    let start = (at[1] * shot.extent[0] as usize + at[0]) * 4;
    [0, 1, 2].map(|channel| shot.rgba[start + channel])
}

fn is_like(found: [u8; 3], color: [u8; 3]) -> bool {
    found.iter().zip(color).all(|(a, b)| a.abs_diff(b) < 12)
}

#[test]
fn a_scan_shows_its_colors_and_a_face_in_front_hides_it() {
    let (runtime, mut view) = view();
    let empty = pixel(&mut view, [32, 32]);
    assert!(!view.set_point_cloud(&[]).unwrap());
    let middle = [128, 64, 200];
    for color in [RED, BLUE, middle] {
        assert!(view.set_point_cloud(&patch(0., color)).unwrap());
        let found = pixel(&mut view, [32, 32]);
        assert!(is_like(found, color), "{found:?} is not {color:?}");
        assert_eq!(pixel(&mut view, [4, 4]), empty);
    }
    let corners = [[-9., -9., 1.], [9., -9., 1.], [0., 9., 1.]];
    let face = ViewportTriangle {
        positions: corners,
        normals: None,
        color: [0.5, 0.5, 0.5, 1.],
        face_index: None,
    };
    let scene = ViewportScene {
        background: [0.; 3],
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
        triangles: vec![face],
    };
    view.submit(&scene).unwrap();
    assert!(!is_like(pixel(&mut view, [32, 32]), middle));
    view.set_point_cloud(&patch(2., RED)).unwrap();
    assert!(is_like(pixel(&mut view, [32, 32]), RED));
    assert!(view.set_point_cloud(&[]).unwrap());
    assert!(!is_like(pixel(&mut view, [32, 32]), RED));
    let errors = runtime.validation_errors().unwrap_or_default();
    assert!(errors.is_empty(), "Vulkan validation errors: {errors:?}");
}
