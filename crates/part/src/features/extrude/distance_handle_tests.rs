// SPDX-License-Identifier: GPL-2.0-only
//! The lines of the distances of an extrusion (#4432).
use super::distance_handle::{DistanceHandle, HandleUnit};
use crate::features::test_args_fixture::{chosen, fixture, selected, typed};
use oblikovati_command_core::PanelValue;

fn handles<const N: usize>(values: [(&str, PanelValue); N]) -> Vec<DistanceHandle> {
    let mut part = fixture();
    let result = part.eval.evaluate(&mut part.doc).unwrap();
    let mut all = vec![("profiles", selected(["sketch:2/profile/0"]))];
    all.extend(values);
    let all = all.into_iter().map(|(id, value)| (id.to_owned(), value));
    result.distance_handles(&part.doc, "Create.Extrude", &all.collect())
}

/// The profile is a square from (1, 0) to (2, 1) cm.
fn line(field: &'static str, z: f64, length: f64, ratio: f64) -> DistanceHandle {
    let (base, direction) = ([1.5, 0.5, 0.0], [0.0, 0.0, z]);
    DistanceHandle {
        field,
        base,
        direction,
        length,
        ratio,
        unit: HandleUnit::Length,
        turn: None,
    }
}

fn assert_same(found: &[DistanceHandle], expected: &[DistanceHandle]) {
    let flat = |all: &[DistanceHandle]| -> Vec<f64> {
        let numbers = all.iter().flat_map(|it| {
            let sizes = [it.length, it.ratio];
            it.base.into_iter().chain(it.direction).chain(sizes)
        });
        numbers.collect()
    };
    let fields = |all: &[DistanceHandle]| all.iter().map(|it| it.field).collect::<Vec<_>>();
    assert_eq!(fields(found), fields(expected));
    let pairs = flat(found).into_iter().zip(flat(expected));
    for (found_part, part) in pairs {
        assert!((found_part - part).abs() < 1.0e-9, "{found:?}"); // tol:metric
    }
}

#[test]
fn each_direction_has_the_lines_of_its_distances() {
    let distance = || ("distance", typed("8 mm"));
    assert_same(&handles([distance()]), &[line("distance", 1.0, 0.8, 1.0)]);
    let flipped = [distance(), ("direction", chosen("Flipped"))];
    assert_same(&handles(flipped), &[line("distance", -1.0, 0.8, 1.0)]);
    let symmetric = [distance(), ("direction", chosen("Symmetric"))];
    assert_same(&handles(symmetric), &[line("distance", 1.0, 0.4, 2.0)]);
    let both = [
        distance(),
        ("direction", chosen("Asymmetric")),
        ("distance2", typed("6 mm")),
    ];
    let expected = [
        line("distance", 1.0, 0.8, 1.0),
        line("distance2", -1.0, 0.6, 1.0),
    ];
    assert_same(&handles(both), &expected);
}

#[test]
fn another_end_and_a_wrong_text_have_no_line() {
    assert!(handles([("extent", chosen("Through All"))]).is_empty());
    assert!(handles([("distance", typed("8 mmm"))]).is_empty());
    assert!(handles([("profiles", selected([]))]).is_empty());
}
