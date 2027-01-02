// SPDX-License-Identifier: GPL-2.0-only
//! Borders of a cage that continue a surface (#4405).
use super::*;

/// A sheet of 4 x 4 faces with a side of 4 cm, and its rows from X = 2 to the inside.
fn sheet() -> (SubdCage, [Vec<usize>; 3]) {
    let cage = SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap();
    let row = |x: f64| {
        let mut row: Vec<usize> = (0..25).filter(|at| cage.vertices[*at][0] == x).collect();
        row.sort_by(|a, b| cage.vertices[*a][1].total_cmp(&cage.vertices[*b][1]));
        row
    };
    let rows = [2.0, 1.0, 0.0].map(row);
    (cage, rows)
}

/// A surface from X = 2.2 to 5.2, with Z = slope x + bend x^2 / 2 from its first side and a twist
/// along Y.
fn patch(slope: f64, bend: f64, twist: f64) -> NurbsSurfacePatch {
    let height = [0.0, 1.5 * slope, 3.0 * slope + 4.5 * bend];
    let column = |step: usize| {
        let x = 2.2 + 1.5 * step as f64;
        [-3.0, 3.0]
            .map(|y| [x, y, 0.3 + height[step] + twist * y * step as f64])
            .to_vec()
    };
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let grid = (0..3).map(column).collect();
    NurbsSurfacePatch::new(2, 1, knots, vec![0.0, 0.0, 1.0, 1.0], grid, None).unwrap()
}

const CURVATURE: SurfaceAlignment = SurfaceAlignment {
    part: AlignedPart::ControlCage,
    projection: SurfaceProjection::Closest,
    contact: SurfaceContact::Curvature,
};

fn row_of(cage: &SubdCage, row: &[usize]) -> Vec<Point> {
    row.iter().map(|at| cage.vertices[*at]).collect()
}

#[test]
fn the_first_row_is_in_the_tangent_plane() {
    let (sheet, [border, first, second]) = sheet();
    let tangent = SurfaceAlignment {
        contact: SurfaceContact::Tangent,
        ..CURVATURE
    };
    let made = sheet
        .aligned_to_surface(&border, &patch(0.5, 0.2, 0.0), tangent)
        .unwrap();
    let rows = [&border, &first].map(|row| row_of(&made, row));
    for (on, next) in rows[0].iter().zip(&rows[1]) {
        assert!(
            (on[0] - 2.2).abs() < 1e-6 && (on[2] - 0.3).abs() < 1e-6,
            "{on:?}"
        );
        let step = vec3::sub(*next, *on);
        assert!((step[2] / step[0] - 0.5).abs() < 1e-6, "{step:?}");
        assert!(
            (vec3::norm(step) - 1.0).abs() < 1e-6,
            "as long as an edge of the border"
        );
    }
    assert_eq!(
        row_of(&made, &second),
        row_of(&sheet, &second),
        "this row stays"
    );
}

/// The smooth surface has its second derivative r0 - 2 r1 + r2 at the first row, with the speed
/// (r2 - r0) / 2.
#[test]
fn the_second_row_gives_the_curvature_of_the_target() {
    let (sheet, [border, first, second]) = sheet();
    let (slope, bend): (f64, f64) = (0.5, 0.2);
    let made = sheet
        .aligned_to_surface(&border, &patch(slope, bend, 0.0), CURVATURE)
        .unwrap();
    let rows = [&border, &first, &second].map(|row| row_of(&made, row)[2]);
    let speed = vec3::scale(vec3::sub(rows[2], rows[0]), 0.5);
    let bent = vec3::add(vec3::sub(rows[0], vec3::scale(rows[1], 2.0)), rows[2]);
    let across = vec3::norm(vec3::cross(speed, bent)) / vec3::norm(speed).powi(3);
    let expected = bend / (1.0 + slope * slope).powf(1.5);
    // The speed has a small part of the bend, which is of the second order.
    assert!(
        (across - expected).abs() < 0.03 * expected,
        "{across} {expected}"
    );
}

/// The surface at a border vertex mixes the steps of its neighbors. On a twisted target the mixed
/// step must be in the tangent plane, and not only the own step.
#[test]
fn the_surface_is_tangent_along_a_twisted_target() {
    let (sheet, [border, first, _]) = sheet();
    let limit = SurfaceAlignment {
        part: AlignedPart::LimitSurface,
        ..CURVATURE
    };
    let target = patch(0.0, 0.0, 0.1);
    let made = sheet.aligned_to_surface(&border, &target, limit).unwrap();
    let [edge, inner] = [&border, &first].map(|row| row_of(&made, row));
    let mixed = |row: &[Point], at: usize| {
        let sides = vec3::add(row[at - 1], row[at + 1]);
        vec3::scale(vec3::add(vec3::scale(row[at], 4.0), sides), 1.0 / 6.0)
    };
    for at in 1..4 {
        let on = mixed(&edge, at);
        let (uv, _, gap) = target.closest_point_uv(on);
        let normal = SurfaceJet::of_patch(&target, uv).normal().unwrap();
        let step = vec3::sub(mixed(&inner, at), on);
        assert!(gap < 1e-5, "{gap}");
        assert!(vec3::dot(step, normal).abs() < 1e-5, "{step:?} {normal:?}");
    }
}

#[test]
fn a_direction_keeps_the_other_coordinates() {
    let (mut sheet, [border, ..]) = sheet();
    for at in &border {
        sheet.vertices[*at][0] = 2.5;
    }
    let up = SurfaceAlignment {
        projection: SurfaceProjection::Z,
        ..CURVATURE
    };
    let made = sheet
        .aligned_to_surface(&border, &patch(0.5, 0.0, 0.0), up)
        .unwrap();
    for at in row_of(&made, &border) {
        assert!(
            (at[0] - 2.5).abs() < 1e-6 && (at[2] - 0.45).abs() < 1e-6,
            "{at:?}"
        );
    }
    let (sheet, _) = self::sheet();
    let missed = sheet.aligned_to_surface(&border, &patch(0.5, 0.0, 0.0), up);
    let reason = missed.unwrap_err().to_string();
    assert!(reason.contains("miss the surface"), "{reason}");
}

#[test]
fn a_row_in_the_inside_and_a_narrow_body_are_refused() {
    let (wide, [_, first, _]) = sheet();
    let target = patch(0.5, 0.2, 0.0);
    let inside = wide
        .aligned_to_surface(&first, &target, CURVATURE)
        .unwrap_err();
    assert!(
        inside.to_string().contains("at least 3 border CVs"),
        "{inside}"
    );
    let narrow = SubdCage::plane_grid(1, 4, 1.0, 4.0).unwrap();
    let side: Vec<usize> = (0..10).filter(|at| narrow.vertices[*at][0] > 0.0).collect();
    let reason = narrow
        .aligned_to_surface(&side, &target, CURVATURE)
        .unwrap_err();
    assert!(reason.to_string().contains("no regular rows"), "{reason}");
}
