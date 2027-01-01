// SPDX-License-Identifier: GPL-2.0-only
use super::{
    pick::ShownLocator,
    tests::{DOWN, Model, line},
};
use crate::kernel::body_queries::border_edges::border_edges;
use oblikovati_command_core::{PanelControlSpec, PanelValue};
use serde_json::{Value, json};

const GAP: &str = "Inspect.GapCheck";
const ON_SIDES: [[f64; 2]; 2] = [[5.0, -3.0], [5.0, 3.0]];

/// A flat surface from `y = start` at X 0 and `y = end` at X 10 to `y = far`, at the height `z`.
fn side([start, end]: [f64; 2], far: f64, z: f64) -> Value {
    let row = |part: f64| {
        [0.0, 5.0, 10.0].map(|x| {
            let near = start + (end - start) * x / 10.0;
            [x, near + (far - near) * part, z]
        })
    };
    json!({ "uCurves": [row(0.0), row(0.5), row(1.0)] })
}

/// Side A ends at Y 0, and side B starts at the given distances from it.
fn two_sides(starts: [f64; 2]) -> Model {
    let mut model = Model::with("networkSurface", &side([-5.0; 2], 0.0, 0.0));
    model.add("networkSurface", &side(starts, 5.0, 0.0));
    model
}

fn texts(shown: &ShownLocator) -> Vec<&str> {
    assert_eq!(shown.problem, None);
    shown.labels.iter().map(|label| label.1.as_str()).collect()
}

fn typed(field: &str, text: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Expression(text.into()))
}

fn switched(item: &str, is_on: bool) -> (String, PanelValue) {
    (item.into(), PanelValue::Toggle(is_on))
}

#[test]
fn a_gap_that_becomes_wider_has_its_limits_at_the_ends() {
    let mut model = two_sides([0.3, 0.4]);
    model.measure(GAP, &ON_SIDES, &[]);
    let shown = model.shown();
    assert_eq!(texts(&shown), ["Min: 3 mm", "Max: 4 mm"]);
    assert_eq!(shown.lines.len(), 10, "one needle for each sample");
    let [least, most] = [0, 1].map(|label: usize| shown.labels[label].3);
    assert!(least[0].abs() < 1e-6 && (most[0] - 10.0).abs() < 1e-6);
    model.reopen();
    assert_eq!(model.shown(), shown);
}

#[test]
fn the_side_with_the_other_direction_gives_the_same_gap() {
    let mut model = Model::with("networkSurface", &side([0.0; 2], -5.0, 0.0));
    model.add("networkSurface", &side([5.0; 2], 0.3, 0.0));
    model.measure(GAP, &ON_SIDES, &[]);
    assert_eq!(texts(&model.shown()), ["Min: 3 mm", "Max: 3 mm"]);
}

#[test]
fn an_overlap_is_a_negative_gap() {
    let mut model = Model::with("networkSurface", &side([-5.0; 2], 0.0, 0.0));
    model.add("networkSurface", &side([-0.2; 2], 5.0, 0.0));
    model.measure(GAP, &ON_SIDES, &[]);
    assert_eq!(texts(&model.shown()), ["Min: -2 mm", "Max: -2 mm"]);
}

#[test]
fn a_side_that_goes_on_below_the_border_is_measured_inside() {
    let mut model = Model::with("networkSurface", &side([-5.0; 2], 0.0, 0.0));
    model.add("networkSurface", &side([-20.0; 2], 5.0, -0.4));
    model.measure(GAP, &ON_SIDES, &[]);
    assert_eq!(texts(&model.shown()), ["Min: 4 mm", "Max: 4 mm"]);
}

#[test]
fn the_radius_and_the_number_of_samples_stay_in_the_file() {
    let mut model = two_sides([0.3, 0.4]);
    let options = [
        typed("checkRadius", "3.5 mm"),
        typed("samples", "11"),
        switched("Min", false),
    ];
    model.measure(GAP, &ON_SIDES, &options);
    model.reopen();
    let shown = model.shown();
    assert_eq!(texts(&shown), ["Max: 3.5 mm"]);
    for row in [
        "Check Radius: 3.5 mm",
        "Samples: 11",
        "Show Min Gap: off",
        "Out of range: 5 of 11 samples",
    ] {
        assert!(
            shown.details.iter().any(|it| it == row),
            "{:?}",
            shown.details
        );
    }
}

#[test]
fn no_place_in_the_radius_tells_the_reason() {
    let mut model = two_sides([2.0, 2.0]);
    model.measure(GAP, &ON_SIDES, &[]);
    let problem = model.shown().problem;
    assert!(problem.is_some_and(|text| text.starts_with("out of range")));
}

