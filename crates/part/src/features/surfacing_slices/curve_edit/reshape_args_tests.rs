// SPDX-License-Identifier: GPL-2.0-only
//! The operations that change or copy one curve, through `features.add`.
use super::super::wire_tests::{
    add_curve, assert_near, assert_saved, curves, edit, ends, newest, refusal, with_curve,
};
use crate::features::test_args_fixture::{Fixture, chosen, fixture, selected};
use serde_json::{Value, json};

const LINE: [[f64; 3]; 2] = [[0.0; 3], [1.0, 0.0, 0.0]];

fn part_with_line() -> (Fixture, Value) {
    let mut part = fixture();
    let line = add_curve(&mut part, &LINE);
    (part, line)
}

#[test]
fn more_points_extend_the_selected_end() {
    let (mut part, line) = part_with_line();
    let more = json!({ "points": [[-2.0, 1.0, 0.0]], "end": "start" });
    edit(&mut part, &line, "addPoints", more);
    let [start, end] = ends(&curves(&part)[0]);
    assert_near(start, [-2.0, 1.0, 0.0]);
    assert_near(end, LINE[1]);
    assert_saved(&part);
}

#[test]
fn a_stretch_moves_one_end_and_replaces_the_source() {
    let (mut part, line) = part_with_line();
    let more = json!({ "position": [2.0, 0.0, 0.0], "keepOriginals": false });
    edit(&mut part, &line, "stretch", more);
    assert_near(ends(&curves(&part)[0])[0], LINE[0]);
    assert_near(ends(&curves(&part)[0])[1], [2.0, 0.0, 0.0]);
    assert_eq!(part.body_count(), 1, "the new curve takes the place");
    assert_eq!(part.shown("operation"), chosen("Stretch"));
    assert_eq!(part.shown("fixedEnd"), chosen("Locked"));
    assert_saved(&part);
}

#[test]
fn a_copy_of_an_isoparametric_curve_follows_the_surface() {
    let mut part = fixture();
    let body = part.add_surface(0.0, 1.0);
    let face = body.replace("body:", "#");
    let key = json!({ "referenceKey": format!("iso:u:0.5:{face}") });
    edit(&mut part, &key, "duplicate", json!({}));
    for end in ends(&curves(&part)[0]) {
        let on_edge = end[1].abs() < 1e-6 || (end[1] - 6.0).abs() < 1e-6 || end[0].abs() < 1e-6;
        assert!(on_edge || (end[0] - 6.0).abs() < 1e-6, "{end:?}");
    }
    assert_near(curves(&part)[0].eval(0.5), [3.0, 3.0, 1.0]);
    assert_eq!(part.body_count(), 2, "the surface and the free curve");
    assert_saved(&part);
}

#[test]
fn a_fit_joins_a_chain_of_curves() {
    let (mut part, line) = part_with_line();
    let next = add_curve(&mut part, &[LINE[1], [3.0, 0.0, 0.0]]);
    let more = json!({ "moreCurves": [next], "degree": 2, "spans": 1 });
    edit(&mut part, &line, "fit", more);
    let fitted = curves(&part).remove(0);
    assert_eq!(fitted.degree, 2);
    assert_near(ends(&fitted)[1], [3.0, 0.0, 0.0]);
    assert_saved(&part);
}

#[test]
fn rails_get_the_ends_of_a_scaled_profile() {
    let (mut part, line) = part_with_line();
    let rail1 = add_curve(&mut part, &[[0.0, 2.0, 0.0], [0.0, 2.0, 4.0]]);
    let rail2 = add_curve(&mut part, &[[2.0, 2.0, 0.0], [2.0, 2.0, 4.0]]);
    let more = json!({ "rail1": rail1, "rail2": rail2, "param1": 0.5, "param2": 0.5,
        "transform": "rotateScale" });
    edit(&mut part, &line, "transformToRails", more);
    let [start, end] = ends(&curves(&part)[0]);
    assert_near(start, [0.0, 2.0, 2.0]);
    assert_near(end, [2.0, 2.0, 2.0]);
    assert_eq!(part.shown("transform"), chosen("Rotate_Scale"));
    assert_ne!(part.shown("rail2"), selected([]));
    assert_saved(&part);
}

#[test]
fn a_new_feature_is_a_source_of_the_next_edit() {
    let (mut part, line) = part_with_line();
    edit(&mut part, &line, "duplicate", json!({}));
    let copy = newest(&part);
    edit(
        &mut part,
        &copy,
        "stretch",
        json!({ "position": [3.0, 0.0, 0.0] }),
    );
    assert_near(ends(&curves(&part)[0])[1], [3.0, 0.0, 0.0]);
}

#[test]
fn a_wrong_value_is_refused_by_its_name() {
    let (mut part, line) = part_with_line();
    let rail = add_curve(&mut part, &[[0.0, 2.0, 0.0], [0.0, 2.0, 4.0]]);
    let wrong = [
        ("stretch", json!({}), "position"),
        ("stretch", json!({ "position": [1.0, 2.0] }), "position"),
        (
            "stretch",
            json!({ "position": [2.0, 0.0, 0.0], "fixedEnd": "free" }),
            "free",
        ),
        ("addPoints", json!({ "points": [] }), "point"),
        ("fit", json!({ "spans": 65 }), "65"),
        (
            "transformToRails",
            json!({ "rail1": rail, "rail2": rail, "param1": 1.5 }),
            "1.5",
        ),
        (
            "transformToRails",
            json!({ "rail1": rail, "rail2": line }),
            "a curve that is different from the changed curve",
        ),
        (
            "duplicate",
            json!({ "keepOriginals": true }),
            "keepOriginals",
        ),
    ];
    for (operation, more, expected) in wrong {
        let said = refusal(&mut part, with_curve(&line, operation, more));
        assert!(said.contains(expected), "{operation}: {said}");
    }
}
