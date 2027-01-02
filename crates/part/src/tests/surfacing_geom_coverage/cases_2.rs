// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn primitives_and_option_builders_invariants_and_refusals() {
    let cp = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 3.0, 6.0)
        .unwrap()
        .eval(0.37, 0.5);
    assert!(((cp[0] * cp[0] + cp[1] * cp[1]).sqrt() - 3.0).abs() < 1e-6);

    let sph = primitive_sphere([1.0, 2.0, 3.0], 5.0).unwrap();
    assert!((vec3::dist(sph.eval(0.4, 0.6), [1.0, 2.0, 3.0]) - 5.0).abs() < 1e-6);

    let mc = primitive_cone([0.0; 3], [0.0, 0.0, 1.0], 4.0, 1.0, 6.0)
        .unwrap()
        .eval(0.25, 0.5);
    assert!(((mc[0] * mc[0] + mc[1] * mc[1]).sqrt() - 2.5).abs() < 1e-5);

    let tp = primitive_torus([0.0; 3], [0.0, 0.0, 1.0], 6.0, 2.0)
        .unwrap()
        .eval(0.3, 0.4);
    let r_ring = (tp[0] * tp[0] + tp[1] * tp[1]).sqrt();
    assert!((((r_ring - 6.0).powi(2) + tp[2].powi(2)).sqrt() - 2.0).abs() < 1e-5);

    assert_eq!(primitive_cube([0.0; 3], 4.0, 3.0, 2.0).unwrap().len(), 6);

    assert_eq!(
        primitive_plane_with_options(
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            5.0,
            5.0,
            Some(3),
            Some(2)
        )
        .unwrap()
        .u_degree,
        3
    );
    assert!(
        (vec3::norm(
            primitive_sphere_with_options([0.0; 3], 3.0, None, None, Some(180.0))
                .unwrap()
                .eval(0.5, 0.5)
        ) - 3.0)
            .abs()
            < 1e-5
    );
    assert!(
        primitive_torus_with_options([0.0; 3], [0.0, 0.0, 1.0], 5.0, 1.5, None, None, Some(180.0))
            .unwrap()
            .poles_u()
            >= 3
    );
    assert_eq!(
        primitive_cube_with_options([0.0; 3], 2.0, 2.0, 2.0, Some(2), Some(2))
            .unwrap()
            .faces
            .len(),
        6
    );
    assert_eq!(
        primitive_cylinder_with_options(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            2.0,
            5.0,
            None,
            None,
            Some(180.0),
            Some(2)
        )
        .unwrap()
        .faces
        .len(),
        3
    );
    assert_eq!(
        primitive_cone_with_options(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            3.0,
            0.0,
            5.0,
            None,
            None,
            Some(270.0),
            Some(2)
        )
        .unwrap()
        .faces
        .len(),
        2
    );
    assert_eq!(
        primitive_cone_with_options(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            3.0,
            1.0,
            5.0,
            None,
            None,
            None,
            Some(2)
        )
        .unwrap()
        .faces
        .len(),
        3
    );

    assert!(primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [2.0, 0.0, 0.0], 1.0, 1.0).is_err());
    assert!(
        primitive_cylinder([0.0; 3], [0.0; 3], 1.0, 1.0).is_err()
            && primitive_sphere([0.0; 3], -1.0).is_err()
    );
    assert!(
        primitive_cone([0.0; 3], [0.0, 0.0, 1.0], 0.0, 0.0, 2.0).is_err()
            && primitive_torus([0.0; 3], [0.0, 0.0, 1.0], 2.0, 2.5).is_err()
    );
    assert!(
        primitive_plane_with_options(
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            2.0,
            2.0,
            Some(10),
            None
        )
        .is_err()
    );
    assert!(primitive_sphere_with_options([0.0; 3], 2.0, None, None, Some(0.0)).is_err());
    assert!(
        primitive_cylinder_with_options(
            [0.0; 3],
            [0.0, 0.0, 1.0],
            2.0,
            3.0,
            None,
            None,
            None,
            Some(3)
        )
        .is_err()
    );
}
