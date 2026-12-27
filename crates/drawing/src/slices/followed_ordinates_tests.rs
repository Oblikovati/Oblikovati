// SPDX-License-Identifier: GPL-2.0-only
//! Ordinates read the model as it is now, and their labels stay apart (#4434).

use super::{apart, shown_ordinates};
use crate::{
    models::DrawingModels,
    slices::{followed_dimensions_tests::Bench, ordinate::leader},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

const TOL: f64 = 1e-6;

/// The front view of the block is 80 x 40 mm around (100, 100), at the scale 2:1.
fn heights(points: Value) -> Value {
    json!({"viewName": "View", "axis": "vertical", "datum": [140.0, 80.0], "points": points})
}

fn values(bench: &mut Bench) -> Vec<f64> {
    let list = bench.call(METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    let list = list["dimensions"].as_array().unwrap().clone();
    let value = |own: &Value| own["valueMm"].as_f64().unwrap();
    list.iter().map(value).collect()
}

fn assert_near(found: &[f64], expected: &[f64]) {
    let is_near = |(a, b): (&f64, &f64)| (a - b).abs() < TOL;
    let same = found.len() == expected.len() && found.iter().zip(expected).all(is_near);
    assert!(same, "expected {expected:?}, got {found:?}");
}

#[test]
fn an_ordinate_follows_the_height_of_the_model() {
    let mut bench = Bench::block();
    let args = heights(json!([[140.0, 120.0], [60.0, 80.0]]));
    let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, args);
    assert_eq!(added["dimensions"][0]["text"], "20.00");
    bench.edit_feature(3.5, 0.0);
    assert_near(&values(&mut bench), &[35.0, 0.0]);
    let model = bench.model();
    let models = DrawingModels::of_part(Some(&model));
    let (doc, lost) = shown_ordinates(&bench.drawing, 0, &models);
    assert!(lost.is_empty(), "{lost:?}");
    let own = doc.ordinate_dimensions_on_sheet(0)[0];
    // The view keeps its middle, thus the upper edge is now 35 mm above it on the sheet.
    assert_near(&[own.target_mm[1], own.text_position_mm[1]], &[135.0; 2]);
    assert_near(
        &doc.ordinate_origins_on_sheet(0)[0].origin_mm,
        &[140.0, 65.0],
    );
}

#[test]
fn an_ordinate_without_its_edge_keeps_its_value_and_says_so() {
    let mut bench = Bench::block();
    let args = heights(json!([[140.0, 120.0]]));
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, args);
    let other = Bench::disc().model();
    for part in [Some(&other), None] {
        let models = DrawingModels::of_part(part);
        let (doc, lost) = shown_ordinates(&bench.drawing, 0, &models);
        assert_eq!(lost.keys().collect::<Vec<_>>(), ["Ord1"]);
        let own = doc.ordinate_dimensions_on_sheet(0)[0];
        assert_near(&[own.model_value_mm], &[20.0]);
    }
}

#[test]
fn a_point_below_the_origin_has_a_value() {
    let mut bench = Bench::block();
    let args = json!({"viewName": "View", "axis": "vertical",
        "datum": [140.0, 120.0], "points": [[140.0, 80.0]]});
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, args);
    assert_near(&values(&mut bench), &[20.0]);
}

#[test]
fn labels_of_one_height_do_not_cover_each_other() {
    let mut bench = Bench::block();
    let args = heights(json!([[60.0, 120.0], [140.0, 120.0]]));
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, args);
    let model = bench.model();
    let models = DrawingModels::of_part(Some(&model));
    let (doc, _) = shown_ordinates(&bench.drawing, 0, &models);
    let ordinates = doc.ordinate_dimensions_on_sheet(0);
    let [low, high] = [0, 1].map(|k| ordinates[k].text_position_mm);
    assert_near(&[low[0], high[0]], &[148.0; 2]);
    assert_near(
        &[high[1] - low[1], 0.5 * (low[1] + high[1])],
        &[5.25, 120.0],
    );
    let line = leader(ordinates[0]);
    assert_eq!(line.len(), 3, "a leader with a knee: {line:?}");
    assert_near(&[line[1][1]], &[120.0]);
}

#[test]
fn places_stay_in_order_and_free_labels_do_not_move() {
    assert_near(&apart(&[0.0, 10.0, 30.0], &[5.0; 3]), &[0.0, 10.0, 30.0]);
    assert_near(&apart(&[0.0, 0.0, 0.0], &[4.0; 3]), &[-4.0, 0.0, 4.0]);
    // The second group touches the first one only after the first one is spread.
    assert_near(
        &apart(&[0.0, 0.0, 5.0], &[4.0; 3]),
        &[-7.0 / 3.0, 5.0 / 3.0, 17.0 / 3.0],
    );
    assert!(apart(&[], &[]).is_empty());
}
