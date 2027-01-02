// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    super::achieved::result_lines,
    wire_tests::{add_curve, edit},
};
use crate::features::test_args_fixture::fixture;
use serde_json::json;

/// The profile is 1 cm long, and its rails are 2 cm from each other.
#[test]
fn the_user_sees_the_gap_that_the_transform_type_leaves() {
    for (transform, expected) in [
        ("translate", vec!["Gap at the second rail: 10 mm"]),
        ("rotate", vec!["Gap at the second rail: 10 mm"]),
        ("rotateScale", vec![]),
    ] {
        let mut part = fixture();
        let line = add_curve(&mut part, &[[0.0; 3], [1.0, 0.0, 0.0]]);
        let [rail1, rail2] =
            [0.0, 2.0].map(|x| add_curve(&mut part, &[[x, 2.0, 0.0], [x, 2.0, 4.0]]));
        let more = json!({ "rail1": rail1, "rail2": rail2, "transform": transform });
        edit(&mut part, &line, "transformToRails", more);
        let id = part.doc.features().features().last().unwrap().id();
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        assert_eq!(
            result_lines(&part.doc, &evaluated, id),
            expected,
            "{transform}"
        );
    }
}
