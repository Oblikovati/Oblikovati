// SPDX-License-Identifier: GPL-2.0-only
//! The crown of a chamfer between two square planes (#4405).
use super::{CrownMode, FilletCrown};
use crate::{
    surfacing::{
        fillets_blends::{SurfaceFilletMode, SurfaceFilletSpec},
        primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    },
    vec3,
};

/// A chamfer whose contact lines are 1 cm from the intersection, thus its width is the root of 2.
fn chamfer(mode: CrownMode, value: f64) -> Result<NurbsSurfacePatch, String> {
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let floor = primitive_plane([0.0; 3], x, y, 10.0, 6.0).expect("a floor");
    let wall = primitive_plane([0.0; 3], z, x, 6.0, 10.0).expect("a wall");
    let mut spec = SurfaceFilletSpec::between([floor, wall], 1.0);
    spec.mode = SurfaceFilletMode::G0Chamfer;
    spec.crown = FilletCrown { mode, value };
    spec.build()
}

/// The height of the middle of the section above the line between the contact lines, in cm.
fn height(fillet: &NurbsSurfacePatch) -> f64 {
    let [start, middle, end] = [0.0, 0.5, 1.0].map(|v| fillet.eval(0.5, v));
    let straight = vec3::scale(vec3::add(start, end), 0.5);
    let corner = [straight[0], 0.0, 0.0];
    let rise = vec3::sub(middle, straight);
    vec3::norm(rise) * vec3::dot(rise, vec3::sub(corner, straight)).signum()
}

#[test]
fn a_crown_has_the_height_of_its_mode() {
    let width = std::f64::consts::SQRT_2;
    let cases = [
        (CrownMode::Proportional, 0.1, 0.1 * width),
        (CrownMode::Absolute, 0.1, 0.1),
        (CrownMode::Absolute, -0.2, -0.2),
    ];
    for (mode, value, expected) in cases {
        let found = height(&chamfer(mode, value).expect("a chamfer"));
        assert!((found - expected).abs() < 1e-9, "{mode:?} {value}: {found}");
    }
}

#[test]
fn a_crown_that_cuts_the_surfaces_is_refused() {
    // The tangent section of a right angle has the height of a quarter of the width.
    assert!(chamfer(CrownMode::Proportional, 0.25).is_ok());
    let refused = chamfer(CrownMode::Proportional, 0.3).unwrap_err();
    assert!(refused.contains("0.3536"), "{refused}");
}

#[test]
fn a_crown_without_a_value_keeps_the_straight_section() {
    let flat = chamfer(CrownMode::Absolute, 0.0).expect("a chamfer");
    assert_eq!((flat.v_degree, height(&flat).abs() < 1e-12), (1, true));
}
