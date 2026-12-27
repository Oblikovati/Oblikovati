// SPDX-License-Identifier: GPL-2.0-only
//! A request can name the edge that a dimension measures, and can place the text (#4399).

use super::super::{DrawingCommandSlice as Slice, followed_dimensions_tests::Bench};
use oblikovati_api::wire::*;
use serde_json::{Value, json};
use std::f64::consts::PI;

const TOL: f64 = 1e-6;

/// The key of the drawn line whose middle is nearest to a point.
fn key_at(bench: &mut Bench, at: [f64; 2]) -> String {
    let curves = bench.call(METHOD_DRAWING_VIEWS_CURVES, json!({"view": "View"}));
    let curves: ViewCurvesResult = serde_json::from_value(curves).unwrap();
    let gap = |line: &DrawingCurveSegment| {
        let middle = [0.5 * (line.ax + line.bx), 0.5 * (line.ay + line.by)];
        (middle[0] - at[0]).hypot(middle[1] - at[1])
    };
    let lines = curves.segments.unwrap().into_iter();
    let near = lines.min_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap();
    assert!(!near.edge_key.is_empty(), "a line of the model has a key");
    near.edge_key
}

fn close(got: &Value, expected: f64) -> bool {
    (got.as_f64().unwrap() - expected).abs() < TOL
}

#[test]
fn a_named_edge_decides_where_a_length_ends() {
    let mut bench = Bench::block();
    let right = key_at(&mut bench, [140., 100.]);
    // Both picks are away from the edge, thus the nearest edge would be a different one or none.
    let height = json!({
        "viewName": "View", "type": "vertical", "edgeKey1": right, "edgeKey2": right,
        "x1": 150., "y1": 60., "x2": 150., "y2": 130.
    });
    let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height);
    assert!(close(&added["dimension"]["valueMm"], 20.), "{added}");
    let own = bench.drawing.dimensions_on_sheet(0)[0].clone();
    assert_eq!(
        [own.anchor_start_mm, own.anchor_end_mm],
        [[140., 80.], [140., 120.]]
    );
    bench.edit_feature(3.5, 0.);
    let list = bench.call(METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    assert!(close(&list["dimensions"][0]["valueMm"], 35.), "{list}");
}

#[test]
fn a_key_that_is_not_in_the_view_is_refused() {
    let mut bench = Bench::block();
    let right = key_at(&mut bench, [140., 100.]);
    let mut refusal = |method, mut request: Value| {
        request["viewName"] = "View".into();
        bench.send(method, request).unwrap_err()
    };
    let line = json!({"x1": 60., "y1": 80., "x2": 140., "y2": 80., "edgeKey2": "nope"});
    for method in [
        METHOD_DRAWING_DIMENSIONS_ADD_LINEAR,
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
    ] {
        let refused = refusal(method, line.clone());
        assert!(
            refused.contains("edge of the view \"View\", got \"nope\""),
            "{refused}"
        );
    }
    let circle = json!({"pickXmm": 100., "pickYmm": 100., "edgeKey": right});
    for method in [
        METHOD_DRAWING_DIMENSIONS_ADD_RADIAL,
        METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH,
    ] {
        let refused = refusal(method, circle.clone());
        assert!(refused.contains("a circular edge of the view"), "{refused}");
    }
    let points = json!([[60., 80.], [100., 80.], [140., 80.]]);
    let set = json!({"points": points, "datum": [60., 80.], "edgeKeys": [right]});
    for method in [
        METHOD_DRAWING_DIMENSIONS_ADD_BASELINE,
        METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE,
    ] {
        let refused = refusal(method, set.clone());
        assert!(
            refused.contains("one key for each of the 3 points, got 1 keys"),
            "{refused}"
        );
    }
}

#[test]
fn a_named_circle_gives_its_radius_and_the_text_goes_to_its_place() {
    let mut bench = Bench::disc();
    let circle = key_at(&mut bench, [120., 100.]);
    let mut radius = json!({
        "viewName": "View", "pickXmm": 180., "pickYmm": 100., "edgeKey": circle, "textXmm": 150.
    });
    let refused = bench.send(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, radius.clone());
    let refused = refused.unwrap_err();
    assert!(
        refused.contains("both textXmm and textYmm, or neither"),
        "{refused}"
    );
    radius["textYmm"] = 140.0.into();
    let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_RADIAL, radius);
    assert!(close(&added["dimension"]["valueMm"], 10.), "{added}");
    let own = bench.drawing.dimensions_on_sheet(0)[0].clone();
    assert_eq!(own.text_position_mm, [150., 140.]);
    assert!((own.anchor_end_mm[0] - 120.).abs() < TOL, "{own:?}");
}

