// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::martensite_compat::planar_curve::sketch::{
    PlacementPreviewMember, SketchDisplayPrimitive, SketchSamplingOptionsV1,
};
use crate::tests::model_compat::sketch::{
    SketchPathMember, SketchPlacementGeometry, SketchPlacementRecipe,
};
use crate::tests::placement_sampling::sample_placement_preview;
fn options(deflection: f64) -> SketchSamplingOptionsV1 {
    SketchSamplingOptionsV1 {
        working_scale: 1.,
        deflection,
        maximum_curve_points: 4096,
    }
}
#[test]
fn preview_preserves_order_roles_endpoints_and_curve_error() {
    // One unit from the first center, square to the axis (-10, 4): the slot is two units wide.
    let axis = 116f64.sqrt();
    let on_slot = [3. + 4. / axis, 4. + 10. / axis];
    let straight =
        SketchPlacementRecipe::center_to_center_slot([[3., 4.], [-7., 8.]], on_slot).unwrap();
    for recipe in [straight, arc(true), arc(false)] {
        verify_recipe(&recipe);
    }
}
fn verify_recipe(recipe: &SketchPlacementRecipe) {
    let original = recipe.clone();
    let curves = sample_placement_preview(recipe, options(0.01)).unwrap();
    assert_eq!(
        curves,
        sample_placement_preview(recipe, options(0.01)).unwrap()
    );
    assert_eq!(*recipe, original);
    assert_eq!(curves.len(), recipe.members.len());
    for (index, curve) in curves.iter().enumerate() {
        verify_member(recipe, index, curve);
    }
    let fine = sample_placement_preview(recipe, options(0.001)).unwrap();
    assert!(
        fine.iter().map(|c| curve_points(c).len()).sum::<usize>()
            > curves.iter().map(|c| curve_points(c).len()).sum()
    );
}
fn verify_member(recipe: &SketchPlacementRecipe, index: usize, curve: &PlacementPreviewMember) {
    let member = recipe.members[index];
    assert_eq!(curve.member_index, index);
    assert_eq!(curve.construction, member.construction);
    let SketchPlacementGeometry::Path(path) = member.geometry else {
        panic!("expected path")
    };
    let endpoints = match path {
        SketchPathMember::Line(ends) => ends,
        SketchPathMember::Arc { endpoints, .. } => endpoints,
    };
    for (sample, id) in [
        curve_points(curve).first().unwrap(),
        curve_points(curve).last().unwrap(),
    ]
    .into_iter()
    .zip(endpoints)
    {
        assert!(distance(*sample, recipe.points[id]) < 1e-12);
    }
    if let SketchPathMember::Arc {
        center,
        counter_clockwise,
        ..
    } = path
    {
        let center = recipe.points[center];
        verify_arc(
            curve,
            center,
            distance(center, recipe.points[endpoints[0]]),
            counter_clockwise,
        );
    } else {
        assert_eq!(curve_points(curve).len(), 2);
    }
}
fn verify_arc(curve: &PlacementPreviewMember, center: [f64; 2], radius: f64, ccw: bool) {
    for pair in curve_points(curve).windows(2) {
        let midpoint = [
            (pair[0][0] + pair[1][0]) * 0.5,
            (pair[0][1] + pair[1][1]) * 0.5,
        ];
        assert!((radius - distance(center, midpoint)).abs() <= 0.01 + 1e-12);
        let a = [pair[0][0] - center[0], pair[0][1] - center[1]];
        let b = [pair[1][0] - center[0], pair[1][1] - center[1]];
        assert_eq!(a[0] * b[1] - a[1] * b[0] > 0., ccw);
    }
}
fn arc(ccw: bool) -> SketchPlacementRecipe {
    SketchPlacementRecipe::arc_slot([2., 3.], [[12., 3.], [2., 13.]], 2., ccw).unwrap()
}
fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
#[test]
fn preview_refuses_invalid_options_and_excessive_native_sampling() {
    let recipe = arc(true);
    for deflection in [0., -1., f64::NAN, f64::INFINITY, f64::MIN_POSITIVE] {
        assert!(sample_placement_preview(&recipe, options(deflection)).is_err());
    }
    for maximum_curve_points in [0, 3, u32::MAX] {
        let options = SketchSamplingOptionsV1 {
            working_scale: 1.,
            deflection: 0.1,
            maximum_curve_points,
        };
        assert!(sample_placement_preview(&recipe, options).is_err());
    }
}
#[test]
fn preview_refuses_malformed_recipe_indices() {
    let mut recipe = arc(true);
    recipe.members[0].geometry = SketchPlacementGeometry::Path(SketchPathMember::Line([0, 999]));
    assert!(
        sample_placement_preview(&recipe, options(0.1))
            .unwrap_err()
            .contains("999")
    );
}

