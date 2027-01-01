// SPDX-License-Identifier: GPL-2.0-only
//! Each option of the comb of a curve with the value that it must give (#4405).
use super::{
    continuity_tests::{assert_row, chosen},
    pick::ShownLocator,
    tests::Model,
};
use crate::vec3::{add, dist, scale};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

const COMB: &str = "Inspect.CurveCurvature";

type Options<'a> = &'a [(String, PanelValue)];

fn on(item: &str) -> (String, PanelValue) {
    (item.into(), PanelValue::Toggle(true))
}

fn typed(field: &str, value: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Expression(value.into()))
}

fn cubic(points: [[f64; 3]; 4]) -> Model {
    Model::with("cvCurve", &json!({ "points": points, "degree": 3 }))
}

/// The radius is 6.125 cm in the middle and 9.55 cm at the ends.
fn arch() -> Model {
    cubic([
        [-5.0, 0.0, 0.0],
        [-2.0, 3.0, 0.0],
        [2.0, 3.0, 0.0],
        [5.0, 0.0, 0.0],
    ])
}

/// Its bend changes the side at (3, 0).
fn wave() -> Model {
    cubic([
        [0.0, 0.0, 0.0],
        [2.0, 3.0, 0.0],
        [4.0, -3.0, 0.0],
        [6.0, 0.0, 0.0],
    ])
}

/// Only the needles, with a scale of 1.
fn comb(model: &mut Model, at: [f64; 2], options: Options<'_>) -> ShownLocator {
    let plain = [
        chosen("combDisplay", "Comb"),
        ("Auto Scale".into(), PanelValue::Toggle(false)),
    ];
    model.measure(COMB, &[at], &[&plain, options].concat());
    model.shown()
}

fn lengths(shown: &ShownLocator) -> Vec<f64> {
    shown.lines.iter().map(|it| dist(it[0], it[1])).collect()
}

fn largest(values: &[f64]) -> f64 {
    values.iter().copied().fold(0.0, f64::max)
}

const ON_ARCH: [f64; 2] = [0.0, 2.25];

#[test]
fn an_inverted_comb_is_on_the_other_side() {
    let usual = comb(&mut arch(), ON_ARCH, &[]);
    let mut model = arch();
    let inverted = comb(&mut model, ON_ARCH, &[on("Invert Comb")]);
    for (a, b) in usual.lines.iter().zip(&inverted.lines) {
        let middle = scale(add(a[1], b[1]), 0.5);
        assert!(dist(middle, a[0]) < 1e-9 && dist(a[1], b[1]) > 0.1);
    }
    model.reopen();
    assert_row(&model.shown(), "Invert Comb: on");
}

#[test]
fn an_inflection_has_a_mark_at_its_place() {
    let shown = comb(&mut wave(), [3.0, 0.0], &[on("Inflection Points")]);
    assert_eq!(shown.marks.len(), 1, "{:?}", shown.marks);
    assert!(dist(shown.marks[0], [3.0, 0.0, 0.0]) < 1e-9);
    let is_named = |row: &String| row.starts_with("Inflection Point at");
    assert!(shown.details.iter().any(is_named), "{:?}", shown.details);
    let shown = comb(&mut arch(), ON_ARCH, &[on("Inflection Points")]);
    assert!(shown.marks.is_empty(), "{:?}", shown.marks);
}

/// The curve (t, t², t³) has a curvature of 2 and a torsion of 3 at its start.
#[test]
fn the_torsion_takes_the_place_of_the_curvature() {
    let third = 1.0 / 3.0;
    let points = [
        [0.0; 3],
        [third, 0.0, 0.0],
        [2.0 * third, third, 0.0],
        [1.0; 3],
    ];
    let first = |options: Options<'_>| {
        let shown = comb(&mut cubic(points), [0.5, 0.25], options);
        lengths(&shown)[0]
    };
    assert!((first(&[]) - 2.0).abs() < 1e-9);
    assert!((first(&[on("Torsion")]) - 3.0).abs() < 1e-9);
    let flat = comb(&mut arch(), ON_ARCH, &[on("Torsion")]);
    assert!(largest(&lengths(&flat)) < 1e-9);
}

