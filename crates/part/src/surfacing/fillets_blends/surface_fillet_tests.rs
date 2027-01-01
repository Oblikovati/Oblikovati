// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Class-A surface fillets, variable-radius laws, and support trimming
//! (Milestone M49, #4252, #4261).

use super::super::{
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    tool_contract::ContinuityOrder,
};
use super::measured_radius::section_circle;
use super::{
    FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec, surface_fillet::FilletRadiusLaw,
};
use crate::vec3;

fn orthogonal_planes() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    let plane_a =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 6.0).expect("plane_a");
    let plane_b =
        primitive_plane([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 6.0, 10.0).expect("plane_b");
    (plane_a, plane_b)
}

fn base_fillet_spec(
    plane_a: NurbsSurfacePatch,
    plane_b: NurbsSurfacePatch,
    mode: SurfaceFilletMode,
    radius: f64,
) -> SurfaceFilletSpec {
    SurfaceFilletSpec {
        contact: None,
        surface_a: plane_a,
        surface_b: plane_b,
        mode,
        radius,
        radius_law: None,
        size: Default::default(),
        curvature_side: Default::default(),
        crown: Default::default(),
        spans: Default::default(),
        form_factor: 1.0,
        continuity: if mode == SurfaceFilletMode::G2Curvature {
            ContinuityOrder::G2Curvature
        } else {
            ContinuityOrder::G1Tangent
        },
        trim_type: FilletTrimType::None,
        flip_normal_a: false,
        flip_normal_b: false,
        u_samples: 5,
    }
}

/// The wall is 6 cm high at one end and 1 cm at the other, where a ball of 1.5 cm is above it.
#[test]
fn a_fillet_that_does_not_fit_tells_the_place_and_not_the_solver() {
    let (floor, mut wall) = orthogonal_planes();
    for row in &mut wall.cv_grid {
        for at in row {
            at[2] *= 1.0 - at[0] / 12.0;
        }
    }
    let spec = base_fillet_spec(floor, wall, SurfaceFilletMode::Circular, 1.5);
    let told = spec.build().expect_err("the wall is too low at its end");
    assert!(told.contains("% of the edge, near ("), "{told}");
    assert!(told.contains("a ball of radius 15.000 mm"), "{told}");
    assert!(told.contains("Decrease the radius"), "{told}");
    assert!(!told.contains("converge") && !told.contains("t="), "{told}");
}

/// Another normal cannot help when one surface is far from the other one (#4405).
#[test]
fn surfaces_that_are_apart_have_no_intersection() {
    let (floor, mut wall) = orthogonal_planes();
    for at in wall.cv_grid.iter_mut().flatten() {
        at[2] += 50.0;
    }
    let spec = base_fillet_spec(floor, wall, SurfaceFilletMode::Circular, 1.5);
    let told = spec.build().expect_err("the wall is above the floor");
    assert!(told.contains("sets do not meet within radius"), "{told}");
    assert!(told.contains("no intersection between sets"), "{told}");
}

#[test]
fn circular_fillet_has_exact_radius() {
    let (plane_a, plane_b) = orthogonal_planes();
    let fillet = base_fillet_spec(plane_a, plane_b, SurfaceFilletMode::Circular, 1.5)
        .build()
        .expect("circular fillet");
    assert_eq!(fillet.v_degree, 2);
    assert!(fillet.weights.is_some());

    for i in 0..=8 {
        let u = i as f64 / 8.0;
        for j in 0..=8 {
            let v = j as f64 / 8.0;
            let p = fillet.eval(u, v);
            let dist = ((p[1] - 1.5).powi(2) + (p[2] - 1.5).powi(2)).sqrt();
            assert!((dist - 1.5).abs() < 1e-6, "radius mismatch: {dist}");
        }
    }
}

#[test]
fn g1_tangent_chordal_and_g2_fillets_build_expected_degrees() {
    let (plane_a, plane_b) = orthogonal_planes();

    let g1 = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::G1Tangent,
        1.5,
    )
    .build()
    .expect("g1 tangent");
    assert_eq!(g1.v_degree, 3);
    assert!(g1.weights.is_none());

    let chordal = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::Chordal,
        2.0,
    )
    .build()
    .expect("chordal");
    let chord = vec3::dist(chordal.eval(0.5, 0.0), chordal.eval(0.5, 1.0));
    assert!((chord - 2.0).abs() < 1e-5, "chord width {chord} != 2.0");

    let g2 = base_fillet_spec(plane_a, plane_b, SurfaceFilletMode::G2Curvature, 1.5)
        .build()
        .expect("g2");
    assert_eq!(g2.v_degree, 5);
}

