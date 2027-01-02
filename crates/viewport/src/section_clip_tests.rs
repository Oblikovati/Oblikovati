// SPDX-License-Identifier: GPL-2.0-only
//! Section clips and the caps that close them.

use super::*;
use std::f32::consts::TAU;

pub(crate) fn unit_box_scene() -> ViewportScene {
    let color = [0.7, 0.7, 0.7, 1.0];
    let v = [
        [-1.0_f32, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    let quads = [
        ([0, 3, 2, 1], [0.0, 0.0, -1.0]),
        ([4, 5, 6, 7], [0.0, 0.0, 1.0]),
        ([0, 1, 5, 4], [0.0, -1.0, 0.0]),
        ([2, 3, 7, 6], [0.0, 1.0, 0.0]),
        ([1, 2, 6, 5], [1.0, 0.0, 0.0]),
        ([3, 0, 4, 7], [-1.0, 0.0, 0.0]),
    ];
    let mut triangles = Vec::new();
    for (q, n) in quads {
        triangles.push(ViewportTriangle {
            positions: [v[q[0]], v[q[1]], v[q[2]]],
            normals: Some([n; 3]),
            color,
            face_index: None,
        });
        triangles.push(ViewportTriangle {
            positions: [v[q[0]], v[q[2]], v[q[3]]],
            normals: Some([n; 3]),
            color,
            face_index: None,
        });
    }
    ViewportScene {
        background: [0.1, 0.1, 0.1],
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
        triangles,
    }
}

#[test]
fn half_quarter_and_three_quarter_clip_and_cap_box() {
    let box_scene = unit_box_scene();
    let px = SectionClipPlane {
        origin: [0.0, 0.0, 0.0],
        normal: [1.0, 0.0, 0.0],
        u_axis: [0.0, 1.0, 0.0],
    };
    let py = SectionClipPlane {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 1.0, 0.0],
        u_axis: [0.0, 0.0, 1.0],
    };
    let half = clip_scene_with_section(&box_scene, SectionClipMode::Half, &[px]).scene;
    let half_caps: Vec<_> = half
        .triangles
        .iter()
        .filter(|t| t.color == SECTION_CAP_COLOR)
        .collect();
    assert!(
        !half_caps.is_empty(),
        "expected cap triangles on half section"
    );
    assert!(
        half.triangles
            .iter()
            .all(|t| t.positions.iter().all(|p| p[0] <= 1e-4))
    );

    let quarter = clip_scene_with_section(&box_scene, SectionClipMode::Quarter, &[px, py]).scene;
    let quarter_caps = quarter
        .triangles
        .iter()
        .filter(|t| t.color == SECTION_CAP_COLOR)
        .count();
    assert!(quarter_caps >= 4, "expected caps on both quarter planes");
    assert!(
        quarter
            .triangles
            .iter()
            .all(|t| t.positions.iter().all(|p| p[0] <= 1e-4 && p[1] <= 1e-4))
    );

    let three_q =
        clip_scene_with_section(&box_scene, SectionClipMode::ThreeQuarter, &[px, py]).scene;
    let three_q_caps = three_q
        .triangles
        .iter()
        .filter(|t| t.color == SECTION_CAP_COLOR)
        .count();
    assert!(
        three_q_caps >= 4,
        "expected caps on both three-quarter planes"
    );
    assert!(three_q.triangles.len() > quarter.triangles.len());
}

#[test]
fn boundary_face_at_zero_offset_produces_visible_cap() {
    let box_scene = unit_box_scene();
    let top = SectionClipPlane {
        origin: [0.0, 0.0, 1.0],
        normal: [0.0, 0.0, 1.0],
        u_axis: [1.0, 0.0, 0.0],
    };
    let clipped = clip_scene_with_section(&box_scene, SectionClipMode::Half, &[top]).scene;
    let caps = clipped
        .triangles
        .iter()
        .filter(|t| t.color == SECTION_CAP_COLOR)
        .count();
    assert!(caps >= 2, "expected cap at boundary face");
}

/// A closed surface of rings that turn around the z axis, with the normals outward.
fn turned(profile: &[[f32; 2]], center: [f32; 2]) -> Vec<ViewportTriangle> {
    const SIDES: usize = 40;
    let point = |[radius, z]: [f32; 2], side: usize| {
        let angle = TAU * (side % SIDES) as f32 / SIDES as f32;
        [
            center[0] + radius * angle.cos(),
            center[1] + radius * angle.sin(),
            z,
        ]
    };
    let facet = |positions| ViewportTriangle {
        positions,
        normals: None,
        color: [0.7, 0.7, 0.7, 1.0],
        face_index: None,
    };
    let mut triangles = Vec::new();
    for (at, low) in profile.iter().enumerate() {
        let high = profile[(at + 1) % profile.len()];
        for side in 0..SIDES {
            let [a, b] = [point(*low, side), point(*low, side + 1)];
            let [c, d] = [point(high, side + 1), point(high, side)];
            triangles.extend([facet([a, b, c]), facet([a, c, d])]);
        }
    }
    triangles
}

fn tube(inner: f32, outer: f32, half: f32, center: [f32; 2]) -> Vec<ViewportTriangle> {
    let profile = [[inner, -half], [outer, -half], [outer, half], [inner, half]];
    turned(&profile, center)
}

/// The area of the regular polygon that the facets of a circle make.
fn round(radius: f64) -> f64 {
    20.0 * radius * radius * (std::f64::consts::TAU / 40.0).sin()
}

fn half_cut(triangles: Vec<ViewportTriangle>, normal: [f64; 3], offset: f64) -> ClippedScene {
    let scene = ViewportScene {
        background: [0.1; 3],
        dotted_faces: Default::default(),
        edge_colors: Default::default(),
        triangles,
    };
    let plane = SectionClipPlane::new(normal.map(|n| n * offset), normal).unwrap();
    clip_scene_with_section(&scene, SectionClipMode::Half, &[plane])
}

pub(crate) fn cap_area(scene: &ViewportScene) -> f64 {
    let caps = scene
        .triangles
        .iter()
        .filter(|t| t.color == SECTION_CAP_COLOR);
    caps.map(|t| {
        let [a, b, c] = t.positions.map(|p| p.map(f64::from));
        vec_len(cross(sub(b, a), sub(c, a))) / 2.0
    })
    .sum()
}

fn assert_cap(cut: &ClippedScene, expected: f64) {
    let area = cap_area(&cut.scene);
    assert!(
        (area - expected).abs() < 1e-4 * expected,
        "{area}, expected {expected}"
    );
    assert!(cut.defects.is_empty(), "{:?}", cut.defects);
}

#[test]
fn a_tube_has_a_ring_across_and_two_strips_along() {
    let body = tube(1.0, 2.0, 3.0, [0.0; 2]);
    assert_cap(
        &half_cut(body.clone(), [0.0, 0.0, 1.0], 0.5),
        round(2.0) - round(1.0),
    );
    assert_cap(&half_cut(body, [0.0, 1.0, 0.0], 0.0), 2.0 * 6.0);
}

/// The solid is a round plate; each bore is a tube wall that turns inward.
#[test]
fn a_plate_with_two_bores_keeps_both_open() {
    let mut body = turned(
        &[[0.0, -1.0], [5.0, -1.0], [5.0, 1.0], [0.0, 1.0]],
        [0.0; 2],
    );
    for x in [-2.0, 2.0] {
        let wall = turned(
            &[[0.0, 1.0], [0.75, 1.0], [0.75, -1.0], [0.0, -1.0]],
            [x, 0.0],
        );
        body.extend(wall);
    }
    assert_cap(
        &half_cut(body, [0.0, 0.0, 1.0], 0.0),
        round(5.0) - 2.0 * round(0.75),
    );
}

#[test]
fn a_body_in_the_cavity_of_a_body_has_its_own_cap() {
    let ball = |radius: f32, half: f32| [[0.0, -half], [radius, 0.0], [0.0, half]];
    let mut bodies = turned(&ball(4.0, 4.0), [0.0; 2]);
    let mut cavity = ball(3.0, 3.0);
    cavity.reverse();
    bodies.extend(turned(&cavity, [0.0; 2]));
    bodies.extend(turned(&ball(1.0, 1.0), [0.5, 0.0]));
    let expected = round(4.0) - round(3.0) + round(1.0);
    assert_cap(&half_cut(bodies, [0.0, 0.0, 1.0], 0.0), expected);
}

#[test]
fn a_surface_body_has_no_cap_and_says_so() {
    let mut open = unit_box_scene().triangles;
    // Without the facets of +x the cut has three sides.
    open.drain(8..10);
    let cut = half_cut(open, [0.0, 0.0, 1.0], 0.0);
    assert!(cap_area(&cut.scene) == 0.0);
    let [defect] = &cut.defects[..] else {
        panic!("expected one defect, got {:?}", cut.defects);
    };
    assert_eq!(defect.code, "section.cap");
    assert!(defect.offending.contains("is open"), "{defect:?}");
}

/// The meshes of two faces can differ a little on their common edge.
#[test]
fn a_small_gap_between_two_face_meshes_does_not_open_the_cap() {
    let mut body = unit_box_scene().triangles;
    for triangle in &mut body[4..6] {
        for point in &mut triangle.positions {
            point[0] *= 1.0 - 2.0e-4;
        }
    }
    let cut = half_cut(body, [0.0, 0.0, 1.0], 0.25);
    assert!(cut.defects.is_empty(), "{:?}", cut.defects);
    assert!((cap_area(&cut.scene) - 4.0).abs() < 1e-2);
}
