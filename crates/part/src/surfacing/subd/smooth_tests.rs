// SPDX-License-Identifier: GPL-2.0-only
//! Smoothed vertices of a cage (#4405).
use super::*;

/// A flat sheet of 4 x 4 cm whose middle vertex 12 is 1 cm high and 0.5 cm to the side.
fn sheet_with_a_peak() -> SubdCage {
    let mut sheet = SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap();
    sheet.vertices[12] = [0.5, 0.0, 1.0];
    sheet
}

#[test]
fn a_peak_goes_down_by_the_strength() {
    let made = sheet_with_a_peak()
        .smoothed(&[12, 0], CageSmoothing::Smooth, 0.5)
        .unwrap();
    assert_eq!(made.vertices[12], [0.25, 0.0, 0.5]);
    assert_eq!(made.vertices[0], [-2.0, -2.0, 0.0]);
}

#[test]
fn relax_moves_a_vertex_only_along_the_form() {
    let mut sheet = sheet_with_a_peak();
    sheet.vertices[12] = [0.5, 0.0, 0.0];
    let made = sheet.smoothed(&[12], CageSmoothing::Relax, 1.0).unwrap();
    assert!(vec3::norm(made.vertices[12]) < 1e-12);
    let peak = sheet_with_a_peak();
    let normal = peak.vertex_normals().unwrap()[12];
    let made = peak.smoothed(&[12], CageSmoothing::Relax, 1.0).unwrap();
    let way = vec3::sub(made.vertices[12], peak.vertices[12]);
    assert!(vec3::dot(way, normal).abs() < 1e-12);
}

#[test]
fn a_crease_and_a_border_stay() {
    let mut sheet = sheet_with_a_peak();
    sheet.edge_creases.insert((11, 12), 1.0);
    let reason = sheet
        .smoothed(&[11, 12, 0], CageSmoothing::Smooth, 0.5)
        .unwrap_err();
    assert!(
        reason.to_string().contains("expected one inside"),
        "{reason}"
    );
}

#[test]
fn wrong_values_are_refused() {
    let sheet = sheet_with_a_peak();
    assert!(sheet.smoothed(&[12], CageSmoothing::Smooth, 0.0).is_err());
    assert!(
        sheet
            .smoothed(&[12, 99], CageSmoothing::Smooth, 0.5)
            .is_err()
    );
}
