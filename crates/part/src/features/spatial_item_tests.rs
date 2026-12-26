// SPDX-License-Identifier: GPL-2.0-only
//! A click for a 3D sketch tool finds the item and its position (#4308).
use super::test_args_fixture::{Fixture, fixture};
use oblikovati_command_core::SelectorKind as S;

const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

/// The box of the fixture goes from (1, 0) to (2, 1) and is 2 cm high.
fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

fn pick(part: &mut Fixture, kind: S, [x, y]: [f64; 2]) -> Option<(String, [f64; 3])> {
    let evaluated = part.eval.evaluate(&mut part.doc).expect("part");
    let all = [([0.0, f64::INFINITY], false)];
    let line = [[x, y, 10.0], DOWN];
    let picked = evaluated.pick_spatial_item(&part.doc, kind, line, &all, [0.05, 0.0]);
    picked.expect("pick")
}

#[test]
fn a_corner_gives_its_exact_position() {
    let mut part = box_part();
    let (_, at) = pick(&mut part, S::Vertex, [2.01, 0.99]).expect("corner");
    let wanted = [2.0, 1.0, 2.0];
    assert!(
        at.iter().zip(wanted).all(|(a, b)| (a - b).abs() < 1e-9),
        "{at:?}"
    );
    assert_eq!(pick(&mut part, S::Vertex, [1.5, 0.5]), None);
}

#[test]
fn an_edge_field_takes_edges_and_corners_but_no_face() {
    let mut part = box_part();
    let (edge, _) = pick(&mut part, S::Edge, [1.5, 0.01]).expect("edge");
    assert!(edge.starts_with("edge:"), "{edge}");
    let (corner, _) = pick(&mut part, S::Edge, [2.0, 1.0]).expect("corner");
    assert!(corner.contains(','), "{corner}");
    assert_eq!(pick(&mut part, S::Edge, [1.5, 0.5]), None);
}

#[test]
fn an_edge_of_the_model_is_no_curve_of_the_3d_sketch() {
    let mut part = box_part();
    assert_eq!(pick(&mut part, S::SketchEntity, [1.5, 0.0]), None);
}

#[test]
fn the_uv_of_a_click_is_a_position_in_the_face_frame() {
    let mut part = box_part();
    let evaluated = part.eval.evaluate(&mut part.doc).expect("part");
    let all = [([0.0, f64::INFINITY], false)];
    let sides = [
        ([[1.3, 0.8, 10.0], DOWN], [0.0, 0.0, 1.0]),
        ([[1.3, 0.8, -10.0], [0.0, 0.0, 1.0]], DOWN),
        ([[10.0, 0.2, 0.7], [-1.0, 0.0, 0.0]], [1.0, 0.0, 0.0]),
    ];
    for (line, outward) in sides {
        let hit = evaluated.pick_surface(&part.doc, line, &all).unwrap();
        let hit = hit.expect("face");
        let key: Vec<u8> = (0..hit.face_key.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&hit.face_key[i..i + 2], 16).unwrap())
            .collect();
        let [origin, u, v, normal] = evaluated.planar_face_frame(&key).expect("plane");
        let at = |i: usize| hit.uv[0].mul_add(u[i], hit.uv[1].mul_add(v[i], origin[i]));
        for i in 0..3 {
            assert!((at(i) - hit.point[i]).abs() < 1e-9, "{hit:?}");
            assert!((normal[i] - outward[i]).abs() < 1e-9, "{normal:?}");
        }
    }
}
