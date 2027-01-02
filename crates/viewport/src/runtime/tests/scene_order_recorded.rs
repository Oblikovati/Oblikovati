// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn mixed_body_scene_preserves_color_breaks_and_translucent_draw_order() {
    let (runtime, recorder) = runtime();
    let mut view = runtime.open_offscreen([96, 72]).unwrap();
    let triangles = mixed_triangles();
    view.submit(&ViewportScene {
        background: [0.1, 0.1, 0.1],
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
        triangles: triangles.to_vec(),
    })
    .unwrap();
    view.redraw().unwrap();

    let frames = recorder.state.lock().unwrap();
    let draws = frames.frames.last().unwrap().draws();
    assert_eq!(
        draws
            .iter()
            .map(|draw| draw.indices().len())
            .collect::<Vec<_>>(),
        [6, 3, 3, 3, 3, 3]
    );
    assert_eq!(
        draws
            .iter()
            .map(|draw| draw.is_surface_blended())
            .collect::<Vec<_>>(),
        [false, false, false, true, true, true]
    );
    let actual = draws
        .iter()
        .flat_map(|draw| {
            draw.indices().iter().map(|&index| {
                let vertex = draw.vertices()[index as usize];
                (vertex.position, vertex.color)
            })
        })
        .collect::<Vec<_>>();
    let expected = triangles
        .into_iter()
        .flat_map(|triangle| {
            triangle
                .positions
                .map(|position| (position, triangle.color))
        })
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
}

fn mixed_triangles() -> [ViewportTriangle; 7] {
    let triangle = |x, color| ViewportTriangle {
        positions: [[x, -1., 0.], [x + 0.25, -1., 0.], [x, 1., 0.]],
        normals: None,
        color,
        face_index: None,
    };
    let red = [1., 0., 0., 1.];
    let green = [0., 1., 0., 1.];
    let glass = [0., 0., 1., 0.5];
    [
        triangle(-3., red),
        triangle(-2., red),
        triangle(-1., green),
        triangle(0., red),
        triangle(1., glass),
        triangle(2., glass),
        triangle(3., [1., 0., 1., 0.75]),
    ]
}
