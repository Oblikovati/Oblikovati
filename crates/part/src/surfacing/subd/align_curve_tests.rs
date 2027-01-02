// SPDX-License-Identifier: GPL-2.0-only
//! Rows of cage vertices on a curve (#4405).
use super::*;

/// A sheet of 4 x 4 faces with a side of 4 cm, and its row at Y = `y` along X.
fn sheet_and_row(y: f64) -> (SubdCage, Vec<usize>) {
    let cage = SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap();
    let mut row: Vec<usize> = (0..25).filter(|at| cage.vertices[*at][1] == y).collect();
    row.sort_by(|a, b| cage.vertices[*a][0].total_cmp(&cage.vertices[*b][0]));
    (cage, row)
}

/// An arc above the row at Y = 2, longer than it on both sides.
fn arc() -> NurbsCurve3D {
    let points = vec![[-3.0, 2.5, 0.0], [0.0, 2.5, 3.0], [3.0, 2.5, 0.0]];
    NurbsCurve3D::from_cvs(2, points, None).unwrap()
}

const CLOSEST: CurveAlignment = CurveAlignment {
    part: AlignedPart::ControlCage,
    projection: CurveProjection::Closest,
    distribution: CurveDistribution::Parameter,
    range: [0.0, 1.0],
};

fn distance_to(curve: &NurbsCurve3D, at: Point) -> f64 {
    vec3::dist(curve.eval(closest_param_on_curve_norm(curve, at)), at)
}

#[test]
fn each_vertex_goes_to_its_nearest_point() {
    let (sheet, row) = sheet_and_row(2.0);
    let made = sheet.aligned_to_curve(&row, &arc(), CLOSEST).unwrap();
    for (vertex, (before, after)) in sheet.vertices.iter().zip(&made.vertices).enumerate() {
        match row.contains(&vertex) {
            true => {
                let moved = vec3::dist(*before, *after);
                assert!((moved - distance_to(&arc(), *before)).abs() < 1e-6);
            }
            false => assert_eq!(before, after),
        }
    }
}

/// The limit point of a border is (previous + 4 own + next) / 6, and the corner is the vertex.
#[test]
fn the_surface_goes_through_the_points_of_the_curve() {
    let (sheet, row) = sheet_and_row(2.0);
    let limit = CurveAlignment {
        part: AlignedPart::LimitSurface,
        ..CLOSEST
    };
    let made = sheet.aligned_to_curve(&row, &arc(), limit).unwrap();
    let places: Vec<Point> = row.iter().map(|at| made.vertices[*at]).collect();
    for three in places.windows(3) {
        let sides = vec3::add(three[0], three[2]);
        let sum = vec3::add(vec3::scale(three[1], 4.0), sides);
        assert!(distance_to(&arc(), vec3::scale(sum, 1.0 / 6.0)) < 1e-5);
    }
    assert!(distance_to(&arc(), places[0]) < 1e-5);
}

#[test]
fn a_view_moves_the_ends_along_it_and_spreads_the_others() {
    let (sheet, row) = sheet_and_row(2.0);
    for distribution in [CurveDistribution::Parameter, CurveDistribution::ArcLength] {
        let along = CurveAlignment {
            projection: CurveProjection::Along([0.0, 0.0, 2.0]),
            distribution,
            ..CLOSEST
        };
        let made = sheet.aligned_to_curve(&row, &arc(), along).unwrap();
        let places: Vec<Point> = row.iter().map(|at| made.vertices[*at]).collect();
        assert!((places[0][0] + 2.0).abs() < 1e-6, "{places:?}");
        assert!((places[4][0] - 2.0).abs() < 1e-6);
        let first = arc();
        let params: Vec<f64> = places
            .iter()
            .map(|at| closest_param_on_curve_norm(&first, *at))
            .collect();
        let lengths: Vec<f64> = params
            .windows(2)
            .map(|ends| first.arc_length_between(ends[0], ends[1], 64))
            .collect();
        let is_even = (lengths[0] - lengths[1]).abs() < 1e-3;
        assert_eq!(
            is_even,
            distribution == CurveDistribution::ArcLength,
            "{lengths:?}"
        );
    }
}

/// The normal of a level sheet is Z, thus it gives the same places as a view from above.
#[test]
fn the_normal_of_the_cage_is_a_direction() {
    let (sheet, row) = sheet_and_row(2.0);
    let made = |projection| {
        let alignment = CurveAlignment {
            projection,
            ..CLOSEST
        };
        sheet.aligned_to_curve(&row, &arc(), alignment).unwrap()
    };
    let normal = made(CurveProjection::Normal);
    assert_eq!(normal, made(CurveProjection::Along([0.0, 0.0, 1.0])));
}

/// A ring around a closed curve starts at the first picked vertex and goes around one time.
#[test]
fn a_closed_row_goes_around_a_closed_curve() {
    let (sheet, _) = sheet_and_row(2.0);
    let on_ring = |at: &Point| at[0].abs().max(at[1].abs()) == 1.0;
    let ring: Vec<usize> = (0..25).filter(|at| on_ring(&sheet.vertices[*at])).collect();
    let corners = [
        [-1.5, -1.5],
        [1.5, -1.5],
        [1.5, 1.5],
        [-1.5, 1.5],
        [-1.5, -1.5],
    ];
    let points = corners.map(|[x, y]| [x, y, 1.0]).to_vec();
    let square = NurbsCurve3D::from_cvs(1, points, None).unwrap();
    let down = CurveAlignment {
        projection: CurveProjection::Normal,
        distribution: CurveDistribution::ArcLength,
        ..CLOSEST
    };
    let made = sheet.aligned_to_curve(&ring, &square, down).unwrap();
    let places = ring.iter().map(|at| made.vertices[*at]);
    for (number, at) in places.clone().enumerate() {
        assert!(distance_to(&square, at) < 1e-6);
        let others = places
            .clone()
            .enumerate()
            .filter(|(other, _)| *other != number);
        let nearest = others
            .map(|(_, other)| vec3::dist(other, at))
            .fold(f64::MAX, f64::min);
        assert!(nearest > 1.0, "{nearest}");
    }
}

#[test]
fn a_curve_beside_a_part_of_the_row_is_refused() {
    let (sheet, row) = sheet_and_row(2.0);
    let points = vec![[1.5, 2.5, 0.0], [3.0, 2.5, 0.0]];
    let short = NurbsCurve3D::from_cvs(1, points, None).unwrap();
    let reason = sheet.aligned_to_curve(&row, &short, CLOSEST).unwrap_err();
    assert!(reason.to_string().contains("one nearest point"), "{reason}");
    let reason = sheet
        .aligned_to_curve(&row[..2], &arc(), CLOSEST)
        .unwrap_err();
    assert!(reason.to_string().contains("at least 3 contiguous CVs"));
}
