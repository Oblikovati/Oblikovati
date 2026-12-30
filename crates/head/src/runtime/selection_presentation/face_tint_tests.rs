// SPDX-License-Identifier: GPL-2.0-only
//! The color of a selected face in the scene (#4429).

use super::*;

const TEAL: [f32; 4] = [0.2, 0.9, 0.8, 1.0];
const GREY: [f32; 4] = [0.6, 0.6, 0.6, 0.5];

fn face(number: usize) -> ViewportTriangle {
    ViewportTriangle {
        positions: [[0.0; 3]; 3],
        normals: None,
        color: GREY,
        face_index: Some(number),
    }
}

#[test]
fn only_the_selected_faces_change_and_their_transparency_stays() {
    let mut tint = FaceTint {
        key: TintKey {
            color: Some(TEAL),
            ..TintKey::default()
        },
        numbers: [1].into(),
        colored: Vec::new(),
    };
    let mut scene = vec![face(0), face(1)];
    tint.apply(&mut scene);
    assert_eq!(scene[0].color, GREY);
    let [red, green, _, alpha] = scene[1].color;
    assert!(red < GREY[0] && green > GREY[1]);
    assert_eq!(alpha.to_bits(), GREY[3].to_bits());
    tint.restore(&mut scene);
    assert_eq!(scene[1].color, GREY);
}

/// The scene can be a new one between two selections. Its colors are right already.
#[test]
fn a_new_scene_keeps_its_own_colors() {
    let mut tint = FaceTint {
        key: TintKey {
            color: Some(TEAL),
            ..TintKey::default()
        },
        numbers: [0].into(),
        colored: Vec::new(),
    };
    tint.apply(&mut [face(0)]);
    let mut scene = [face(0)];
    scene[0].color = [1.0, 0.0, 0.0, 1.0];
    tint.restore(&mut scene);
    assert_eq!(scene[0].color, [1.0, 0.0, 0.0, 1.0]);
}
