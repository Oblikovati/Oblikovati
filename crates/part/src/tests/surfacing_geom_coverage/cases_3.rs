// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn subd_ops_and_corner_blend_options_with_refusals() {
    let b = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    assert_eq!(canonical_edge(5, 2), (2, 5));
    assert!(subd_extrude_face(&b, 1, [0.0; 3]).is_err());
    assert!(matches!(
        subd_extrude_face(&b, 99, [0.0, 0.0, 1.0]),
        Err(SubdError::InvalidFaceIndex { .. })
    ));
    let ext = subd_extrude_face(&b, 1, [0.0, 0.0, 3.0]).unwrap();
    assert_eq!((ext.vertices.len(), ext.faces.len()), (12, 10));

    assert!(matches!(
        subd_set_edge_crease(&b, 0, 1, 1.5),
        Err(SubdError::InvalidSharpness { .. })
    ));
    assert!(matches!(
        subd_set_edge_crease(&b, 0, 6, 0.5),
        Err(SubdError::InvalidEdge { .. })
    ));
    let creased = subd_set_edge_crease(&b, 0, 1, 0.8).unwrap();
    assert_eq!(creased.edge_creases.get(&(0, 1)), Some(&0.8));
    assert!(
        subd_set_edge_crease(&creased, 1, 0, 0.0)
            .unwrap()
            .edge_creases
            .is_empty()
    );

    let mut two = b.clone();
    let off = two.vertices.len();
    two.vertices
        .extend(b.vertices.iter().map(|v| [v[0], v[1], v[2] + 6.0]));
    two.faces
        .extend(b.faces.iter().map(|f| f.iter().map(|&i| i + off).collect()));
    assert!(subd_bridge_faces(&two, 99, 6).is_err() && subd_bridge_faces(&two, 1, 99).is_err());
    assert!(subd_bridge_faces(&two, 1, 1).is_err() && subd_bridge_faces(&two, 1, 2).is_err());
    assert_eq!(subd_bridge_faces(&two, 1, 6).unwrap().faces.len(), 14);

    let open2 = subd_delete_face(&subd_delete_face(&two, 6).unwrap(), 1).unwrap();
    assert!(subd_bridge_edge_loops(&open2, &[4, 5, 6, 7], &[8, 9, 10, 11], 0).is_err());
    assert!(subd_bridge_edge_loops(&open2, &[4, 5], &[8, 9], 1).is_err());
    assert!(subd_bridge_edge_loops(&open2, &[4, 4, 6, 7], &[8, 9, 10, 11], 1).is_err());
    assert!(subd_bridge_edge_loops(&open2, &[4, 5, 6, 7], &[7, 9, 10, 11], 1).is_err());
    assert!(subd_bridge_edge_loops(&two, &[4, 5, 6, 7], &[8, 9, 10, 11], 1).is_err());
    assert_eq!(
        subd_bridge_edge_loops(&open2, &[4, 5, 6, 7], &[8, 9, 10, 11], 3)
            .unwrap()
            .faces
            .len(),
        open2.faces.len() + 12
    );

    let mut grid2 = SubdCage::plane_grid(2, 1, 4.0, 2.0).unwrap();
    grid2.vertex_creases.insert(2, 0.5);
    let compacted = subd_delete_face(&grid2, 0).unwrap();
    assert_eq!((compacted.faces.len(), compacted.vertices.len()), (1, 4));
    assert!(subd_delete_face(&compacted, 0).is_err() && subd_delete_face(&b, 99).is_err());

    let bottom =
        primitive_plane([0.0, -3.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).unwrap();
    let top = primitive_plane([0.0, 4.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).unwrap();
    let left =
        primitive_plane([-3.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.0, 4.0).unwrap();
    let right =
        primitive_plane([4.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 3.0, 4.0).unwrap();
    let bounds4 = vec![
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: bottom,
                side: SurfaceEdgeSide::VMax,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 0.5,
        },
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: top,
                side: SurfaceEdgeSide::VMin,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 1.0,
        },
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: left,
                side: SurfaceEdgeSide::UMax,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 0.5,
        },
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: right,
                side: SurfaceEdgeSide::UMin,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 1.5,
        },
    ];
    for style in [
        CornerBlendStyle::FourSided,
        CornerBlendStyle::Unequal,
        CornerBlendStyle::MitredSharp,
        CornerBlendStyle::MitredBlended,
    ] {
        for fade_out in [CornerFadeOut::Tangent, CornerFadeOut::Average] {
            let spec = CornerOptionSpec {
                style,
                fade_out,
                boundaries: bounds4.clone(),
                corner_tolerance: 1e-3,
            };
            let rep = verify_corner_blend_styled(&spec.build().unwrap(), &spec, 8).unwrap();
            assert!(ClassAContinuityTolerances::default().passes_g0(rep.max_boundary_gap_mm));
        }
    }

    let ea = primitive_plane([0.0, -2.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 2.0).unwrap();
    let dir_b = vec3::normalize([-2.0, 3.5, 0.0], 1e-12).unwrap();
    let eb = primitive_plane(
        [4.0, 0.0, 0.0],
        [dir_b[1], -dir_b[0], 0.0],
        dir_b,
        2.0,
        vec3::norm([-2.0, 3.5, 0.0]),
    )
    .unwrap();
    let dir_c = vec3::normalize([2.0, 3.5, 0.0], 1e-12).unwrap();
    let ec = primitive_plane(
        [0.0, 0.0, 0.0],
        [-dir_c[1], dir_c[0], 0.0],
        dir_c,
        2.0,
        vec3::norm([2.0, 3.5, 0.0]),
    )
    .unwrap();
    let bounds3 = vec![
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: ea,
                side: SurfaceEdgeSide::VMax,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 0.0,
        },
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: eb,
                side: SurfaceEdgeSide::UMin,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 0.4,
        },
        CornerOptionBoundary {
            boundary: CornerBoundary {
                surface: ec,
                side: SurfaceEdgeSide::UMin,
                flip: false,
                tangent_scale: 1.0,
            },
            set_back: 0.8,
        },
    ];
    for (style, fade_out, zero_sb) in [
        (CornerBlendStyle::EqualThree, CornerFadeOut::Tangent, true),
        (CornerBlendStyle::Unequal, CornerFadeOut::Tangent, false),
        (CornerBlendStyle::MitredSharp, CornerFadeOut::Tangent, false),
        (
            CornerBlendStyle::MitredBlended,
            CornerFadeOut::Tangent,
            false,
        ),
        (
            CornerBlendStyle::MitredBlended,
            CornerFadeOut::Average,
            false,
        ),
    ] {
        let mut b3 = bounds3.clone();
        if zero_sb {
            for x in &mut b3 {
                x.set_back = 0.0;
            }
        }
        let spec = CornerOptionSpec {
            style,
            fade_out,
            boundaries: b3,
            corner_tolerance: 1e-3,
        };
        assert!(
            verify_corner_blend_styled(&build_corner_blend_styled(&spec).unwrap(), &spec, 8)
                .unwrap()
                .max_boundary_gap_mm
                < 0.05
        );
    }

    assert!(
        build_corner_blend_styled(&CornerOptionSpec {
            style: CornerBlendStyle::EqualThree,
            fade_out: CornerFadeOut::Tangent,
            boundaries: bounds4,
            corner_tolerance: 1e-3
        })
        .is_err()
    );
    assert!(
        build_corner_blend_styled(&CornerOptionSpec {
            style: CornerBlendStyle::FourSided,
            fade_out: CornerFadeOut::Tangent,
            boundaries: bounds3.clone(),
            corner_tolerance: 1e-3
        })
        .is_err()
    );
    let two_spec = CornerOptionSpec {
        style: CornerBlendStyle::Unequal,
        fade_out: CornerFadeOut::Tangent,
        boundaries: bounds3[..2].to_vec(),
        corner_tolerance: 1e-3,
    };
    let dummy = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0, 1.0).unwrap();
    assert!(
        build_corner_blend_styled(&two_spec).is_err()
            && verify_corner_blend_styled(&dummy, &two_spec, 4).is_err()
    );
    let mut bad_sb = bounds3.clone();
    bad_sb[0].set_back = -0.1;
    assert!(
        build_corner_blend_styled(&CornerOptionSpec {
            style: CornerBlendStyle::Unequal,
            fade_out: CornerFadeOut::Tangent,
            boundaries: bad_sb,
            corner_tolerance: 1e-3
        })
        .is_err()
    );
    let mut bad_ts = bounds3;
    bad_ts[0].boundary.tangent_scale = 0.0;
    assert!(
        build_corner_blend_styled(&CornerOptionSpec {
            style: CornerBlendStyle::Unequal,
            fade_out: CornerFadeOut::Tangent,
            boundaries: bad_ts,
            corner_tolerance: 1e-3
        })
        .is_err()
    );
}
