// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::align_rebuild::{detach_curve, detach_patch};

const TOL: f64 = 1e-9;

fn recipe(blend_bias: Option<f64>) -> AttachRecipe {
    AttachRecipe {
        position: 0.05,
        blend_bias,
        insert_spans: false,
    }
}

fn cubic(points: [[f64; 3]; 4]) -> NurbsCurve3D {
    NurbsCurve3D::from_cvs(3, points.to_vec(), None).unwrap()
}

fn bend() -> NurbsCurve3D {
    cubic([[0.0; 3], [1.0, 2.0, 0.0], [3.0, 2.0, 1.0], [4.0, 0.0, 0.0]])
}

/// A curve from (4, 0.02, 0) that goes away from the end of [`bend`].
fn next() -> NurbsCurve3D {
    cubic([
        [4.0, 0.02, 0.0],
        [5.0, -1.0, 0.0],
        [6.0, 1.0, 0.0],
        [8.0, 0.0, 0.0],
    ])
}

/// The jump of the derivatives 0, 1 and 2 at the joint, relative to their size.
fn jumps(curve: &NurbsCurve3D, joint: f64) -> [f64; 3] {
    let step = 1e-9;
    let [before, after] = [-step, step].map(|s| curve.derivatives(joint + s, 2));
    std::array::from_fn(|n| vec3::dist(before[n], after[n]) / (1.0 + vec3::norm(before[n])))
}

fn joint_of(first: &NurbsCurve3D, second: &NurbsCurve3D) -> f64 {
    let [a, b] = [first, second].map(|curve| curve.arc_length(ARC_STEPS));
    a / (a + b)
}

#[test]
fn a_connection_goes_through_the_middle_of_the_gap() {
    let one = attach_curves(&bend(), &next(), recipe(None)).unwrap();
    let at = one.eval(joint_of(&bend(), &next()));
    assert!(vec3::dist(at, [4.0, 0.01, 0.0]) < TOL, "{at:?}");
    assert_eq!(one.eval(0.0), [0.0; 3]);
    assert!(vec3::dist(one.eval(1.0), [8.0, 0.0, 0.0]) < TOL);
    assert_eq!(one.control_points.len(), 7);
}

/// The joint is at the nearest ends in each combination of the directions.
#[test]
fn the_direction_of_the_sources_has_no_effect_on_the_joint() {
    for (a, b) in [
        (reverse_curve(&bend()), next()),
        (bend(), reverse_curve(&next())),
        (next(), bend()),
        (reverse_curve(&bend()), reverse_curve(&next())),
    ] {
        let one = attach_curves(&a, &b, recipe(None)).unwrap();
        let mut ends = [one.eval(0.0)[0], one.eval(1.0)[0]];
        ends.sort_by(f64::total_cmp);
        assert!(
            ends[0].abs() < TOL && (ends[1] - 8.0).abs() < TOL,
            "{ends:?}"
        );
    }
}

#[test]
fn a_blend_has_a_continuous_curvature_and_the_bias_moves_it() {
    let joint = joint_of(&bend(), &next());
    let pole = |bias: f64| {
        let one = attach_curves(&bend(), &next(), recipe(Some(bias))).unwrap();
        let jumps = jumps(&one, joint);
        assert!(jumps.iter().all(|jump| *jump < 1e-6), "{bias}: {jumps:?}");
        assert_eq!(one.degree, 3);
        one.control_points[2]
    };
    let [first, middle, second] = [-1.0, 0.0, 1.0].map(pole);
    assert!(vec3::dist(middle, vec3::lerp(first, second, 0.5)) < TOL);
    assert!(vec3::dist(first, second) > 0.1);
}

/// Both objects continue the other one, thus a blend changes nothing.
#[test]
fn a_blend_of_the_halves_of_a_curve_is_the_curve() {
    let whole = cubic([[0.0; 3], [1.0, 3.0, 0.0], [3.0, 3.0, 0.0], [4.0, 0.0, 0.0]]);
    let halves = detach_curve(&whole, 0.5).unwrap();
    for bias in [-1.0, 0.3, 1.0] {
        let one = attach_curves(&halves[0], &halves[1], recipe(Some(bias))).unwrap();
        for step in 0..=10 {
            let at = f64::from(step) / 10.0;
            assert!(
                vec3::dist(one.eval(at), whole.eval(at)) < TOL,
                "{bias} {at}"
            );
        }
    }
}

