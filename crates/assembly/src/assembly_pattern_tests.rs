// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn translation(x: f64, y: f64, z: f64) -> Matrix {
    Matrix {
        cells: [1., 0., 0., x, 0., 1., 0., y, 0., 0., 1., z, 0., 0., 0., 1.],
    }
}

#[test]
fn pattern_names_increment_cleanly() {
    assert_eq!(next_pattern_name(&[]), "Component Pattern 1:1");
    assert_eq!(
        next_pattern_name(&["Component Pattern 1:1"]),
        "Component Pattern 2:1"
    );
}

#[test]
fn rectangular_transform_offsets_along_column_and_row() {
    let seed = translation(10.0, 0.0, 0.0);
    let placed = rectangular_instance_transform(
        &seed,
        AssemblyPatternAxis::X,
        2,
        2.0,
        false,
        Some(AssemblyPatternAxis::Y),
        1,
        3.0,
        false,
    );
    assert!((placed.cells[3] - 14.0).abs() < 1e-9);
    assert!((placed.cells[7] - 3.0).abs() < 1e-9);
    assert!((placed.cells[11]).abs() < 1e-9);
}

#[test]
fn rectangular_count_ignores_row_without_axis() {
    assert_eq!(rectangular_element_count(3, None, 4), 3);
    assert_eq!(
        rectangular_element_count(3, Some(AssemblyPatternAxis::Y), 2),
        6
    );
}

#[test]
fn circular_fitted_and_incremental_transforms() {
    assert!(
        (circular_step_angle_deg(4, 90.0, AssemblyCircularPositioning::Fitted) - 30.0).abs() < 1e-9
    );
    let seed = translation(10.0, 0.0, 0.0);
    let placed = circular_instance_transform(
        &seed,
        AssemblyPatternAxis::Z,
        1,
        4,
        90.0,
        false,
        AssemblyCircularPositioning::Incremental,
        AssemblyCircularOrientation::Rotational,
    );
    assert!(placed.cells[3].abs() < 1e-9);
    assert!((placed.cells[7] - 10.0).abs() < 1e-9);
}
