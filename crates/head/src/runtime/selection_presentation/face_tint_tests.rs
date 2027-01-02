// SPDX-License-Identifier: GPL-2.0-only
//! The color of a selected face in the scene (#4429).

use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, click_at, frame, runtime_over_box};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};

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

/// The edges of the face had the color, but its surface did not (#4430).
#[test]
fn a_face_in_a_3d_sketch_panel_has_the_color_until_the_pick_or_the_panel_goes() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let own = rt.current_scene.triangles.clone();
    rt.start_command("Sketch3D.IntersectionCurve").unwrap();
    frame(&mut rt);
    click_at(&mut rt, [1.0, 0.5]);
    frame(&mut rt);
    assert!(!rt.frame.outlines.tint.colored.is_empty());
    change(&mut rt, "firstSet", PanelValue::Selection(Vec::new()));
    frame(&mut rt);
    assert_eq!(rt.current_scene.triangles, own, "the pick is gone");

    click_at(&mut rt, [1.0, 0.5]);
    frame(&mut rt);
    assert_ne!(rt.current_scene.triangles, own);
    let cancel = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Cancel);
    rt.handle_gui_event(&cancel);
    frame(&mut rt);
    assert_eq!(rt.current_scene.triangles, own, "the panel is closed");
}