#[test]
fn circle_preview_is_closed_and_matches_the_canonical_circle_without_mutation() {
    let recipe = SketchPlacementRecipe::circle([3., -4.], 5.).unwrap();
    let original = recipe.clone();
    let curves = sample_placement_preview(&recipe, options(0.01)).unwrap();
    assert_eq!(recipe, original);
    assert_eq!(curves.len(), 1);
    assert_eq!(curves[0].member_index, 0);
    assert!(!curves[0].construction);
    let samples = curve_points(&curves[0]);
    assert!(distance(*samples.first().unwrap(), *samples.last().unwrap()) < 1e-12);
    for sample in samples {
        assert!((distance(*sample, [3., -4.]) - 5.).abs() < 1e-12);
    }
    verify_arc(&curves[0], [3., -4.], 5., true);
}

#[test]
fn unequal_arc_radii_are_solved_before_sampling_without_changing_the_recipe() {
    let recipe = SketchPlacementRecipe::arc([0., 0.], [[5., 0.], [0., 2.]], true).unwrap();
    let before = recipe.clone();
    let curves = sample_placement_preview(&recipe, options(0.01)).unwrap();
    assert_eq!(recipe, before);
    assert_eq!(curves.len(), 1);
    assert!(curve_points(&curves[0]).len() > 2);
    assert_ne!(curve_points(&curves[0])[0], recipe.points[1]);
}
#[test]
fn preview_refuses_failed_solve_and_circular_postconditions() {
    use crate::tests::model_compat::sketch::{CircumcircleOptions, SketchCircularPlacementCheck};
    let mut circle = SketchPlacementRecipe::circle([0., 0.], 2.).unwrap();
    circle.circular_checks.push(SketchCircularPlacementCheck {
        member: 0,
        cap_members: None,
        points: [[5., 0.], [0., 5.], [-5., 0.]],
        options: CircumcircleOptions {
            maximum_point_residual: 0.,
        },
    });
    assert!(
        sample_placement_preview(&circle, options(0.01))
            .unwrap_err()
            .contains("verification")
    );
    let mut arc = SketchPlacementRecipe::arc([0., 0.], [[5., 0.], [0., 2.]], true).unwrap();
    arc.points[0] = [-f64::MAX, 0.];
    arc.points[1] = [f64::MAX, 0.];
    assert!(
        sample_placement_preview(&arc, options(0.01))
            .unwrap_err()
            .contains("preview solve")
    );
}

#[test]
fn preview_respects_the_owner_iteration_limit_and_can_recover_with_its_normal_policy() {
    use crate::tests::placement_sampling::sample_placement_preview_with_policy;
    use oblikovati_solve::nonlinear::SolveOptions;
    let recipe = SketchPlacementRecipe::arc([0., 0.], [[5., 0.], [0., 2.]], true).unwrap();
    let limited = SolveOptions {
        max_iterations: 1,
        ..Default::default()
    };
    let error = sample_placement_preview_with_policy(&recipe, options(0.01), limited).unwrap_err();
    assert!(error.contains("IterationLimit"), "{error}");
    assert!(
        sample_placement_preview_with_policy(&recipe, options(0.01), Default::default()).is_ok()
    );
}

#[test]
fn ellipse_preview_is_closed_and_uses_the_native_analytic_frame() {
    let recipe = SketchPlacementRecipe::ellipse([3., 4.], [0.6, 0.8], [5., 2.]).unwrap();
    let before = recipe.clone();
    let curves = sample_placement_preview(&recipe, options(0.01)).unwrap();
    assert_eq!(recipe, before);
    assert_eq!(curves.len(), 1);
    let curve = &curves[0];
    assert_eq!(curve.member_index, 0);
    assert!(!curve.construction);
    assert!(
        distance(
            *curve_points(curve).first().unwrap(),
            *curve_points(curve).last().unwrap()
        ) < 1e-12
    );
    for point in curve_points(curve) {
        let x = point[0] - 3.;
        let y = point[1] - 4.;
        let major = (0.6 * x + 0.8 * y) / 5.;
        let minor = (-0.8 * x + 0.6 * y) / 2.;
        assert!((major * major + minor * minor - 1.).abs() < 1e-12);
    }
    let fine = sample_placement_preview(&recipe, options(0.001)).unwrap();
    assert!(curve_points(&fine[0]).len() > curve_points(curve).len());
}