#[test]
fn the_cutoff_and_the_radius_limits_change_the_length() {
    let radius = chosen("plotValue", "Radius");
    let cut = [
        radius.clone(),
        on("Enable Comb Cutoff"),
        typed("combCutoff", "20 mm"),
    ];
    let cut = lengths(&comb(&mut arch(), ON_ARCH, &cut));
    assert!(cut.iter().all(|it| (it - 2.0).abs() < 1e-9), "{cut:?}");
    let limits = [
        radius,
        on("Radius Min"),
        typed("radiusMinimum", "70 mm"),
        on("Radius Max"),
        typed("radiusMaximum", "80 mm"),
    ];
    let limited = lengths(&comb(&mut arch(), ON_ARCH, &limits));
    let least = limited.iter().copied().fold(f64::INFINITY, f64::min);
    assert!((least - 7.0).abs() < 1e-9 && (largest(&limited) - 8.0).abs() < 1e-9);
}

#[test]
fn a_small_radius_has_a_mark() {
    let limit = [on("Show Radius Limit"), typed("radiusMinimum", "70 mm")];
    let shown = comb(&mut arch(), ON_ARCH, &limit);
    assert!((1..20).contains(&shown.marks.len()), "{:?}", shown.marks);
    assert!(shown.marks.iter().all(|at| at[0].abs() < 3.0));
    assert_row(&shown, "Min. Radius Limit: 70 mm");
    let small = [on("Show Radius Limit"), typed("radiusMinimum", "60 mm")];
    assert!(comb(&mut arch(), ON_ARCH, &small).marks.is_empty());
}

/// The middle of the wave is straight. Its needle has dashes, or the cutoff removes it.
#[test]
fn an_endless_radius_has_a_dashed_needle() {
    let count = |more: Options<'_>| {
        let options = [
            chosen("plotValue", "Radius"),
            typed("combSamples", "21"),
            on("Radius Max"),
        ];
        let shown = comb(&mut wave(), [3.0, 0.0], &[&options, more].concat());
        shown.lines.len()
    };
    assert_eq!(count(&[]), 20 + 5);
    assert_eq!(count(&[on("Enable Comb Cutoff")]), 20);
}

fn edge_of_flat_surface() -> Value {
    let near = [[0, 0, 0], [5, -3, 0], [10, 0, 0]];
    let far = [[0, 10, 0], [5, 10, 0], [10, 10, 0]];
    json!({ "uCurves": [near, far] })
}

/// The border of a flat surface bends only in its plane.
#[test]
fn a_comb_relative_to_a_surface_shows_only_the_bend_of_the_surface() {
    let mut model = Model::with("networkSurface", &edge_of_flat_surface());
    let at = [5.0, -1.5];
    assert!(largest(&lengths(&comb(&mut model, at, &[]))) > 0.05);
    let mut model = Model::with("networkSurface", &edge_of_flat_surface());
    let relative = comb(&mut model, at, &[on("Surface Relative")]);
    assert!(largest(&lengths(&relative)) < 1e-9);
    let free = comb(&mut arch(), ON_ARCH, &[on("Surface Relative")]);
    assert_row(
        &free,
        "Surface Relative has no effect: the curve has no surface",
    );
}

#[test]
fn an_automatic_range_has_all_of_the_curve() {
    let part = [typed("start", "0.25"), typed("end", "0.75")];
    let limited = comb(&mut arch(), ON_ARCH, &part);
    assert_row(&limited, "Range: 0.25 to 0.75");
    let all = comb(
        &mut arch(),
        ON_ARCH,
        &[&part[..], &[on("Auto Range")]].concat(),
    );
    assert_row(&all, "Range: 0 to 1");
    assert!(dist(all.lines[0][0], [-5.0, 0.0, 0.0]) < 1e-9);
}