#[test]
fn a_changed_range_measures_its_part_of_the_border() {
    let mut model = two_sides([0.3, 0.4]);
    let parts = [typed("start", "0.2"), typed("end", "0.7")];
    let with_switch = [parts.as_slice(), &[switched("Modify Range", true)]].concat();
    model.measure(GAP, &ON_SIDES, &with_switch);
    model.reopen();
    let found = texts(&model.shown()).join(", ");
    assert!(
        found == "Min: 3.2 mm, Max: 3.7 mm" || found == "Min: 3.3 mm, Max: 3.8 mm",
        "{found}"
    );
}

#[test]
fn a_guide_curve_limits_the_measured_border() {
    let mut model = two_sides([0.3, 0.4]);
    let guide = json!({ "shape": "line", "points": [[2.0, 0.1, 0.0], [6.0, 0.1, 0.0]] });
    model.add("keypointCurve", &guide);
    let options = [switched("Guide Curve", true)];
    let places = [ON_SIDES[0], ON_SIDES[1], [4.0, 0.1]];
    assert_eq!(model.doc.locator_prompt(GAP, 2, &[]), None);
    let prompt = model.doc.locator_prompt(GAP, 2, &options);
    assert_eq!(prompt, Some("Pick the guide curve"));
    model.measure(GAP, &places, &options);
    assert_eq!(texts(&model.shown()), ["Min: 3.2 mm", "Max: 3.6 mm"]);
}

#[test]
fn all_connected_surfaces_are_one_side() {
    let size = json!({ "sizeX": "4 cm", "sizeY": "4 cm", "sizeZ": "4 cm" });
    let mut model = Model::with("freeformBox", &size);
    let face = model
        .clicks("Inspect.SurfaceDeviation", &[[0.5, 0.5]])
        .unwrap();
    let face = face[0].parse().unwrap();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let one = evaluated.side_faces(&face, None).unwrap();
    let all = evaluated.side_faces(&face, Some(&face)).unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(border_edges(&one).unwrap().len(), 4);
    assert!(all.len() >= 6, "{} faces", all.len());
    assert!(
        border_edges(&all).unwrap().is_empty(),
        "a closed body has no border"
    );
}

/// Two bodies of 50 mm along X beside each other are one side, thus the gap goes along both of them.
#[test]
fn a_side_goes_on_in_the_next_body() {
    let mut model = two_sides([0.3, 0.3]);
    let next = [10.0, 15.0, 20.0];
    let row = |y: f64, slope: f64| next.map(|x| [x, y + (x - 10.0) * slope, 0.0]);
    for [near, far, slope] in [[-5.0, 0.0, 0.0], [0.3, 5.0, 0.01]] {
        let middle = 0.5 * (near + far);
        let rows = [row(near, slope), row(middle, slope), row(far, slope)];
        model.add("networkSurface", &json!({ "uCurves": rows }));
    }
    let id = model.measure(GAP, &ON_SIDES, &[switched("Surfaces", false)]);
    assert_eq!(texts(&model.shown()), ["Min: 3 mm", "Max: 3 mm"]);
    model
        .doc
        .change_locator((id, &[switched("Surfaces", true)], DOWN))
        .unwrap();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let anchors = model.doc.extras.locators[0].anchors.clone();
    let side = evaluated
        .side_faces(&anchors[1], Some(&anchors[0]))
        .unwrap();
    assert_eq!(side.len(), 2);
    assert_eq!(
        border_edges(&side).unwrap().len(),
        6,
        "no border between them"
    );
    assert_eq!(model.shown().problem, None);
}

/// The text of a field is empty for a moment while the user types a new number.
#[test]
fn an_incomplete_number_does_not_hide_the_other_fields() {
    let model = two_sides([0.3, 0.4]);
    let fields = [switched("Modify Range", true), typed("start", "")];
    let panel = model.doc.locator_panel(GAP, &fields, 0).flatten().unwrap();
    let controls = panel.sections.iter().flat_map(|section| &section.controls);
    let ids: Vec<_> = controls.map(PanelControlSpec::id).collect();
    assert!(ids.contains(&"start") && ids.contains(&"end"), "{ids:?}");
}

#[test]
fn a_number_outside_its_limits_is_refused() {
    let mut model = two_sides([0.3, 0.4]);
    let anchors = model.clicks(GAP, &ON_SIDES).unwrap();
    for wrong in [
        typed("samples", "1"),
        typed("samples", "2.5"),
        typed("checkRadius", "x"),
    ] {
        let refused = model.doc.add_locator(GAP, &anchors, &[wrong], DOWN);
        assert!(refused.unwrap_err().to_string().contains(" to "));
    }
    let line = Model::with("keypointCurve", &line([1.0, 0.0, 0.0]));
    assert!(line.doc.locator_panel(GAP, &[], 0).flatten().is_some());
}