#[test]
fn off_radius_arc_slot_cursor_keeps_four_nondegenerate_boundary_arcs() {
    let recipe =
        SketchPlacementRecipe::arc_slot([0., 0.], [[10., 0.], [5., 5.]], 2., true).unwrap();
    let curves = sample_placement_preview(&recipe, options(0.01)).unwrap();
    assert_eq!(curves.len(), 4);
    for curve in &curves {
        assert!(curve_points(curve).len() > 2);
        assert!(
            distance(
                *curve_points(curve).first().unwrap(),
                *curve_points(curve).last().unwrap()
            ) > 0.1
        );
    }
}

#[test]
fn three_point_slot_preview_checks_solved_centerline_and_rejects_wrong_caps() {
    use crate::tests::model_compat::sketch::{CircumcircleOptions, SketchCircularPlacementCheck};
    let mut recipe =
        SketchPlacementRecipe::arc_slot([0., 0.], [[5., 0.], [0., 5.]], 2., true).unwrap();
    recipe.circular_checks.push(SketchCircularPlacementCheck {
        member: 0,
        cap_members: Some([3, 1]),
        points: [[5., 0.], [3., 4.], [0., 5.]],
        options: CircumcircleOptions {
            maximum_point_residual: 1e-9,
        },
    });
    assert_eq!(
        sample_placement_preview(&recipe, options(0.01))
            .unwrap()
            .len(),
        4
    );
    recipe.circular_checks[0].cap_members = Some([1, 3]);
    assert!(
        sample_placement_preview(&recipe, options(0.01))
            .unwrap_err()
            .contains("displacement")
    );
    recipe.circular_checks[0].cap_members = Some([3, 99]);
    assert!(sample_placement_preview(&recipe, options(0.01)).is_err());
}

fn curve_points(member: &PlacementPreviewMember) -> &[[f64; 2]] {
    let SketchDisplayPrimitive::Curve(points) = &member.primitive else {
        panic!("expected curve samples, got {:?}", member.primitive)
    };
    points
}

#[test]
fn point_preview_retains_position_and_is_a_marker_instead_of_a_curve() {
    for position in [[0., 0.], [3., -4.], [-20., 30.], [0.125, 100.]] {
        let recipe = SketchPlacementRecipe::point(position).unwrap();
        let before = recipe.clone();
        let sampled = sample_placement_preview(&recipe, options(0.01)).unwrap();
        assert_eq!(recipe, before);
        assert_eq!(
            sampled,
            vec![PlacementPreviewMember {
                centerline: false,
                center_point: false,
                member_index: 0,
                construction: false,
                primitive: SketchDisplayPrimitive::Point(position),
            }]
        );
        assert_eq!(
            sampled,
            sample_placement_preview(&recipe, options(0.001)).unwrap()
        );
    }
}

#[test]
fn point_and_curve_members_keep_shared_positions_and_authored_order() {
    use crate::tests::model_compat::sketch::SketchPlacementMember;
    let mut recipe = SketchPlacementRecipe::point([3., -4.]).unwrap();
    recipe.points.push([8., -4.]);
    recipe.members.push(SketchPlacementMember {
        centerline: false,
        geometry: SketchPlacementGeometry::Path(SketchPathMember::Line([0, 1])),
        construction: true,
    });
    let sampled = sample_placement_preview(&recipe, options(0.01)).unwrap();
    assert_eq!(sampled.len(), 2);
    assert_eq!(
        sampled[0].primitive,
        SketchDisplayPrimitive::Point([3., -4.])
    );
    assert_eq!(sampled[1].member_index, 1);
    assert!(sampled[1].construction);
    assert_eq!(
        sampled[1].primitive,
        SketchDisplayPrimitive::Curve(recipe.points)
    );
}

