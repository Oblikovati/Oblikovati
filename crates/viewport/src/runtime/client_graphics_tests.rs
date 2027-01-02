// SPDX-License-Identifier: GPL-2.0-only
//! Client graphics on a real device: colors, layers, and the depth of a coplanar face.

use super::*;
use crate::{
    ViewportCorner, ViewportGraphic, ViewportGraphicShape, ViewportLinePattern, ViewportPointMark,
    ViewportTriangle,
};

const RED: [f32; 4] = [1., 0., 0., 1.];
const GREEN: [f32; 4] = [0., 1., 0., 1.];
const BLUE: [f32; 4] = [0., 0., 1., 1.];

pub(super) fn view() -> (ViewportRuntime, Viewport) {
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

/// A gray square that fills the view at height `z`.
pub(super) fn floor(z: f32) -> ViewportScene {
    let [a, b, c, d] = [[-3., -3., z], [3., -3., z], [3., 3., z], [-3., 3., z]];
    let face = |positions| ViewportTriangle {
        positions,
        normals: None,
        color: [0.5, 0.5, 0.5, 1.],
        face_index: None,
    };
    ViewportScene {
        background: [0.; 3],
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
        triangles: vec![face([a, b, c]), face([a, c, d])],
    }
}

fn corner(at: [f64; 3], color: [f32; 4]) -> ViewportCorner {
    ViewportCorner {
        at,
        normal: None,
        color,
    }
}

/// A square around the origin at `z`, with one color for its left and one for its right side.
fn square(z: f64, [left, right]: [[f32; 4]; 2]) -> ViewportGraphic {
    let [a, d] = [[-1., -1., z], [-1., 1., z]].map(|at| corner(at, left));
    let [b, c] = [[1., -1., z], [1., 1., z]].map(|at| corner(at, right));
    ViewportGraphic {
        shape: ViewportGraphicShape::Triangles(vec![[a, b, c], [a, c, d]]),
        on_top: false,
        priority: 0,
    }
}

/// The strongest channel of the pixel at `at`: 'r', 'g', 'b', or '-' when all are the same.
pub(super) fn hue(view: &mut Viewport, at: [usize; 2]) -> char {
    hue_in(&shot(view), at)
}

fn shot(view: &mut Viewport) -> ViewportCapture {
    view.redraw().expect("redraw")
}

fn hue_in(shot: &ViewportCapture, at: [usize; 2]) -> char {
    let start = (at[1] * shot.extent[0] as usize + at[0]) * 4;
    let pixel = &shot.rgba[start..start + 3];
    let most = *pixel.iter().max().unwrap();
    if pixel.iter().all(|channel| most - channel < 24) {
        return '-';
    }
    let place = pixel.iter().position(|channel| *channel == most).unwrap();
    ['r', 'g', 'b'][place]
}

pub(super) fn assert_clean(runtime: &ViewportRuntime) {
    let errors = runtime.validation_errors().unwrap_or_default();
    assert!(errors.is_empty(), "Vulkan validation errors: {errors:?}");
}

#[test]
fn a_graphic_covers_a_coplanar_face_and_a_face_in_front_covers_the_graphic() {
    let (runtime, mut view) = view();
    view.submit(&floor(0.)).unwrap();
    assert_eq!(hue(&mut view, [32, 32]), '-');
    assert!(
        view.set_client_graphics(vec![square(0., [RED, RED])])
            .unwrap()
    );
    assert_eq!(hue(&mut view, [32, 32]), 'r');
    assert_eq!(hue(&mut view, [4, 4]), '-', "outside of the graphic");
    assert!(
        !view
            .set_client_graphics(vec![square(0., [RED, RED])])
            .unwrap()
    );

    view.set_client_graphics(vec![square(-2., [RED, RED])])
        .unwrap();
    assert_eq!(hue(&mut view, [32, 32]), '-', "the floor is in front");
    let on_top = ViewportGraphic {
        on_top: true,
        ..square(-2., [RED, RED])
    };
    view.set_client_graphics(vec![on_top]).unwrap();
    assert_eq!(hue(&mut view, [32, 32]), 'r');
    view.set_client_graphics(Vec::new()).unwrap();
    assert_eq!(hue(&mut view, [32, 32]), '-');
    assert_clean(&runtime);
}

#[test]
fn each_vertex_has_its_color_and_the_priority_orders_coplanar_graphics() {
    let (runtime, mut view) = view();
    view.set_client_graphics(vec![square(0., [RED, BLUE])])
        .unwrap();
    assert_eq!(hue(&mut view, [18, 32]), 'r');
    assert_eq!(hue(&mut view, [46, 32]), 'b');
    let first = ViewportGraphic {
        priority: 2,
        ..square(0., [GREEN, GREEN])
    };
    let graphics = vec![first, square(0., [RED, RED])];
    view.set_client_graphics(graphics).unwrap();
    assert_eq!(hue(&mut view, [32, 32]), 'g');
    assert_clean(&runtime);
}

#[test]
fn lines_points_and_labels_leave_their_color_in_the_picture() {
    let (runtime, mut view) = view();
    view.submit(&floor(0.)).unwrap();
    let shapes = [
        ViewportGraphicShape::Lines {
            segments: vec![[corner([-1., 0., 0.], GREEN), corner([1., 0., 0.], GREEN)]],
            pattern: ViewportLinePattern::Continuous,
            width: 4.,
        },
        ViewportGraphicShape::Points {
            points: vec![corner([0.; 3], GREEN)],
            mark: ViewportPointMark::Dot,
            size: 6.,
        },
        ViewportGraphicShape::Points {
            points: vec![corner([0.; 3], GREEN), corner([1., 1., 0.], RED)],
            mark: ViewportPointMark::Dot,
            size: 6.,
        },
    ];
    for shape in shapes {
        let graphic = ViewportGraphic {
            shape,
            on_top: false,
            priority: 0,
        };
        view.set_client_graphics(vec![graphic.clone()]).unwrap();
        assert_eq!(hue(&mut view, [32, 32]), 'g', "{graphic:?}");
    }
    let label = ViewportGraphicShape::Label {
        at: corner([-1.5, 0., 0.], GREEN),
        text: "MMMM".into(),
        size: 24.,
        boxed: false,
    };
    let graphic = ViewportGraphic {
        shape: label,
        on_top: true,
        priority: 0,
    };
    view.set_client_graphics(vec![graphic]).unwrap();
    let shot = shot(&mut view);
    let mut pixels = 0..64 * 64;
    let shown = pixels.any(|at| hue_in(&shot, [at % 64, at / 64]) == 'g');
    assert!(shown, "the label is in the picture");
    assert_clean(&runtime);
}
