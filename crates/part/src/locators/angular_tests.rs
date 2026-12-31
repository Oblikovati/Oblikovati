// SPDX-License-Identifier: GPL-2.0-only
use super::{
    continuity_tests::{assert_row, switched},
    tests::Model,
};
use oblikovati_command_core::PanelValue;
use serde_json::json;

const ANGLES: &str = "Inspect.AngularDeviation";
const DOWN: [f64; 3] = super::tests::DOWN;

/// A flat surface of 50 mm by `width` in cm, and one that goes up from its edge at X 50 mm.
fn add_crease(model: &mut Model, [y0, y1]: [f64; 2], degrees: f64) {
    let slope = degrees.to_radians().tan();
    for (x0, slope) in [(0.0, 0.0), (5.0, slope)] {
        let row = |y: f64| [x0, x0 + 2.5, x0 + 5.0].map(|x| [x, y, (x - 5.0) * slope]);
        let args = json!({ "uCurves": [row(y0), row(0.5 * (y0 + y1)), row(y1)] });
        model.add("networkSurface", &args);
    }
}

fn crease(degrees: f64) -> Model {
    let far = json!({ "shape": "line", "points": [[0, 50, 0], [1, 50, 0]] });
    let mut model = Model::with("keypointCurve", &far);
    add_crease(&mut model, [0.0, 10.0], degrees);
    model
}

#[test]
fn a_crease_has_its_angle_at_each_station() {
    let mut model = crease(3.0);
    model.measure(ANGLES, &[[5.0, 5.0]], &[]);
    model.reopen();
    let shown = model.shown();
    assert_eq!(shown.labels[0].1, "Max: 3 deg");
    assert_eq!((shown.stations.len(), shown.edges.len()), (20, 20));
    assert!(
        shown
            .edges
            .iter()
            .all(|(_, text, passes)| text == "3.00 deg" && !passes)
    );
    assert_row(&shown, "Too large at 20 of 20 stations");
    assert_row(&shown, "Angle Tolerance: 0.1 deg");
}

/// The longest automatic needle is a tenth of the edge of 100 mm; the scale 2 gives 2 mm for each
/// degree.
#[test]
fn the_comb_has_an_automatic_scale_or_the_one_of_the_user() {
    let scale = ("combScale".to_owned(), PanelValue::Expression("2".into()));
    let by_user = [("Auto Scale".to_owned(), PanelValue::Toggle(false)), scale];
    for (options, length) in [(&[][..], 1.0), (&by_user[..], 0.6)] {
        let mut model = crease(3.0);
        model.measure(ANGLES, &[[5.0, 5.0]], options);
        let lines = model.shown().lines;
        assert_eq!(lines.len(), 20);
        for needle in lines {
            let [from, to] = needle[..] else {
                panic!("a needle has two ends: {needle:?}");
            };
            let found = crate::vec3::dist(from, to);
            assert!((found - length).abs() < 1e-6, "{found} cm, not {length} cm");
        }
    }
}

#[test]
fn a_flat_joint_passes_and_has_no_comb() {
    let mut model = crease(0.0);
    model.measure(ANGLES, &[[5.0, 5.0]], &[]);
    let shown = model.shown();
    assert_row(&shown, "Too large at 0 of 20 stations");
    assert!(shown.lines.is_empty() && shown.stations.iter().all(|(_, miss)| miss.is_none()));
}

#[test]
fn a_spacing_by_length_is_1_mm_until_the_user_changes_it() {
    let mut model = crease(3.0);
    let by_length = super::continuity_tests::chosen("spacing", "Arc Length");
    model.measure(ANGLES, &[[5.0, 5.0]], &[by_length]);
    assert_eq!(model.shown().stations.len(), 101);
}

/// The border at the end of a surface is no shared edge.
#[test]
fn an_edge_of_one_surface_tells_the_reason() {
    let mut model = crease(3.0);
    let anchors = model.clicks(ANGLES, &[[0.0, 5.0]]).unwrap();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let shown = evaluated.preview_locator(&model.doc, ANGLES, &anchors, &[], DOWN);
    let problem = shown.unwrap().problem;
    assert_eq!(problem.as_deref(), Some("No shared edges within tolerance"));
}

#[test]
fn the_panel_disables_what_has_no_function_now() {
    let model = crease(3.0);
    let panel = |options: &[(String, PanelValue)], picked: usize| {
        let panel = model.doc.locator_panel(ANGLES, options, picked);
        panel.flatten().unwrap().disabled_fields
    };
    let start = panel(&[], 0);
    assert!(start.contains("combScale") && start.contains("Show Edge Labels"));
    let by_user = [("Auto Scale".to_owned(), PanelValue::Toggle(false))];
    assert!(panel(&by_user, 1).is_empty());
}

/// Two creases in one line, in two stitched bodies: the click is on the first crease.
#[test]
fn a_chain_goes_over_the_edges_that_continue_the_selected_one() {
    for (options, stations) in [(vec![], 20), (vec![switched("Chain Select")], 40)] {
        let mut model = crease(3.0);
        add_crease(&mut model, [10.0, 20.0], 3.0);
        let bodies = json!({ "tolerance": "0.01 mm" });
        model.add("stitch", &bodies);
        model.measure(ANGLES, &[[5.0, 5.0]], &options);
        let shown = model.shown();
        assert_eq!(shown.problem, None);
        assert_eq!(shown.stations.len(), stations);
    }
}
