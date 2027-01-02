// SPDX-License-Identifier: GPL-2.0-only
//! The operations that cut a curve, through `features.add`.
use super::super::wire_tests::{
    add_curve, assert_near, assert_saved, curves, edit, ends, refusal, with_curve,
};
use crate::features::test_args_fixture::{Fixture, chosen, fixture};
use serde_json::{Value, json};

fn part_with_line() -> (Fixture, Value) {
    let mut part = fixture();
    let line = add_curve(&mut part, &[[-1.0, 0.0, 0.0], [3.0, 0.0, 0.0]]);
    (part, line)
}

/// The X value of the end of each piece.
fn cuts(part: &Fixture) -> Vec<f64> {
    curves(part).iter().map(|piece| ends(piece)[1][0]).collect()
}

fn assert_cuts(part: &Fixture, wanted: &[f64]) {
    let read = cuts(part);
    let is_same = |(a, b): (&f64, &f64)| (a - b).abs() < 1e-6;
    let same = read.len() == wanted.len() && read.iter().zip(wanted).all(is_same);
    assert!(same, "{read:?}, expected {wanted:?}");
}

#[test]
fn a_plane_divides_the_curve() {
    let (mut part, line) = part_with_line();
    let more = json!({ "plane": "origin/plane/yz", "keepOriginals": false });
    edit(&mut part, &line, "section", more);
    assert_cuts(&part, &[0.0, 3.0]);
    assert_eq!(part.body_count(), 1, "the pieces take the place");
    assert_eq!(part.shown("operation"), chosen("Section"));
    assert_eq!(part.shown("criterion"), chosen("Geometry"));
    assert_saved(&part);
}

#[test]
fn a_trim_keeps_the_pieces_of_its_cutters() {
    let (mut part, line) = part_with_line();
    let cutter = |part: &mut Fixture, x: f64| add_curve(part, &[[x, -1.0, 0.0], [x, 1.0, 0.0]]);
    let cutters = [cutter(&mut part, 0.0), cutter(&mut part, 2.0)];
    let more = json!({ "cutters": cutters, "keptPieces": [0, 2] });
    edit(&mut part, &line, "trim", more);
    assert_cuts(&part, &[0.0, 3.0]);
    assert_saved(&part);
    let plane = json!({ "plane": "origin/plane/yz", "keep": "end" });
    edit(&mut part, &line, "trim", plane);
    assert_near(ends(&curves(&part)[0])[0], [0.0; 3]);
    assert_eq!(part.shown("sectionMode"), chosen("Trim"));
    let both = json!({ "cutter": cutters[0], "cutters": cutters, "keep": "end" });
    let said = refusal(&mut part, with_curve(&line, "trim", both));
    assert!(said.contains("cutters"), "{said}");
}

#[test]
fn each_rule_gives_its_cuts() {
    let (mut part, line) = part_with_line();
    let rules = [
        (
            json!({ "criterion": "parameter", "count": 4 }),
            vec![0.0, 1.0, 2.0, 3.0],
        ),
        (
            json!({ "criterion": "parameter", "parameters": [0.25] }),
            vec![0.0, 3.0],
        ),
        (
            json!({ "criterion": "distance", "distance": "15 mm", "repeat": 2 }),
            vec![0.5, 2.0, 3.0],
        ),
    ];
    for (rule, wanted) in rules {
        edit(&mut part, &line, "section", rule);
        assert_cuts(&part, &wanted);
        assert_saved(&part);
    }
}

#[test]
fn a_slice_makes_one_curve_through_the_cuts() {
    let (mut part, line) = part_with_line();
    let mut slice = json!({ "criterion": "parameter", "count": 4, "sectionMode": "slice" });
    edit(&mut part, &line, "section", slice.clone());
    let made = curves(&part);
    assert_eq!(made.len(), 1);
    assert_near(ends(&made[0])[0], [0.0; 3]);
    assert_near(ends(&made[0])[1], [2.0, 0.0, 0.0]);
    slice["sliceOutput"] = json!("editPoints");
    edit(&mut part, &line, "section", slice);
    assert_near(ends(&curves(&part)[0])[0], [-1.0, 0.0, 0.0]);
    assert_eq!(part.shown("sliceOutput"), chosen("Insert Edit Points"));
}

#[test]
fn breaks_divide_at_crossings_and_inflections() {
    let (mut part, line) = part_with_line();
    let other = add_curve(&mut part, &[[1.0, -1.0, 0.0], [1.0, 1.0, 0.0]]);
    edit(
        &mut part,
        &line,
        "breakAtCrossings",
        json!({ "cutters": [other] }),
    );
    assert_cuts(&part, &[1.0, 3.0]);
    let wave = [[0.0; 3], [1.0, 2.0, 0.0], [2.0, -2.0, 0.0], [3.0, 0.0, 0.0]];
    let wave = add_curve(&mut part, &wave);
    edit(&mut part, &wave, "breakAtInflections", json!({}));
    assert_cuts(&part, &[1.5, 3.0]);
    assert_eq!(part.shown("operation"), chosen("Break at Inflections"));
}

/// Each piece has its own key, and a later edit takes the piece of that key.
#[test]
fn a_piece_is_a_source_of_the_next_edit() {
    let (mut part, line) = part_with_line();
    edit(
        &mut part,
        &line,
        "section",
        json!({ "plane": "origin/plane/yz" }),
    );
    let keys = part.edges();
    let last = keys
        .iter()
        .find(|(_, middle)| (middle[0] - 1.5).abs() < 1e-6);
    let key = json!({ "referenceKey": last.expect("the second piece").0 });
    edit(&mut part, &key, "duplicate", json!({}));
    assert_near(ends(&curves(&part)[0])[0], [0.0; 3]);
    assert_near(ends(&curves(&part)[0])[1], [3.0, 0.0, 0.0]);
}

#[test]
fn a_wrong_rule_is_refused_by_its_name() {
    let (mut part, line) = part_with_line();
    let wrong = [
        (json!({}), "cutters"),
        (json!({ "plane": "origin/plane/yz", "count": 3 }), "count"),
        (json!({ "criterion": "parameter", "count": 1 }), "count"),
        (
            json!({ "criterion": "parameter", "parameters": [1.5] }),
            "1.5",
        ),
        (
            json!({ "criterion": "distance", "distance": "90 mm" }),
            "curve length",
        ),
        (
            json!({ "plane": "origin/plane/yz", "sliceOutput": "curve" }),
            "sliceOutput",
        ),
        (
            json!({ "plane": "origin/plane/yz", "sectionMode": "slice", "sliceOutput": "points" }),
            "points",
        ),
    ];
    for (more, expected) in wrong {
        let said = refusal(&mut part, with_curve(&line, "section", more));
        assert!(said.contains(expected), "{said}");
    }
    let said = refusal(
        &mut part,
        with_curve(&line, "breakAtInflections", json!({})),
    );
    assert!(said.contains("no inflections found"), "{said}");
}
