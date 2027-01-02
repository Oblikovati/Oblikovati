// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn scene() -> ViewportScene {
    ViewportScene {
        background: [0.0; 3],
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
        triangles: vec![ViewportTriangle {
            positions: [[0.0, 1.0, 0.0], [2.0, 1.0, 0.0], [0.0, 3.0, 0.0]],
            normals: Some([[0.0, 0.6, 0.8]; 3]),
            color: [1.0; 4],
            face_index: Some(4),
        }],
    }
}

fn across_xz(shown: Shown) -> ViewMirror {
    ViewMirror {
        shown,
        plane: MirrorPlane::Xz,
    }
}

#[test]
fn a_flipped_scene_has_only_the_image_and_keeps_its_front_sides() {
    let flipped = across_xz(Shown::Image).scene(scene());
    let [image] = flipped.triangles.as_slice() else {
        panic!("expected one triangle, got {flipped:?}");
    };
    let corners = [[0.0, -3.0, 0.0], [2.0, -1.0, 0.0], [0.0, -1.0, 0.0]];
    assert_eq!(image.positions, corners);
    assert_eq!(image.normals, Some([[0.0, -0.6, 0.8]; 3]));
    assert_eq!(image.face_index, Some(4));
}

#[test]
fn view_both_keeps_the_model_and_its_image_is_not_a_face() {
    let both = across_xz(Shown::ModelAndImage).scene(scene());
    let faces: Vec<_> = both.triangles.iter().map(|it| it.face_index).collect();
    assert_eq!(faces, [Some(4), None]);
}

#[test]
fn a_click_in_a_flipped_view_goes_to_the_model_that_the_image_shows() {
    let ray = ViewRay {
        origin: [1.0, 2.0, 9.0],
        direction: [0.0, 0.5, -1.0],
    };
    let seen = across_xz(Shown::Image).model_ray(ray);
    assert_eq!(seen.origin, [1.0, -2.0, 9.0]);
    assert_eq!(seen.direction, [0.0, -0.5, -1.0]);
    let usual = across_xz(Shown::ModelAndImage).model_ray(ray);
    assert_eq!(usual.origin, ray.origin);
}
