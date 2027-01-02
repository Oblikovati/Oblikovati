// SPDX-License-Identifier: GPL-2.0-only
//! The end of a curve takes the tangent and the curvature of its target.
use super::{
    super::test_curves::*, ContactTarget, TangentAlign, TangentProjection, project_tangent,
};
use crate::surfacing::{
    curves::NurbsCurve3D,
    primary_surfaces::{NurbsSurfacePatch, primitives::primitive_cylinder},
};
use crate::vec3;

fn options() -> TangentProjection {
    TangentProjection {
        at_start: true,
        match_position: true,
        match_tangent: true,
        match_curvature: false,
        align: TangentAlign::Normal,
        target_uv: None,
        parameter: 0.0,
        tangent_scale: 0.0,
        keep_tangent_length: false,
        rotation: [0.0; 3],
        reverse: false,
        is_global: false,
        contact_tolerance: 1e-3,
    }
}

/// The square from the origin to (4, 4) in the plane z = 0.
fn square() -> NurbsSurfacePatch {
    let grid = vec![
        vec![[0.0; 3], [0.0, 4.0, 0.0]],
        vec![[4.0, 0.0, 0.0], [4.0, 4.0, 0.0]],
    ];
    let knots = || vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(1, 1, knots(), knots(), grid, None).expect("square")
}

/// A line that goes up from the square with an angle of 45 degrees.
fn line() -> NurbsCurve3D {
    curve(&[[1.0, 1.0, 0.0], [2.0, 1.0, 1.0]])
}

fn projected(source: &NurbsCurve3D, options: &TangentProjection) -> Result<NurbsCurve3D, String> {
    project_tangent(source, &ContactTarget::Surface(&square()), options)
}

/// Scenario project-tangent-21.
#[test]
fn a_line_gets_four_points_and_a_tangent_in_the_plane() {
    let made = projected(&line(), &options()).expect("project");
    assert_eq!((made.degree, made.control_points.len()), (3, 4));
    assert_at(ends(&made)[0], [1.0, 1.0, 0.0]);
    assert_at(ends(&made)[1], [2.0, 1.0, 1.0]);
    assert_at(made.d1(0.0), [2.0_f64.sqrt(), 0.0, 0.0]);
    assert_at(made.d1(1.0), line().d1(1.0));
}

#[test]
fn the_other_end_changes_without_at_start() {
    let back = crate::surfacing::curve_tools::reverse_curve(&line());
    let wanted = TangentProjection {
        at_start: false,
        ..options()
    };
    let made = projected(&back, &wanted).expect("project");
    assert_at(made.d1(1.0), [-2.0_f64.sqrt(), 0.0, 0.0]);
}

#[test]
fn the_curvature_is_that_of_the_surface() {
    let tube = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 4.0).expect("cylinder");
    let source = curve(&[
        [2.0, 0.0, 1.0],
        [3.0, 1.0, 1.0],
        [4.0, 1.0, 1.0],
        [5.0, 0.0, 2.0],
    ]);
    let wanted = TangentProjection {
        match_curvature: true,
        ..options()
    };
    let made = project_tangent(&source, &ContactTarget::Surface(&tube), &wanted).expect("project");
    assert_eq!((made.degree, made.control_points.len()), (5, 6));
    let bend = made.curvature_vector(0.0);
    assert!(vec3::dist(bend, [-0.5, 0.0, 0.0]) < 1e-6, "{bend:?}");
    assert!(made.d1(0.0)[0].abs() < 1e-9);
}

#[test]
fn each_alignment_rotation_and_scale_changes_the_tangent() {
    let along = |change: TangentProjection| {
        let made = projected(&line(), &change).expect("project");
        vec3::scale(made.d1(0.0), 1.0 / 2.0_f64.sqrt())
    };
    let v = TangentProjection {
        align: TangentAlign::V,
        ..options()
    };
    assert_at(along(v), [0.0, 1.0, 0.0]);
    let turned = TangentProjection {
        rotation: [0.0, 0.0, std::f64::consts::FRAC_PI_2],
        ..options()
    };
    assert_at(along(turned), [0.0, 1.0, 0.0]);
    let back = TangentProjection {
        reverse: true,
        tangent_scale: 3.0,
        ..options()
    };
    assert_at(along(back.clone()), [-3.0, 0.0, 0.0]);
    let kept = TangentProjection {
        keep_tangent_length: true,
        ..back
    };
    assert_at(along(kept), [-1.0, 0.0, 0.0]);
}

#[test]
fn the_parameter_moves_the_contact_and_global_moves_all_points() {
    let wanted = TangentProjection {
        parameter: 0.25,
        is_global: true,
        ..options()
    };
    let made = projected(&line(), &wanted).expect("project");
    assert_at(ends(&made)[0], [2.0, 1.0, 0.0]);
    assert_at(ends(&made)[1], [2.0, 1.0, 1.0]);
    let local = projected(
        &line(),
        &TangentProjection {
            is_global: false,
            ..wanted
        },
    );
    assert_ne!(
        local.expect("local").control_points[2],
        made.control_points[2]
    );
}

#[test]
fn a_crossing_gives_the_direction_between_the_two_curves() {
    let along_x = curve(&[[0.0, 1.0, 0.0], [4.0, 1.0, 0.0]]);
    let along_z = curve(&[[1.0, 1.0, 3.0], [1.0, 1.0, -3.0]]);
    let target = ContactTarget::Crossing([&along_x, &along_z]);
    let made = project_tangent(&line(), &target, &options()).expect("project");
    assert_at(made.d1(0.0), [1.0, 0.0, 1.0]);
    let bent = TangentProjection {
        match_curvature: true,
        ..options()
    };
    assert!(
        project_tangent(&line(), &target, &bent)
            .expect_err("curvature")
            .contains("expected")
    );
}

/// Scenario project-tangent-20, and the other refusals.
#[test]
fn a_gap_a_wrong_parameter_and_a_square_curve_are_refused() {
    let above = curve(&[[1.0, 1.0, 0.1], [2.0, 1.0, 1.0]]);
    let gap = projected(&above, &options()).expect_err("gap");
    assert!(gap.starts_with("curve end does not touch target"), "{gap}");
    let far = TangentProjection {
        parameter: 0.9,
        ..options()
    };
    assert!(
        projected(&line(), &far)
            .expect_err("parameter")
            .contains("expected 0 to 1")
    );
    let upright = curve(&[[1.0, 1.0, 0.0], [1.0, 1.0, 1.0]]);
    assert!(
        projected(&upright, &options())
            .expect_err("square")
            .contains("expected the alignment")
    );
}
