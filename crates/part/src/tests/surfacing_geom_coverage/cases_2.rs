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
        primitive_cube_brep_body([0.0; 3], 4.0, 3.0, 2.0)
            .unwrap()
            .faces
            .len(),
        6
    );
    let bic = primitive_cube_bicubic([0.0; 3], 4.0).unwrap();
    assert_eq!((bic.len(), bic[0].u_degree, bic[0].v_degree), (6, 3, 3));

    let np = primitive_sphere_no_pole([0.0; 3], 4.0).unwrap();
    assert_eq!(np.len(), 6);
    for p in &np {
        let r = vec3::norm(p.eval(0.5, 0.5));
        assert!(r > 3.5 && r < 4.5 && p.normal(0.0, 0.0).is_some() && p.normal(1.0, 1.0).is_some());
    }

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
        primitive_cube_bicubic([0.0; 3], 0.0).is_err()
            && primitive_sphere_no_pole([f64::NAN, 0.0, 0.0], 2.0).is_err()
    );
    assert!(
        primitive_plane_with_options(
            [0.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            2.0,
            2.0,
            Some(9),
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

#[test]
fn eval_tools_mass_clip_horizon_curvature_wad_plane_and_sections() {
    let p = primitive_plane_with_options(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        10.0,
        10.0,
        Some(3),
        Some(2),
    )
    .unwrap();
    let geo = inspect_surface_geometry(&p);
    assert_eq!(
        (geo.u_degree, geo.v_degree, geo.u_spans, geo.v_spans),
        (3, 3, 2, 2)
    );

    let box_m = closed_box_mesh(2.0, 3.0, 4.0);
    assert!(is_mesh_closed(&box_m));
    assert!((signed_mesh_volume(&box_m, 0..box_m.triangles.len()).abs() - 24.0).abs() < 1e-9);
    let mp = compute_mesh_mass_properties(&box_m);
    assert!(
        (mp.surface_area_mm2 - 52.0).abs() < 1e-9 && (mp.volume_mm3.unwrap() - 24.0).abs() < 1e-9
    );
    assert!(vec3::dist(mp.centroid, [1.0, 1.5, 2.0]) < 1e-9);

    let open_m = TriangleMesh::new(
        vec![[0.0; 3], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0]],
        vec![[0, 1, 2]],
    )
    .unwrap();
    assert!(
        !is_mesh_closed(&open_m) && compute_mesh_mass_properties(&open_m).volume_label == "open"
    );

    let mut clip = VisualClipState {
        plane_origin: [1.0, 0.0, 0.0],
        plane_normal: [1.0, 0.0, 0.0],
        ..Default::default()
    };
    assert!(!clip.is_point_clipped([0.0; 3]));
    clip.enable_on_mesh(&box_m).unwrap();
    assert!(clip.is_point_clipped([0.5, 0.0, 0.0]) && !clip.is_point_clipped([1.5, 0.0, 0.0]));
    assert!(clip.visible_triangles > 0 && !clip.section_polylines.is_empty());

    let sph = primitive_sphere([0.0; 3], 4.0).unwrap();
    assert!(
        !extract_horizon_cos(&sph, [0.0, 0.0, 1.0]).is_empty()
            && extract_horizon_cos(&p, [0.0, 0.0, 1.0]).is_empty()
    );
    let sph_ext = evaluate_min_max_curvature(&sph, 9, 9);
    assert_eq!((sph_ext.len(), sph_ext[0].label.as_str()), (1, "constant"));
    let crown_ext = evaluate_min_max_curvature(&crowned_patch(), 9, 9);
    assert_eq!(crown_ext.len(), 2);
    assert!(crown_ext[1].kappa > crown_ext[0].kappa);

    let hood = primitive_plane(
        [0.0, 0.0, 50.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        100.0,
        80.0,
    )
    .unwrap();
    let wad = evaluate_wad_impact_curve(&hood, 0.0, 100.0);
    assert_eq!(wad.len(), 11);
    assert!((wad[0][0] - 50.0).abs() < 1e-6);

    let dev = evaluate_points_to_plane(
        &[[0.0, 0.0, -2.0], [0.0, 0.0, 4.0]],
        [0.0; 3],
        [0.0, 0.0, 1.0],
    );
    assert_eq!(
        (dev.min_signed, dev.max_signed, dev.mean_signed, dev.max_abs),
        (-2.0, 4.0, 1.0, 4.0)
    );

    let sx = line_c([5.0, 0.0, 0.0], [5.0, 10.0, 10.0]);
    let sy = line_c([0.0, 5.0, 0.0], [10.0, 5.0, 10.0]);
    let sz = line_c([0.0, 0.0, 5.0], [10.0, 10.0, 5.0]);
    assert_eq!(
        (
            classify_section_axis(&sx),
            classify_section_axis(&sy),
            classify_section_axis(&sz)
        ),
        ("sections_X", "sections_Y", "sections_Z")
    );
    let mut layers = DisplayLayerManager::new();
    sort_sections_to_layers(
        &mut layers,
        &[("x1".into(), sx), ("y1".into(), sy), ("z1".into(), sz)],
    )
    .unwrap();
    assert_eq!(layers.layer_of_object("x1").unwrap().name, "sections_X");
    assert_eq!(layers.layer_of_object("y1").unwrap().name, "sections_Y");
    assert_eq!(layers.layer_of_object("z1").unwrap().name, "sections_Z");
}
