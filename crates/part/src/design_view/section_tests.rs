// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn plane_spec_validates_offsets_flips_and_rotates() {
    let plane = SectionPlaneSpec::from_origin_normal([0.0, 0.0, 0.8], [0.0, 0.0, 1.0]).unwrap();
    let moved = plane.offset(-0.5);
    assert!((moved.origin[2] - 0.3).abs() < 1e-9);
    let flipped = plane.flipped();
    assert!((flipped.normal[2] + 1.0).abs() < 1e-9);
    let rotated = plane.rotated(std::f64::consts::FRAC_PI_6);
    assert!((rotated.normal[2] - (30.0_f64.to_radians()).cos()).abs() < 1e-9);
    rotated.validate().unwrap();
}

#[test]
fn each_added_plane_keeps_its_three_directions_apart() {
    let (origin, normal, along) = ([1.0, 2.0, 3.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let section = PartDesignViewSection::new(SectionViewMode::Half);
    let section = section.with_plane(origin, normal, along);
    let expected = SectionPlaneSpec {
        origin,
        normal,
        u_axis: along,
    };
    assert_eq!(section.planes, [expected]);
    section.validate().unwrap();
}

#[test]
fn section_validates_plane_count() {
    let p = SectionPlaneSpec::from_origin_normal([0.0; 3], [0.0, 0.0, 1.0]).unwrap();
    let half = PartDesignViewSection {
        mode: SectionViewMode::Half,
        planes: vec![p],
    };
    assert!(half.validate().is_ok());
    let bad_quarter = PartDesignViewSection {
        mode: SectionViewMode::Quarter,
        planes: vec![p],
    };
    assert!(bad_quarter.validate().is_err());
}
