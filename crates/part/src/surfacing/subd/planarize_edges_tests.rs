// SPDX-License-Identifier: GPL-2.0-only
//! Edges on a plane (#4405).
use super::*;

const ROW: [Edge; 4] = [[2, 7], [7, 12], [12, 17], [17, 22]];
const LEVEL: EdgePlane = EdgePlane {
    normal: Some([0.0, 0.0, 2.0]),
    is_adaptive: false,
    locks_ends: false,
};

/// A sheet of 4 x 4 cm whose middle row goes up and down.
fn wavy() -> SubdCage {
    let mut sheet = SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap();
    for (vertex, [y, z]) in [(7, [0.2, 0.5]), (12, [-0.3, -0.5]), (17, [0.1, 0.3])] {
        sheet.vertices[vertex][1] = y;
        sheet.vertices[vertex][2] = z;
    }
    sheet
}

fn row(cage: &SubdCage) -> Vec<[f64; 3]> {
    [2, 7, 12, 17, 22]
        .map(|vertex| cage.vertices[vertex])
        .to_vec()
}

#[test]
fn a_level_plane_goes_through_the_middle() {
    let made = wavy().planarized(&ROW, LEVEL).unwrap();
    assert!(row(&made).iter().all(|at| (at[2] - 0.06).abs() < 1e-12));
    assert_eq!(made.vertices[7][..2], wavy().vertices[7][..2]);
}

#[test]
fn locked_ends_stay_and_all_vertices_are_on_one_plane() {
    for (normal, is_adaptive) in [(None, false), (None, true), (Some([0.0, 0.3, 1.0]), false)] {
        let options = EdgePlane {
            normal,
            is_adaptive,
            locks_ends: true,
        };
        let made = row(&wavy().planarized(&ROW, options).unwrap());
        assert_eq!([made[0], made[4]], [[-2.0, 0.0, 0.0], [2.0, 0.0, 0.0]]);
        let normal = vec3::cross(vec3::sub(made[4], made[0]), vec3::sub(made[1], made[0]));
        assert!(
            made.iter()
                .all(|at| vec3::dot(vec3::sub(*at, made[0]), normal).abs() < 1e-9)
        );
    }
}

#[test]
fn a_plane_across_the_locked_ends_is_refused() {
    let across = EdgePlane {
        normal: Some([1.0, 0.0, 0.0]),
        locks_ends: true,
        ..LEVEL
    };
    let reason = wavy().planarized(&ROW, across).unwrap_err().to_string();
    assert!(reason.contains("expected a different plane"), "{reason}");
    assert!(wavy().planarized(&ROW[..1], LEVEL).is_err());
}
