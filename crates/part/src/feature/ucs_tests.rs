// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn orthonormalizes_right_handed_basis_and_derives_children() {
    let def = UcsDefinition::new(
        [1.0, 2.0, 3.0],
        [2.0, 0.0, 0.0],
        [1.0, 3.0, 0.0],
        Some(vec![1, 2, 3]),
        true,
    )
    .unwrap();
    assert_eq!(def.origin(), [1.0, 2.0, 3.0]);
    assert_eq!(def.x_dir(), [1.0, 0.0, 0.0]);
    assert_eq!(def.y_dir(), [0.0, 1.0, 0.0]);
    assert_eq!(def.z_dir(), [0.0, 0.0, 1.0]);
    assert_eq!(def.vertex_ref(), Some(&[1, 2, 3][..]));
    assert!(def.is_visible());

    let resolved = def.resolved();
    assert_eq!(resolved.center_point(), [1.0, 2.0, 3.0]);
    assert!(resolved.xy_plane().is_ok());
    assert!(resolved.xz_plane().is_ok());
    assert!(resolved.yz_plane().is_ok());
    assert!(resolved.x_axis().is_ok());
    assert!(resolved.y_axis().is_ok());
    assert!(resolved.z_axis().is_ok());
}

#[test]
fn rejects_degenerate_or_collinear_axes() {
    assert!(UcsDefinition::new([0.; 3], [0.; 3], [0., 1., 0.], None, true).is_err());
    assert!(UcsDefinition::new([0.; 3], [1., 0., 0.], [2., 0., 0.], None, true).is_err());
    assert!(
        UcsDefinition::new([f64::NAN, 0., 0.], [1., 0., 0.], [0., 1., 0.], None, true).is_err()
    );
}

#[test]
fn recipe_round_trips_with_visibility_and_vertex_ref() {
    let def = UcsDefinition::new(
        [4.0, -1.0, 2.5],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        Some(vec![9, 8, 7]),
        false,
    )
    .unwrap();
    let json = serde_json::to_string(&def.recipe()).unwrap();
    let restored = UcsDefinition::from_recipe(serde_json::from_str(&json).unwrap()).unwrap();
    assert!(def.same_recipe(&restored));
    assert!(!restored.is_visible());
    assert_eq!(restored.z_dir(), [1.0, 0.0, 0.0]);
}
