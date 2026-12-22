// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests of `mass_system`.
use super::*;

fn point_mass(mass: f64, centroid: [f64; 3]) -> MassItem {
    MassItem {
        mass,
        volume: 0.0,
        area: 0.0,
        centroid,
        inertia: [[0.0; 3]; 3],
    }
}

#[test]
fn two_point_masses_have_the_reduced_mass_inertia_and_one_zero_moment() {
    let items = [point_mass(1.0, [0.0; 3]), point_mass(3.0, [4.0, 0.0, 0.0])];
    let system = compose_mass_system(&items).unwrap().unwrap();
    assert_eq!(system.total.mass, 4.0);
    assert!((system.total.centroid[0] - 3.0).abs() < 1e-12);
    // Reduced mass 3/4 at distance 4 gives 12 across the line and 0 along it.
    assert!((system.total.inertia[1][1] - 12.0).abs() < 1e-12);
    assert!(system.principal_moments[0].abs() < 1e-12);
}

#[test]
fn one_point_mass_is_valid_and_no_mass_is_none() {
    let system = compose_mass_system(&[point_mass(2.0, [1.0, 2.0, 3.0])]);
    assert_eq!(system.unwrap().unwrap().principal_moments, [0.0; 3]);
    let nothing = compose_mass_system(&[point_mass(0.0, [1.0; 3])]);
    assert!(nothing.unwrap().is_none());
}

#[test]
fn placement_turns_the_tensor_and_refuses_a_scale() {
    let mut item = point_mass(1.0, [1.0, 0.0, 0.0]);
    item.inertia = [[1.0, 0.5, 0.0], [0.5, 2.0, 0.0], [0.0, 0.0, 3.0]];
    let quarter_turn = [
        0.0, -1.0, 0.0, 5.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let placed = item.placed(&quarter_turn).unwrap();
    assert_eq!(placed.centroid, [5.0, 1.0, 0.0]);
    let expected = [[2.0, -0.5, 0.0], [-0.5, 1.0, 0.0], [0.0, 0.0, 3.0]];
    assert_eq!(placed.inertia, expected);
    let mut scaled = quarter_turn;
    scaled[10] = 2.0;
    assert!(item.placed(&scaled).unwrap_err().contains("orthonormal"));
}