#[test]
fn inserted_spans_keep_the_far_part_of_a_blend() {
    let mut near = recipe(Some(0.0));
    near.insert_spans = true;
    let one = attach_curves(&bend(), &next(), near).unwrap();
    let joint = joint_of(&bend(), &next());
    assert!(jumps(&one, joint).iter().all(|jump| *jump < 1e-6));
    let count = |recipe| {
        attach_curves(&bend(), &next(), recipe)
            .unwrap()
            .control_points
            .len()
    };
    assert_eq!(count(near), count(recipe(Some(0.0))) + 2);
}

#[test]
fn a_gap_above_the_position_is_refused() {
    let mut narrow = recipe(None);
    narrow.position = 0.01;
    let error = attach_curves(&bend(), &next(), narrow).unwrap_err();
    assert!(error.contains("gap exceeds Position"), "{error}");
    assert!(error.contains("0.2000 mm"), "{error}");
    narrow.position = 0.02;
    assert!(attach_curves(&bend(), &next(), narrow).is_ok());
}

#[test]
fn values_outside_their_range_are_refused() {
    let mut wide = recipe(None);
    wide.position = 1.5;
    assert!(
        attach_curves(&bend(), &next(), wide)
            .unwrap_err()
            .contains("Position")
    );
    let error = attach_curves(&bend(), &next(), recipe(Some(1.5))).unwrap_err();
    assert!(error.contains("Blend Bias"), "{error}");
}

#[test]
fn lines_connect_but_do_not_blend() {
    let a = NurbsCurve3D::line([0.0; 3], [2.0, 0.0, 0.0]);
    let b = NurbsCurve3D::line([2.0, 0.0, 0.0], [2.0, 3.0, 0.0]);
    let one = attach_curves(&a, &b, recipe(None)).unwrap();
    assert_eq!(
        one.control_points,
        [[0.0; 3], [2.0, 0.0, 0.0], [2.0, 3.0, 0.0]]
    );
    let error = attach_curves(&a, &b, recipe(Some(0.0))).unwrap_err();
    assert!(error.contains("Connect"), "{error}");
}

#[test]
fn a_closed_curve_has_no_end_to_join() {
    let ring = cubic([[0.0; 3], [3.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0; 3]]);
    let error = attach_curves(&ring, &bend(), recipe(None)).unwrap_err();
    assert!(error.contains("two ends"), "{error}");
}

/// A quarter circle and a line along its tangent keep their exact shapes.
#[test]
fn a_rational_arc_keeps_its_shape() {
    let weight = std::f64::consts::FRAC_1_SQRT_2;
    let points = vec![[2.0, 0.0, 0.0], [2.0, 2.0, 0.0], [0.0, 2.0, 0.0]];
    let arc = NurbsCurve3D::from_cvs(2, points, Some(vec![2.0, 2.0 * weight, 2.0])).unwrap();
    let line = NurbsCurve3D::line([0.0, 2.0, 0.0], [-3.0, 2.0, 0.0]);
    let one = attach_curves(&line, &arc, recipe(None)).unwrap();
    let joint = joint_of(&line, &arc);
    for step in 1..=10 {
        let at = one.eval(joint + (1.0 - joint) * f64::from(step) / 10.0);
        assert!((vec3::norm(at) - 2.0).abs() < TOL, "{at:?}");
    }
}

/// A curved sheet over [0, 6] x [0, 4] with two spans in U.
fn sheet() -> NurbsSurfacePatch {
    let row = |x: f64, z: f64| vec![[x, 0.0, z], [x, 2.0, z + 1.0], [x, 4.0, z]];
    let grid = vec![
        row(0.0, 0.0),
        row(1.0, 1.0),
        row(3.0, -1.0),
        row(5.0, 1.0),
        row(6.0, 0.0),
    ];
    let u_knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let v_knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 2, u_knots, v_knots, grid, None).unwrap()
}

fn assert_on_sheet(one: &NurbsSurfacePatch, joint: f64) {
    let whole = sheet();
    for (iu, iv) in (0..=10).flat_map(|iu| (0..=4).map(move |iv| (iu, iv))) {
        let (u, v) = (f64::from(iu) / 10.0, f64::from(iv) / 4.0);
        let on_part = match u <= 0.5 {
            true => 2.0 * u * joint,
            false => joint + (2.0 * u - 1.0) * (1.0 - joint),
        };
        let gap = vec3::dist(whole.eval(u, v), one.eval(on_part, v));
        assert!(gap < TOL, "{u} {v}: {gap}");
    }
}