#[test]
fn variable_radius_linear_and_multi_station_fillets_track_radius_law() {
    let (plane_a, plane_b) = orthogonal_planes();

    let mut linear_spec = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::Circular,
        1.0,
    );
    linear_spec.radius_law = Some(FilletRadiusLaw::Linear {
        start: 0.5,
        end: 1.5,
    });
    linear_spec.u_samples = 9;
    let linear_fillet = linear_spec.build().expect("linear variable fillet");
    assert!((linear_fillet.eval(0.0, 0.0)[1] - 0.5).abs() < 1e-5);
    assert!((linear_fillet.eval(0.5, 0.0)[1] - 1.0).abs() < 1e-5);
    assert!((linear_fillet.eval(1.0, 0.0)[1] - 1.5).abs() < 1e-5);

    let multi_law = FilletRadiusLaw::MultiStation(vec![(0.0, 0.6), (0.5, 1.4), (1.0, 0.8)]);
    multi_law.validate().expect("multi law valid");
    assert!((multi_law.eval(0.0) - 0.6).abs() < 1e-12);
    assert!((multi_law.eval(0.5) - 1.4).abs() < 1e-12);
    assert!((multi_law.eval(1.0) - 0.8).abs() < 1e-12);
    assert!(multi_law.eval(0.25) > 0.6 && multi_law.eval(0.25) < 1.4);

    let mut multi_spec = base_fillet_spec(plane_a, plane_b, SurfaceFilletMode::G1Tangent, 1.0);
    multi_spec.radius_law = Some(multi_law);
    multi_spec.u_samples = 9;
    let multi_fillet = multi_spec.build().expect("multi-station fillet");
    assert_eq!(multi_fillet.v_degree, 3);
}

#[test]
fn fillet_trim_types_automatic_manual_and_none_work_as_specified() {
    let (plane_a, plane_b) = orthogonal_planes();

    let mut auto_spec = base_fillet_spec(
        plane_a.clone(),
        plane_b.clone(),
        SurfaceFilletMode::Circular,
        1.5,
    );
    auto_spec.trim_type = FilletTrimType::Automatic;
    let auto_res = auto_spec.build_with_trim().expect("auto trim");
    assert!(auto_res.trimmed_surface_a.is_some());
    assert!(auto_res.trimmed_surface_b.is_some());
    let cos_a = auto_res.contact_cos_a.as_ref().expect("cos_a");
    let cos_b = auto_res.contact_cos_b.as_ref().expect("cos_b");
    assert!(cos_a.max_3d_residual < 1e-5);
    assert!(cos_b.max_3d_residual < 1e-5);
    assert_eq!(auto_res.stitched_shell.faces.len(), 3);
    assert_eq!(
        auto_res.stitched_shell.lumps[0].shells[0].faces,
        vec![0, 1, 2]
    );

    let mut manual_spec = auto_spec.clone();
    manual_spec.trim_type = FilletTrimType::Manual;
    let manual_res = manual_spec.build_with_trim().expect("manual trim");
    assert!(manual_res.trimmed_surface_a.is_none());
    assert!(manual_res.trimmed_surface_b.is_none());
    assert!(manual_res.contact_cos_a.is_some());
    assert!(manual_res.contact_cos_b.is_some());

    let mut none_spec = auto_spec;
    none_spec.trim_type = FilletTrimType::None;
    let none_res = none_spec.build_with_trim().expect("none trim");
    assert!(none_res.trimmed_surface_a.is_none());
    assert!(none_res.contact_cos_a.is_none());
    assert_eq!(none_res.stitched_shell.faces.len(), 1);
}

/// A vertical wall over the floor. Seen from above, it is a wave with the height 2 cm.
fn wavy_wall() -> NurbsSurfacePatch {
    let ys = [0.0, 3.0, -1.0, 2.0, 0.0];
    let row = |(i, y): (usize, &f64)| {
        [0.0, 3.0, 6.0]
            .map(|z| [2.5 * i as f64, 2.0 + y, z])
            .to_vec()
    };
    let cvs = ys.iter().enumerate().map(row).collect();
    let u = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let v = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 2, u, v, cvs, None).expect("a wall")
}

/// The sections were joined without a check, thus the fillet left the wall between them.
#[test]
fn a_fillet_along_a_curved_edge_touches_its_surfaces_between_the_sections() {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let floor = primitive_plane([-5.0, -10.0, 0.0], axes[0], axes[1], 20.0, 25.0).expect("floor");
    let wall = wavy_wall();
    let mut spec = SurfaceFilletSpec::between([floor, wall.clone()], 0.5);
    spec.resolve_normal_orientation(None, None).expect("sides");
    let fillet = spec.build().expect("a fillet");
    let limit = 1.2e-3;
    for step in 0..=200 {
        let u = f64::from(step) / 200.0;
        let [on_floor, on_wall] = [0.0, 1.0].map(|v| fillet.eval(u, v));
        let (_, _, gap) = wall.closest_point_uv(on_wall);
        assert!(gap < limit, "{gap} cm from the wall at {u}");
        assert!(on_floor[2].abs() < limit, "{on_floor:?} at {u}");
        let (_, radius) = section_circle(&fillet, u).expect("an arc");
        assert!((radius - 0.5).abs() < limit, "radius {radius} at {u}");
    }
}
