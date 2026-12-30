// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::martensite_compat::planar_curve::MartensiteSketchConstruction;

#[test]
fn injected_corner_constructor_certifies_fillet_and_chamfer_in_both_orientations() {
    use crate::tests::model_compat::sketch::{SketchCornerConstruction, SketchCornerSize};
    let backend = MartensiteSketchConstruction;
    for sign in [-1.0, 1.0] {
        let points = [[0., 0.], [4., 0.], [0., 5. * sign]];
        let bevel = backend
            .construct_corner(points, SketchCornerSize::Chamfer([1., 2.]), 0.)
            .unwrap();
        assert_eq!(bevel.endpoints, [[1., 0.], [0., 2. * sign]]);
        assert!(bevel.arc.is_none());
        let fillet = backend
            .construct_corner(points, SketchCornerSize::Fillet(1.), 0.)
            .unwrap();
        assert_eq!(fillet.endpoints, [[1., 0.], [0., sign]]);
        assert_eq!(fillet.arc, Some(([1., sign], sign < 0.)));
    }
}
#[test]
fn injected_corner_constructor_refuses_degenerate_and_unrepresentable_inputs() {
    use crate::tests::model_compat::sketch::{SketchCornerConstruction, SketchCornerSize};
    let backend = MartensiteSketchConstruction;
    let points = [[0., 0.], [4., 0.], [0., 5.]];
    for size in [
        SketchCornerSize::Fillet(0.),
        SketchCornerSize::Fillet(5.),
        SketchCornerSize::Chamfer([1., 0.]),
        SketchCornerSize::Chamfer([f64::NAN, 1.]),
    ] {
        assert!(backend.construct_corner(points, size, 0.).is_err());
    }
    assert!(
        backend
            .construct_corner(
                [[0., 0.], [1., 0.], [2., 0.]],
                SketchCornerSize::Fillet(1.),
                0.
            )
            .is_err()
    );
    assert!(
        backend
            .construct_corner(points, SketchCornerSize::Fillet(1.), f64::NAN)
            .is_err()
    );
}

/// The sides then become longer, as in chamfer-12. A fillet of this size has no contact (#4430).
#[test]
fn a_chamfer_can_be_as_long_as_its_side_or_longer() {
    use crate::tests::model_compat::sketch::{SketchCornerConstruction, SketchCornerSize};
    let points = [[0., 0.], [4., 0.], [0., 5.]];
    let size = SketchCornerSize::Chamfer([6., 5.]);
    let seed = MartensiteSketchConstruction
        .construct_corner(points, size, 0.)
        .unwrap();
    assert_eq!(seed.endpoints, [[6., 0.], [0., 5.]]);
    assert!(seed.arc.is_none());
}

#[test]
fn oblique_corner_seed_checks_tangent_geometry_and_rejects_lost_precision() {
    use crate::tests::model_compat::sketch::{SketchCornerConstruction, SketchCornerSize};
    let backend = MartensiteSketchConstruction;
    let points = [[0., 0.], [5., 0.], [3., 4.]];
    let seed = backend
        .construct_corner(points, SketchCornerSize::Fillet(1.), 1e-12)
        .unwrap();
    let (center, _) = seed.arc.unwrap();
    for endpoint in seed.endpoints {
        assert!(((endpoint[0] - center[0]).hypot(endpoint[1] - center[1]) - 1.).abs() < 1e-12);
    }
    let distant = [[1e16, 1e16], [1e16 + 10., 1e16], [1e16, 1e16 + 10.]];
    assert!(
        backend
            .construct_corner(distant, SketchCornerSize::Fillet(1.), 0.)
            .is_err()
    );
}

#[test]
fn distance_angle_chamfer_computes_second_setback_for_right_and_oblique_corners() {
    use crate::tests::model_compat::sketch::{SketchCornerConstruction, SketchCornerSize};
    let backend = MartensiteSketchConstruction;
    let right = [[0., 0.], [5., 0.], [0., 5.]];
    let deg30 = std::f64::consts::FRAC_PI_6;
    let seed = backend
        .construct_corner(
            right,
            SketchCornerSize::ChamferDistanceAngle {
                distance: 1.5,
                angle: deg30,
            },
            1e-12,
        )
        .unwrap();
    assert!((seed.endpoints[0][0] - 1.5).abs() < 1e-12);
    assert!((seed.endpoints[1][1] - 1.5 * deg30.tan()).abs() < 1e-12);
    // 60-degree corner with 60-degree chamfer angle forms an equilateral triangle (d2 == d1).
    let deg60 = std::f64::consts::FRAC_PI_3;
    let oblique = [[0., 0.], [5., 0.], [5. * deg60.cos(), 5. * deg60.sin()]];
    let eq = backend
        .construct_corner(
            oblique,
            SketchCornerSize::ChamferDistanceAngle {
                distance: 2.0,
                angle: deg60,
            },
            1e-12,
        )
        .unwrap();
    let d2 = eq.endpoints[1][0].hypot(eq.endpoints[1][1]);
    assert!((d2 - 2.0).abs() < 1e-12, "d2={d2}");
    for bad_angle in [0.0, -0.5, std::f64::consts::FRAC_PI_2, f64::NAN] {
        let size = SketchCornerSize::ChamferDistanceAngle {
            distance: 1.0,
            angle: bad_angle,
        };
        assert!(backend.construct_corner(right, size, 1e-12).is_err());
    }
}
