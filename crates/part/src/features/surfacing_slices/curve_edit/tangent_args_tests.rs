// SPDX-License-Identifier: GPL-2.0-only
//! Project Tangent through `features.add`.
use super::super::wire_tests::{
    add_curve, assert_near, assert_saved, curves, edit, ends, recipe, refusal, with_curve,
};
use crate::{
    feature::surfacing_feature::{CurveEditRecipe, CurveReshape},
    features::test_args_fixture::{Fixture, ON, chosen, fixture},
    vec3,
};
use serde_json::{Value, json};

/// A flat surface at Z = 1, and a line that ends on it.
fn part_with_contact() -> (Fixture, Value, String) {
    let mut part = fixture();
    let surface = part.add_surface(0.0, 1.0).replace("body:", "#");
    let line = add_curve(&mut part, &[[3.0, 3.0, 4.0], [2.0, 3.0, 1.0]]);
    (part, line, surface)
}

#[test]
fn a_line_gets_four_points_and_a_tangent_in_the_surface() {
    let (mut part, line, surface) = part_with_contact();
    let more = json!({ "surface": surface, "keepTangentLength": true });
    edit(&mut part, &line, "projectTangent", more);
    let made = curves(&part).remove(0);
    assert_eq!(made.control_points.len(), 4);
    assert_near(ends(&made)[1], [2.0, 3.0, 1.0]);
    let last = vec3::sub(made.control_points[3], made.control_points[2]);
    assert!(
        last[2].abs() < 1e-9 && vec3::dist(last, [0.0; 3]) > 0.1,
        "{last:?}"
    );
    assert_eq!(part.shown("keepTangentLength"), ON);
    assert_eq!(part.shown("tangentAlign"), chosen("Normal"));
    assert_saved(&part);
}

#[test]
fn all_options_go_into_the_recipe() {
    let (mut part, line, surface) = part_with_contact();
    let more = json!({ "surface": surface, "matchCurvature": true, "tangentAlign": "u",
        "tangentScale": "0.5", "rotation": ["0 deg", "0 deg", "90 deg"], "reverse": true,
        "region": "global", "contactTolerance": "0.02 mm", "parameter": 0.1 });
    edit(&mut part, &line, "projectTangent", more);
    let CurveEditRecipe::Reshape {
        reshape: CurveReshape::ProjectTangent { options },
    } = recipe(&part)
    else {
        panic!("expected Project Tangent");
    };
    assert!(options.match_curvature && options.reverse && options.is_global);
    assert!((options.rotation[2] - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
    assert!((options.contact_tolerance - 0.002).abs() < 1e-12);
    assert_eq!([options.tangent_scale, options.parameter], [0.5, 0.1]);
    assert_eq!(
        part.shown("rotationZ"),
        crate::features::spec::expr_val(90.0, "deg")
    );
}

#[test]
fn two_crossing_curves_are_a_target() {
    let (mut part, line, surface) = part_with_contact();
    let first = add_curve(&mut part, &[[0.0, 3.0, 1.0], [4.0, 3.0, 1.0]]);
    let second = add_curve(&mut part, &[[2.0, 0.0, 1.0], [2.0, 5.0, 1.0]]);
    let more = json!({ "targetCurves": [first, second] });
    edit(&mut part, &line, "projectTangent", more);
    assert_near(ends(&curves(&part)[0])[1], [2.0, 3.0, 1.0]);
    let both = json!({ "targetCurves": [first, second], "surface": surface });
    let said = refusal(&mut part, with_curve(&line, "projectTangent", both));
    assert!(said.contains("targetCurves"), "{said}");
}

#[test]
fn an_end_beside_the_surface_is_refused() {
    let (mut part, _, surface) = part_with_contact();
    let away = add_curve(&mut part, &[[3.0, 3.0, 4.0], [2.0, 3.0, 1.1]]);
    let more = json!({ "surface": surface });
    let said = refusal(&mut part, with_curve(&away, "projectTangent", more));
    assert!(said.contains("does not touch"), "{said}");
}
