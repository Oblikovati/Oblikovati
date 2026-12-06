// SPDX-License-Identifier: GPL-2.0-only
use super::super::{skin_surface, vec_dist};
use crate::surfacing::curves::NurbsCurve3D;

fn curved_skinned_patch() -> super::NurbsSurfacePatch {
    let s0 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 0.0, 1.2],
            [4.0, 0.0, 0.8],
            [6.0, 0.0, 0.2],
        ],
        None,
    )
    .expect("section 0");
    let s1 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 2.5, 0.4],
            [2.0, 2.5, 2.1],
            [4.0, 2.5, 1.6],
            [6.0, 2.5, 0.5],
        ],
        None,
    )
    .expect("section 1");
    let s2 = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 5.0, 0.1],
            [2.0, 5.0, 1.4],
            [4.0, 5.0, 1.1],
            [6.0, 5.0, 0.0],
        ],
        None,
    )
    .expect("section 2");
    skin_surface(&[s0, s1, s2]).expect("curved skin")
}

#[test]
fn closest_point_uv_recovers_points_on_curved_skinned_patch() {
    let patch = curved_skinned_patch();
    let test_uvs = [
        (0.0, 0.0),
        (1.0, 1.0),
        (0.0, 0.65),
        (0.42, 0.0),
        (0.23, 0.77),
        (0.5, 0.5),
        (0.83, 0.19),
        (0.95, 0.91),
    ];
    for (u_exp, v_exp) in test_uvs {
        let target = patch.eval(u_exp, v_exp);
        let ([u, v], projected, distance) = patch.closest_point_uv(target);
        assert!(
            (u - u_exp).abs() < 1e-6,
            "u mismatch for ({u_exp}, {v_exp}): got {u}"
        );
        assert!(
            (v - v_exp).abs() < 1e-6,
            "v mismatch for ({u_exp}, {v_exp}): got {v}"
        );
        assert!(
            distance < 1e-6,
            "distance mismatch for ({u_exp}, {v_exp}): got {distance}"
        );
        assert!(
            vec_dist(projected, target) < 1e-6,
            "projected point mismatch for ({u_exp}, {v_exp})"
        );
    }
}

#[test]
fn closest_point_uv_projects_off_surface_point_along_normal() {
    let patch = curved_skinned_patch();
    let (u_exp, v_exp) = (0.37, 0.61);
    let (base_pt, normal) = patch
        .eval_point_and_normal(u_exp, v_exp)
        .expect("non-degenerate point");
    let offset = 0.25;
    let target = [
        base_pt[0] + normal[0] * offset,
        base_pt[1] + normal[1] * offset,
        base_pt[2] + normal[2] * offset,
    ];
    let ([u, v], projected, distance) = patch.closest_point_uv(target);
    assert!(
        (u - u_exp).abs() < 1e-6,
        "off-surface u mismatch: expected {u_exp}, got {u}"
    );
    assert!(
        (v - v_exp).abs() < 1e-6,
        "off-surface v mismatch: expected {v_exp}, got {v}"
    );
    assert!(
        (distance - offset).abs() < 1e-6,
        "off-surface distance mismatch: expected {offset}, got {distance}"
    );
    assert!(vec_dist(projected, base_pt) < 1e-6);
}