#[test]
fn the_pieces_of_a_sheet_become_the_sheet_again() {
    let pieces = detach_patch(&sheet(), false, 0.5).unwrap();
    let joint = {
        let lengths = [&pieces[0], &pieces[1]].map(|piece| side_length(piece).unwrap());
        lengths[0] / (lengths[0] + lengths[1])
    };
    let one = attach_patches(&pieces[0], &pieces[1], recipe(None)).unwrap();
    assert_on_sheet(&one, joint);
    let curve = detach_curve(&bend(), 0.5).unwrap();
    let whole = attach_curves(&curve[0], &curve[1], recipe(None)).unwrap();
    let joint = joint_of(&curve[0], &curve[1]);
    for step in 0..=5 {
        let ratio = f64::from(step) / 5.0;
        let on_first = vec3::dist(whole.eval(ratio * joint), bend().eval(0.5 * ratio));
        let after = joint + ratio * (1.0 - joint);
        let on_second = vec3::dist(whole.eval(after), bend().eval(0.5 + 0.5 * ratio));
        assert!(
            on_first < TOL && on_second < TOL,
            "{ratio}: {on_first} {on_second}"
        );
    }
}

/// Each edge of the second patch can be at the joint, and in each direction.
#[test]
fn a_turned_patch_does_not_twist_the_result() {
    let pieces = detach_patch(&sheet(), false, 0.5).unwrap();
    let area = |patch: &NurbsSurfacePatch| patch.eval(0.75, 0.25);
    let expected = attach_patches(&pieces[0], &pieces[1], recipe(None)).unwrap();
    for turn in turns(&pieces[1]).unwrap() {
        for second in [turn.clone(), reversed_v(&turn).unwrap()] {
            let one = attach_patches(&pieces[0], &second, recipe(None)).unwrap();
            assert!(vec3::dist(area(&one), area(&expected)) < TOL);
            let normals = [&one, &pieces[0]].map(|patch| patch.normal(0.0, 0.5).unwrap());
            assert!(vec3::dot(normals[0], normals[1]) > 0.999);
        }
    }
}

#[test]
fn a_blend_of_patches_has_a_continuous_curvature() {
    let mut second = detach_patch(&sheet(), false, 0.5).unwrap().remove(1);
    let first = detach_patch(&sheet(), false, 0.5).unwrap().remove(0);
    second
        .cv_grid
        .iter_mut()
        .skip(1)
        .flatten()
        .for_each(|p| p[2] += 1.0);
    let one = attach_patches(&first, &second, recipe(Some(0.0))).unwrap();
    let lengths = [&first, &second].map(|piece| side_length(piece).unwrap());
    let joint = lengths[0] / (lengths[0] + lengths[1]);
    for iv in 0..one.poles_v() {
        let turned = transpose_patch(&one).unwrap();
        let column = extract_u_boundary(&turned, iv).unwrap();
        let jumps = jumps(&column, joint);
        assert!(jumps.iter().all(|jump| *jump < 1e-6), "{jumps:?}");
    }
}

#[test]
fn patches_with_a_gap_are_refused() {
    let mut second = detach_patch(&sheet(), false, 0.5).unwrap().remove(1);
    let first = detach_patch(&sheet(), false, 0.5).unwrap().remove(0);
    second
        .cv_grid
        .iter_mut()
        .flatten()
        .for_each(|p| p[0] += 0.1);
    let error = attach_patches(&first, &second, recipe(None)).unwrap_err();
    assert!(error.contains("gap exceeds Position"), "{error}");
}

/// The weights along the joint have different ratios, thus no factor makes them equal.
#[test]
fn different_weights_along_the_joint_are_refused() {
    let pieces = detach_patch(&sheet(), false, 0.5).unwrap();
    let mut second = pieces[1].clone();
    let mut weights = vec![vec![1.0; second.poles_v()]; second.poles_u()];
    weights[0][1] = 1.5;
    second.weights = Some(weights);
    let mut wide = recipe(None);
    wide.position = 1.0;
    let error = attach_patches(&pieces[0], &second, wide).unwrap_err();
    assert!(error.contains("one ratio"), "{error}");
}