#[test]
fn chain_preview_displays_every_committable_segment_including_explicit_closure() {
    let points = [[3., -4.], [9., -4.], [9., 4.], [-2., 4.], [-2., -1.]];
    for closed in [false, true] {
        let recipe = SketchPlacementRecipe::line_chain(&points, closed).unwrap();
        let sampled = sample_placement_preview(&recipe, options(0.01)).unwrap();
        assert_eq!(
            sampled.len(),
            if closed {
                points.len()
            } else {
                points.len() - 1
            }
        );
        for (index, member) in sampled.iter().enumerate() {
            assert_eq!(member.member_index, index);
            assert!(!member.construction);
            assert_eq!(
                curve_points(member),
                &[points[index], points[(index + 1) % points.len()]]
            );
        }
    }
}

#[test]
fn resolved_preview_samples_only_requested_members_in_the_supplied_order() {
    use crate::tests::martensite_compat::planar_curve::sketch::sample_sketch_preview_members;
    use crate::tests::model_compat::sketch::{Sketch2D, SketchEntityId as Id};
    let mut geometry = Sketch2D::default();
    geometry.add_point(Id(1), [2.0, 3.0]).unwrap();
    geometry.add_point(Id(2), [6.0, 3.0]).unwrap();
    geometry.add_line(Id(3), [Id(1), Id(2)]).unwrap();
    geometry.add_circle(Id(4), Id(1), 2.0).unwrap();
    geometry.set_curve_construction(&[Id(3)], true).unwrap();
    let original = geometry.clone();
    let members = sample_sketch_preview_members(&geometry, &[Id(2), Id(3)], options(0.01)).unwrap();
    assert_eq!(members.len(), 2);
    assert_eq!(
        members[0].primitive,
        SketchDisplayPrimitive::Point([6.0, 3.0])
    );
    assert_eq!(
        members[1].primitive,
        SketchDisplayPrimitive::Curve(vec![[2.0, 3.0], [6.0, 3.0]])
    );
    assert!(!members[0].construction);
    assert!(members[1].construction);
    assert_eq!(
        members
            .iter()
            .map(|member| member.member_index)
            .collect::<Vec<_>>(),
        [0, 1]
    );
    assert_eq!(geometry, original);
    assert!(
        sample_sketch_preview_members(&geometry, &[Id(99)], options(0.01))
            .unwrap_err()
            .contains("preview member 0")
    );
    assert!(sample_sketch_preview_members(&geometry, &[Id(1)], options(0.0)).is_err());
}

#[test]
fn preview_retains_independent_axis_roles_and_effective_construction() {
    let mut recipe = SketchPlacementRecipe::line_chain(&[[0., 0.], [4., 3.]], false).unwrap();
    recipe.members[0].centerline = true;
    recipe.members[0].construction = true;
    let sampled = sample_placement_preview(&recipe, options(0.01)).unwrap();
    assert_eq!(sampled.len(), 1);
    assert!(sampled[0].centerline && sampled[0].construction);
}
#[test]
fn preview_declines_an_axis_role_on_non_line_geometry() {
    let mut recipe = SketchPlacementRecipe::circle([0.; 2], 2.).unwrap();
    recipe.members[0].centerline = true;
    assert!(
        sample_placement_preview(&recipe, options(0.01))
            .unwrap_err()
            .contains("expected a line")
    );
}

#[test]
fn resolved_point_preview_retains_explicit_and_implicit_center_roles() {
    use crate::tests::martensite_compat::planar_curve::sketch::sample_sketch_preview_members;
    use crate::tests::model_compat::sketch::{Sketch2D, SketchEntityId as Id};
    let mut geometry = Sketch2D::default();
    for (index, position) in [[0., 0.], [1., 0.], [1., 1.], [3., 3.]]
        .into_iter()
        .enumerate()
    {
        geometry.add_point(Id(index as u64 + 1), position).unwrap();
    }
    geometry.set_center_point(Id(4), true).unwrap();
    geometry.add_circle(Id(5), Id(1), 2.).unwrap();
    geometry
        .add_arc(Id(6), Id(2), [Id(1), Id(3)], true)
        .unwrap();
    let members =
        sample_sketch_preview_members(&geometry, &[Id(1), Id(2), Id(3), Id(4)], options(0.01))
            .unwrap();
    assert_eq!(
        members
            .iter()
            .map(|member| member.center_point)
            .collect::<Vec<_>>(),
        [true, true, false, true]
    );
}
