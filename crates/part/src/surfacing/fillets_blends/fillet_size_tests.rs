// SPDX-License-Identifier: GPL-2.0-only
//! The sizes, the stations, and the curvature sides of a fillet on surfaces that are curved, that
//! make a sharp angle, or that have an uneven parameter (#4405).

use super::super::primary_surfaces::NurbsSurfacePatch;
use super::measured_radius::section_circle;
use super::{
    FilletCurvatureSide, FilletRadiusLaw, FilletSize, SurfaceFilletMode, SurfaceFilletSpec,
    measured_radius_stations,
};

/// A surface along x from 0 to 10 cm. Its parameter is not proportional to x, and `section` has
/// the y and z of its three CVs in the other direction.
fn along_x(section: [[f64; 2]; 3]) -> NurbsSurfacePatch {
    let row = |x: f64| section.iter().map(|[y, z]| [x, *y, *z]).collect();
    let knots = || vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    let cvs = [0.0, 2.0, 10.0].map(row).to_vec();
    NurbsSurfacePatch::new(2, 2, knots(), knots(), cvs, None).unwrap()
}

const WALL: [[f64; 2]; 3] = [[0.0, 0.0], [0.0, 3.0], [0.0, 6.0]];
const FLOOR: [[f64; 2]; 3] = [[0.0, 0.0], [3.0, 0.0], [6.0, 0.0]];
/// z = y² / 12
const CURVED_FLOOR: [[f64; 2]; 3] = [[0.0, 0.0], [3.0, 0.0], [6.0, 3.0]];
/// The wall makes an angle of 60 degrees with the floor.
const SLOPE: [[f64; 2]; 3] = [
    [0.0, 0.0],
    [1.5, 2.598_076_211_353_316],
    [3.0, 5.196_152_422_706_632],
];

fn fillet(floor: [[f64; 2]; 3], wall: [[f64; 2]; 3], radius: f64) -> SurfaceFilletSpec {
    let mut spec = SurfaceFilletSpec::between([along_x(floor), along_x(wall)], radius);
    spec.resolve_normal_orientation(None, None).unwrap();
    spec
}

/// The distances of the two contact lines from the edge at y = z = 0.
fn contact_distances(spec: &SurfaceFilletSpec) -> [f64; 2] {
    let made = spec.build().unwrap();
    [0.0, 1.0].map(|v| {
        let at = made.eval(0.5, v);
        at[1].hypot(at[2])
    })
}

#[test]
fn a_station_is_at_its_part_of_the_length_and_not_of_the_parameter() {
    let mut spec = fillet(FLOOR, WALL, 1.0);
    let law = vec![(0.0, 1.0), (0.25, 0.5), (1.0, 1.0)];
    spec.radius_law = Some(FilletRadiusLaw::MultiStation(law.clone()));
    let measured = measured_radius_stations(&spec).unwrap();
    for ((position, radius), (at, expected)) in measured.iter().zip(&law) {
        assert_eq!(position, at);
        assert!((radius - expected).abs() < 1e-4, "{measured:?}");
    }
    // A quarter of the length is x = 2.5 cm; a quarter of the parameter is x = 1.375 cm.
    let made = spec.build().unwrap();
    let from_station = |u: &f64| (made.eval(*u, 0.0)[0] - 2.5).abs();
    let places = (0..=4000).map(|i| f64::from(i) / 4000.0);
    let u = places.min_by(|a, b| from_station(a).total_cmp(&from_station(b)));
    let (_, radius) = section_circle(&made, u.unwrap()).unwrap();
    assert!((radius - 0.5).abs() < 1e-3, "{radius} cm at x = 2.5 cm");
}

#[test]
fn a_contact_width_is_the_distance_from_the_edge_at_each_angle() {
    for (wall, radius) in [(WALL, 1.0), (SLOPE, 1.0 / 3.0_f64.sqrt())] {
        let mut spec = fillet(FLOOR, wall, 1.0);
        spec.size = FilletSize::ContactWidth;
        for distance in contact_distances(&spec) {
            assert!((distance - 1.0).abs() < 1e-6, "{distance}");
        }
        let measured = measured_radius_stations(&spec).unwrap();
        assert!((measured[0].1 - radius).abs() < 1e-6, "{measured:?}");
    }
}

/// On a curved floor the place where the tangents meet is not on the edge.
#[test]
fn a_contact_width_uses_the_edge_and_a_tangent_length_the_tangents() {
    let mut spec = fillet(CURVED_FLOOR, WALL, 1.0);
    spec.size = FilletSize::ContactWidth;
    let mean = |spec: &SurfaceFilletSpec| contact_distances(spec).iter().sum::<f64>() / 2.0;
    assert!((mean(&spec) - 1.0).abs() < 1e-6, "{}", mean(&spec));
    spec.size = FilletSize::TangentLength;
    assert!((mean(&spec) - 1.0).abs() > 1e-3, "{}", mean(&spec));
}

/// The curvature of the section at the floor, from three near points.
fn curvature_at_floor(side: FilletCurvatureSide) -> f64 {
    let mut spec = fillet(CURVED_FLOOR, WALL, 1.0);
    (spec.mode, spec.curvature_side) = (SurfaceFilletMode::G2Curvature, side);
    let made = spec.build().unwrap();
    let [a, b, c] = [0.0, 1e-4, 2e-4].map(|v| made.eval(0.5, v));
    let [ab, bc] = [(a, b), (b, c)].map(|(p, q)| [q[1] - p[1], q[2] - p[2]]);
    let turn = (ab[0] * bc[1] - ab[1] * bc[0]).atan2(ab[0] * bc[0] + ab[1] * bc[1]);
    2.0 * turn.abs() / (ab[0].hypot(ab[1]) + bc[0].hypot(bc[1]))
}

#[test]
fn only_the_selected_side_gets_the_curvature_of_its_surface() {
    let both = curvature_at_floor(FilletCurvatureSide::Both);
    let first = curvature_at_floor(FilletCurvatureSide::First);
    let second = curvature_at_floor(FilletCurvatureSide::Second);
    // The curvature of z = y² / 12 is 1/6 at y = 0 and 0.160 at y = 1.
    assert!((0.155..0.165).contains(&both), "{both}");
    assert!((first - both).abs() < 0.02, "{first} and {both}");
    assert!((second - both).abs() > 0.05, "{second} and {both}");
}