#[test]
fn an_angle_between_named_edges_does_not_need_near_picks() {
    let mut bench = Bench::block();
    let [right, lower] = [[140., 100.], [100., 80.]].map(|at| key_at(&mut bench, at));
    let angle = json!({
        "viewName": "View", "x1": 100., "y1": 118., "x2": 100., "y2": 118.,
        "edgeKey1": right, "edgeKey2": lower, "textXmm": 120., "textYmm": 95.
    });
    let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, angle);
    assert!(close(&added["dimension"]["valueDeg"], 90.), "{added}");
    let own = bench.drawing.dimensions_on_sheet(0)[0].clone();
    assert_eq!(own.text_position_mm, [120., 95.]);
}

#[test]
fn one_named_side_leaves_the_other_side_to_the_nearest_edge() {
    let mut bench = Bench::block();
    let right = key_at(&mut bench, [140., 100.]);
    let angle = json!({
        "viewName": "View", "x1": 100., "y1": 81., "x2": 139., "y2": 90., "edgeKey2": right
    });
    let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, angle);
    assert!(close(&added["dimension"]["valueDeg"], 90.), "{added}");
}

#[test]
fn an_arc_length_follows_its_edge_with_and_without_a_key() {
    for has_key in [true, false] {
        let mut bench = Bench::disc();
        let key = key_at(&mut bench, [120., 100.]);
        let mut arc = json!({"viewName": "View", "pickXmm": 119., "pickYmm": 100.});
        if has_key {
            arc["edgeKey"] = key.into();
        }
        let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ARC_LENGTH, arc);
        assert!(close(&added["dimension"]["valueMm"], 20. * PI), "{added}");
        bench.edit_feature(1., 10.);
        let list = bench.call(METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
        let length = list["dimensions"][0]["valueMm"].as_f64().unwrap();
        let change = 20. * PI * 10_f64.to_radians().tan();
        assert!(((length - 20. * PI).abs() - change).abs() < TOL, "{length}");
    }
}

#[test]
fn the_offset_of_a_set_puts_its_first_line_and_the_side_of_the_others() {
    let points = json!([[60., 80.], [100., 80.], [140., 80.]]);
    let lines = |method: &str, offset: f64| {
        let mut bench = Bench::block();
        let set = json!({
            "viewName": "View", "type": "horizontal", "points": points, "offsetMm": offset
        });
        bench.call(method, set);
        let own = bench.drawing.dimensions_on_sheet(0).into_iter();
        own.map(|own| own.text_position_mm[1]).collect::<Vec<_>>()
    };
    assert_eq!(
        lines(METHOD_DRAWING_DIMENSIONS_ADD_BASELINE, -12.),
        [68., 60.]
    );
    assert_eq!(
        lines(METHOD_DRAWING_DIMENSIONS_ADD_BASELINE, 0.),
        [88., 96.]
    );
    assert_eq!(lines(METHOD_DRAWING_DIMENSIONS_ADD_CHAIN, -12.), [68., 68.]);
}

#[test]
fn named_ordinates_follow_their_edges() {
    let mut bench = Bench::block();
    let [left, right] = [[60., 100.], [140., 100.]].map(|at| key_at(&mut bench, at));
    let set = json!({
        "viewName": "View", "axis": "vertical", "datum": [50., 70.], "datumEdgeKey": left,
        "points": [[150., 130.], [140., 80.]], "edgeKeys": [right, ""]
    });
    let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, set);
    assert!(close(&added["dimensions"][0]["valueMm"], 20.), "{added}");
    bench.edit_feature(3.5, 0.);
    let list = bench.call(METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    assert!(close(&list["dimensions"][0]["valueMm"], 35.), "{list}");
    assert!(close(&list["dimensions"][1]["valueMm"], 0.), "{list}");
}

#[test]
fn the_list_tells_which_dimensions_lost_their_edge() {
    let mut bench = Bench::block();
    let right = key_at(&mut bench, [140., 100.]);
    let height = json!({
        "viewName": "View", "type": "vertical", "edgeKey1": right, "edgeKey2": right,
        "x1": 140., "y1": 80., "x2": 140., "y2": 120.
    });
    let added = bench.call(METHOD_DRAWING_DIMENSIONS_ADD_LINEAR, height);
    assert!(added["dimension"].get("edgeLost").is_none(), "{added}");
    let ordinate = json!({
        "viewName": "View", "axis": "vertical", "datum": [140., 80.], "points": [[140., 120.]]
    });
    bench.call(METHOD_DRAWING_DIMENSIONS_ADD_ORDINATE, ordinate);
    let other = Bench::disc().model();
    let method = METHOD_DRAWING_DIMENSIONS_LIST;
    let list = Slice::dispatch_wire(&mut bench.drawing, Some(&other), method, "{}").unwrap();
    let list: ListDrawingDimensionsResult = serde_json::from_str(&list).unwrap();
    let list = list.dimensions.unwrap();
    assert_eq!(list.len(), 2);
    for own in list {
        assert!(own.edge_lost, "{own:?}");
        assert!(
            own.edge_lost_cause
                .contains("expected an edge of the model"),
            "{own:?}"
        );
        assert!(
            (own.value_mm - 20.).abs() < TOL,
            "the last value stays: {own:?}"
        );
    }
}
