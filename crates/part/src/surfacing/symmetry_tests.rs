// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::non_parametric_base::{BrepFaceModel, BrepSurfaceModel};

fn half_hood_patch() -> BrepBodyModel {
    let poles = (0..4)
        .flat_map(|iu| {
            let x = iu as f64 * 3.0;
            [
                [x, 0.05, 1.0],
                [x + 0.4, 1.5, 1.3],
                [x + 0.2, 4.0, 0.9],
                [x, 6.0, 0.0],
            ]
            .map(from_arr)
        })
        .collect();
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let surf = BsplineSurfaceModel {
        degree_u: 3,
        degree_v: 3,
        poles_u: 4,
        poles_v: 4,
        poles,
        weights: None,
        knots_u: knots.clone(),
        knots_v: knots,
        periodic_u: false,
        periodic_v: false,
    };
    BrepBodyModel {
        faces: vec![BrepFaceModel {
            surface: BrepSurfaceModel {
                kind: "bspline".into(),
                bspline: Some(surf),
                ..Default::default()
            },
            ..Default::default()
        }],
        ..Default::default()
    }
}

#[test]
fn symmetry_layer_defaults_json_and_work_plane_round_trip() {
    let plane = SymmetryPlane::default();
    assert_eq!((plane.origin, plane.normal), ([0.0; 3], [0.0, 1.0, 0.0]));
    assert_eq!(plane.mirror_point([3.0, 2.5, 1.0]), [3.0, -2.5, 1.0]);

    let mut layer = SymmetryLayerState::new("DefaultLayer", plane);
    assert!(!layer.shows_ghost_for_body("hood"));
    layer.set_enabled(true);
    assert!(layer.shows_ghost_for_body("hood"));
    layer.set_body_symmetry("trim", false);
    assert!(!layer.is_body_symmetric("trim"));
    layer.set_display_suspended(true);
    assert!(!layer.shows_ghost_for_body("hood"));
    assert_eq!(
        SymmetryLayerState::symmetric_object_name("b"),
        "b_symmetric"
    );

    let custom = SymmetryPlane::new([1.0, -2.0, 3.0], [0.0, 3.0, 4.0])
        .unwrap()
        .with_name("HoodCenter");
    layer.set_plane(custom.clone());
    let json = serde_json::to_string(&layer).unwrap();
    assert_eq!(
        serde_json::from_str::<SymmetryLayerState>(&json).unwrap(),
        layer
    );
    let bad_p = r#"{"origin":[0,0,0],"normal":[0,1,0],"extra":1}"#;
    let bad_l =
        r#"{"layerName":"L","enabled":true,"plane":{"origin":[0,0,0],"normal":[0,1,0]},"bogus":1}"#;
    assert!(serde_json::from_str::<SymmetryPlane>(bad_p).is_err());
    assert!(serde_json::from_str::<SymmetryLayerState>(bad_l).is_err());

    let wp = custom.to_work_plane_definition();
    let rt = SymmetryPlane::from_work_plane_definition(&wp).expect("fixed work plane");
    assert!(vec3::norm(vec3::sub(rt.origin, custom.origin)) < 1e-12);
    assert!(vec3::norm(vec3::sub(rt.normal, custom.normal)) < 1e-12);
}

#[test]
fn enforce_g0_g1_g2_and_mirror_body_across_plane() {
    let body = half_hood_patch();
    let plane = SymmetryPlane::world_xz();
    let g0 = enforce_symmetry_plane_continuity(
        &body,
        0,
        SurfaceBoundaryEdge::VMin,
        &plane,
        ContinuityOrder::G0Position,
    )
    .unwrap();
    let s0 = g0.faces[0].surface.bspline.as_ref().unwrap();
    for u in 0..4 {
        assert!(plane.signed_distance(to_arr(s0.poles[u * 4])).abs() < 1e-12);
    }
    let g2 = enforce_symmetry_plane_continuity(
        &body,
        0,
        SurfaceBoundaryEdge::VMin,
        &plane,
        ContinuityOrder::G2Curvature,
    )
    .unwrap();
    let s2 = g2.faces[0].surface.bspline.as_ref().unwrap();
    for u in 0..4 {
        let (p0, p1, p2) = (
            to_arr(s2.poles[u * 4]),
            to_arr(s2.poles[u * 4 + 1]),
            to_arr(s2.poles[u * 4 + 2]),
        );
        assert!(p0[1].abs() < 1e-12);
        assert!((p1[0] - p0[0]).abs() < 1e-12 && (p1[2] - p0[2]).abs() < 1e-12);
        assert!((p2[1] - 2.0 * p1[1]).abs() < 1e-12);
    }
    let mirrored = mirror_brep_body_across_plane(&body, &plane).unwrap();
    let surf = mirrored.faces[0].surface.bspline.as_ref().unwrap();
    assert!(surf.poles.iter().all(|p| p.y <= 0.0));
}
