// SPDX-License-Identifier: GPL-2.0-only
//! Each contract dimension measures the quantity that its name says (#4308).

use super::{SketchConstraintKind, SketchConstraintSlice};
use crate::sketch::Sketch2D;
use crate::tests::shape_fixture::*;
use oblikovati_api::wire::{AddDimensionArgs, DimensionInfo};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::Dimension;

fn request(kind: &str, entities: &[u64]) -> AddDimensionArgs {
    AddDimensionArgs {
        kind: kind.into(),
        entities: Some(entities.to_vec()),
        ..Default::default()
    }
}

fn add(sketch: &mut Sketch2D, request: &AddDimensionArgs) -> Result<(), String> {
    let done = SketchConstraintSlice::add_dimension(sketch, request, 90, 91);
    done.map_err(|cause| cause.to_string())
}

fn row(request: &AddDimensionArgs) -> DimensionInfo {
    let mut sketch = sketch_of_each_shape();
    add(&mut sketch, request).unwrap_or_else(|cause| panic!("{}: {cause}", request.kind));
    let source = |id| (id == 91).then(|| ("d0".to_owned(), "1 cm".to_owned()));
    let mut rows = sketch.dimension_rows(source).expect("rows");
    assert_eq!(rows.len(), 1);
    rows.remove(0)
}

#[test]
fn every_kind_measures_the_present_geometry() {
    let quarter = std::f64::consts::FRAC_PI_2;
    let cases: [(&str, &[u64], f64); 11] = [
        ("distance", &[FLAT_LINE], 4.0_f64.hypot(0.2)),
        ("distance", &[1, FREE_POINT], 2.5),
        ("radius", &[CIRCLE], 1.0),
        ("diameter", &[BIG_CIRCLE], 3.0),
        ("arcLength", &[ARC], 2.0 * quarter),
        ("ellipseRadius", &[ELLIPSE], 3.0),
        ("ellipseMinorRadius", &[ELLIPSE], 1.0),
        ("offsetSplineDim", &[OFFSET_SPLINE], 0.5),
        (
            "angle",
            &[FLAT_LINE, STEEP_LINE],
            3.0_f64.atan2(0.2) - 0.2_f64.atan2(4.0),
        ),
        ("threePointAngle", &[14, 15, 16], quarter),
        (
            "offsetDim",
            &[14, UPPER_LINE],
            6.0 * 3.8 / 3.8_f64.hypot(0.5),
        ),
    ];
    for (kind, entities, expected) in cases {
        let row = row(&request(kind, entities));
        assert_eq!((row.kind.as_str(), row.name.as_str()), (kind, "d0"));
        assert!(
            (row.value - expected).abs() < 1e-9,
            "{kind}: {}, expected {expected}",
            row.value
        );
    }
}

#[test]
fn the_options_of_a_dimension_are_kept() {
    let mut level = request("distance", &[1, FREE_POINT]);
    level.orientation = "horizontal".into();
    level.driven = true;
    level.text_point = Some(vec![1.0, 3.0]);
    let level = row(&level);
    assert_eq!(
        (level.orientation.as_str(), level.value),
        ("horizontal", 2.0)
    );
    assert_eq!(
        (level.driven, level.text_point),
        (true, Some(vec![1.0, 3.0]))
    );
    let mut upright = request("distance", &[1, FREE_POINT]);
    upright.orientation = "vertical".into();
    assert_eq!(row(&upright).value, 1.5);
    let mut far = request("tangentDistance", &[STEEP_LINE, CIRCLE]);
    let close = row(&far).value;
    far.far_side = true;
    let distant = row(&far).value;
    assert!((distant - close - 2.0).abs() < 1e-9, "one diameter away");
    far.linear_diameter = true;
    let double = row(&far);
    assert!(double.linear_diameter && (double.value - 2.0 * distant).abs() < 1e-9);
}

#[test]
fn quantities_are_lengths_or_angles() {
    let sketch = sketch_of_each_shape();
    let quantity = |request: &AddDimensionArgs| {
        SketchConstraintSlice::dimension_quantity(&sketch, request).expect("quantity")
    };
    assert_eq!(quantity(&request("radius", &[ARC])), Dimension::Length);
    let angle = request("angle", &[FLAT_LINE, UPPER_LINE]);
    assert_eq!(quantity(&angle), Dimension::Angle);
}

#[test]
fn a_wrong_request_is_refused_and_changes_nothing() {
    let mut tilted = request("distance", &[FLAT_LINE]);
    tilted.orientation = "tilted".into();
    let mut single = request("distance", &[FLAT_LINE]);
    single.text_point = Some(vec![1.0]);
    let cases = [
        (
            request("radius", &[FLAT_LINE]),
            "measures entities of these shapes",
        ),
        (
            request("angle", &[CIRCLE, FLAT_LINE]),
            "measures entities of these shapes",
        ),
        (
            request("threePointAngle", &[1, 2, CIRCLE]),
            "measures entities of these shapes",
        ),
        (
            request("distance", &[]),
            "measures entities of these shapes",
        ),
        (tilted, "\"tilted\""),
        (single, "two sketch coordinates"),
    ];
    for (request, expected) in cases {
        let mut sketch = sketch_of_each_shape();
        let reason = add(&mut sketch, &request).expect_err(expected);
        assert!(reason.contains(expected), "{reason}");
        assert_eq!(sketch.dimensional_constraints().count(), 0);
    }
    let sketch = {
        let mut sketch = sketch_of_each_shape();
        add(&mut sketch, &request("radius", &[CIRCLE])).expect("radius");
        sketch
    };
    let lost = sketch
        .dimension_rows(|_| None)
        .expect_err("no parameter")
        .to_string();
    assert!(lost.contains("91"), "{lost}");
}

fn tool_request(entities: &[u64], value: &str) -> Result<serde_json::Value, String> {
    let ids = entities.iter().map(u64::to_string).collect();
    let values = [
        ("entities".to_owned(), PanelValue::Selection(ids)),
        ("value".to_owned(), PanelValue::Text(value.into())),
        ("driven".to_owned(), PanelValue::Toggle(true)),
    ]
    .into();
    let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    let sent = slice.contract_request(5, &values, &sketch_of_each_shape());
    let (method, body) = sent.map_err(|cause| cause.to_string())?;
    assert_eq!(method, "sketch.addDimension");
    Ok(body)
}

#[test]
fn the_dimension_tool_selects_the_kind_from_the_shapes() {
    let cases: [(&[u64], &str, &[u64]); 13] = [
        (&[FLAT_LINE], "distance", &[FLAT_LINE]),
        (&[1, 2], "distance", &[1, 2]),
        (&[CIRCLE], "diameter", &[CIRCLE]),
        (&[ARC], "radius", &[ARC]),
        (&[ELLIPSE], "ellipseRadius", &[ELLIPSE]),
        (&[OFFSET_SPLINE], "offsetSplineDim", &[OFFSET_SPLINE]),
        (
            &[FREE_POINT, FLAT_LINE],
            "offsetDim",
            &[FREE_POINT, FLAT_LINE],
        ),
        (
            &[FLAT_LINE, FREE_POINT],
            "offsetDim",
            &[FREE_POINT, FLAT_LINE],
        ),
        (&[FLAT_LINE, STEEP_LINE], "angle", &[FLAT_LINE, STEEP_LINE]),
        (&[FLAT_LINE, FLAT_LINE], "offsetDim", &[1, FLAT_LINE]),
        (
            &[STEEP_LINE, CIRCLE],
            "tangentDistance",
            &[STEEP_LINE, CIRCLE],
        ),
        (
            &[CIRCLE, STEEP_LINE],
            "tangentDistance",
            &[STEEP_LINE, CIRCLE],
        ),
        (&[1, 2, 4], "threePointAngle", &[1, 2, 4]),
    ];
    for (picked, kind, sent) in cases {
        let body = tool_request(picked, " 12 mm ").expect(kind);
        assert_eq!(body["kind"], kind);
        assert_eq!(body["entities"], serde_json::json!(sent), "{kind}");
        assert_eq!(
            (&body["expression"], &body["driven"]),
            (&"12 mm".into(), &true.into())
        );
    }
}

#[test]
fn an_empty_value_keeps_the_present_size() {
    let size = |entities: &[u64]| tool_request(entities, "").expect("size")["expression"].clone();
    assert_eq!(size(&[BIG_CIRCLE]), "3 cm");
    let angle = size(&[14, 15, 16]);
    let angle = angle.as_str().and_then(|text| text.strip_suffix(" rad"));
    let angle: f64 = angle.expect("radians").parse().expect("number");
    assert!((angle - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
    let reason = tool_request(&[SPLINE, SPLINE], "").expect_err("two splines");
    assert!(reason.contains("Spline"), "{reason}");
}

fn measured(entities: &[u64], measure: &str) -> Result<serde_json::Value, String> {
    let values = measure_values(entities, measure);
    let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    let sent = slice.contract_request(5, &values, &sketch_of_each_shape());
    sent.map(|(_, body)| body)
        .map_err(|cause| cause.to_string())
}

fn measure_values(
    entities: &[u64],
    measure: &str,
) -> std::collections::BTreeMap<String, PanelValue> {
    let ids = entities.iter().map(u64::to_string).collect();
    [
        ("entities".to_owned(), PanelValue::Selection(ids)),
        ("measure".to_owned(), PanelValue::Choice(measure.into())),
    ]
    .into()
}

#[test]
fn the_user_chooses_what_the_dimension_measures() {
    let cases: [(&[u64], &str, &str, &str, &str); 6] = [
        (
            &[1, FREE_POINT],
            "Horizontal",
            "distance",
            "horizontal",
            "2 cm",
        ),
        (
            &[1, FREE_POINT],
            "Vertical",
            "distance",
            "vertical",
            "1.5 cm",
        ),
        (&[1, FREE_POINT], "Aligned", "distance", "aligned", "2.5 cm"),
        (&[BIG_CIRCLE], "Radius", "radius", "", "1.5 cm"),
        (&[BIG_CIRCLE], "Automatic", "diameter", "", "3 cm"),
        (&[ARC], "Diameter", "diameter", "", "4 cm"),
    ];
    for (entities, measure, kind, orientation, size) in cases {
        let body = measured(entities, measure).expect(measure);
        assert_eq!(body["kind"], kind, "{measure}");
        assert_eq!(
            body["orientation"].as_str().unwrap_or_default(),
            orientation
        );
        assert_eq!(body["expression"], size, "{measure}");
    }
    assert_eq!(
        measured(&[ARC], "Arc Length").expect("arc")["kind"],
        "arcLength"
    );
}

#[test]
fn the_place_of_the_text_chooses_the_distance() {
    let at = |entities: &[u64], measure, place: &str| {
        let mut values = measure_values(entities, measure);
        values.insert("text_place".into(), PanelValue::Text(place.into()));
        let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
        let sketch = sketch_of_each_shape();
        let (_, body) = slice.contract_request(1, &values, &sketch).expect("place");
        body["orientation"].as_str().unwrap_or_default().to_owned()
    };
    let ends = [1, FREE_POINT];
    assert_eq!(at(&ends, "Automatic", "1,40"), "horizontal", "above");
    assert_eq!(at(&ends, "Automatic", "40,1"), "vertical", "beside");
    assert_eq!(at(&ends, "Automatic", "-29,41"), "aligned", "square to it");
    assert_eq!(at(&ends, "Aligned", "1,40"), "aligned", "the user chose it");
    let level = [[0.0, 0.0], [4.0, 0.0]];
    let beside = super::dimension_measure::placed_orientation(level, [40.0, 0.0]);
    assert_eq!(beside, "aligned", "a level line has no height");
    assert_eq!(at(&[BIG_CIRCLE], "Automatic", "40,0"), "", "a diameter");
}

/// Ellipse-13 and 15 (#4430): the text beside the ellipse asks for the radius along that side.
#[test]
fn the_place_of_the_text_chooses_the_radius_of_an_ellipse() {
    let sketch = sketch_of_each_shape();
    let ellipse = sketch.ellipses()[0];
    let [x, y] = ellipse.major_axis();
    let center = sketch.point(ellipse.center()).expect("center").position;
    let kind_at = |along: f64, across: f64, measure: &str| {
        let place = [
            center[0] + along * x - across * y,
            center[1] + along * y + across * x,
        ];
        let mut values = measure_values(&[ELLIPSE], measure);
        SketchConstraintSlice::place_dimension_text(&mut values, place);
        let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
        let sent = slice.contract_request(1, &values, &sketch);
        sent.expect("request").1["kind"].clone()
    };
    assert_eq!(kind_at(1.0, 9.0, "Automatic"), "ellipseRadius");
    assert_eq!(kind_at(1.0, -9.0, "Automatic"), "ellipseRadius");
    assert_eq!(kind_at(-9.0, 1.0, "Automatic"), "ellipseMinorRadius");
    assert_eq!(kind_at(9.0, 1.0, "Major Radius"), "ellipseRadius");
}

#[test]
fn a_measure_that_does_not_fit_the_selection_is_refused_by_name() {
    for (entities, measure) in [(&[FLAT_LINE][..], "Radius"), (&[CIRCLE], "Arc Length")] {
        let reason = measured(entities, measure).expect_err(measure);
        assert!(
            reason.contains(measure) && reason.contains("Automatic"),
            "{reason}"
        );
    }
}

#[test]
fn the_offered_measures_mark_the_chosen_one() {
    let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    let sketch = sketch_of_each_shape();
    let offered =
        |entities: &[u64], chosen| slice.measures(&measure_values(entities, chosen), &sketch);
    let line = [
        ("Aligned", true),
        ("Vertical", false),
        ("Horizontal", false),
    ];
    assert_eq!(offered(&[FLAT_LINE], "Automatic"), line);
    let circle = [("Diameter", false), ("Radius", true)];
    assert_eq!(offered(&[CIRCLE], "Radius"), circle);
    let radii = [("Major Radius", true), ("Minor Radius", false)];
    assert_eq!(offered(&[ELLIPSE], "Automatic"), radii);
    assert!(offered(&[OFFSET_SPLINE], "Automatic").is_empty());
    let level = SketchConstraintSlice::new(SketchConstraintKind::Horizontal);
    assert!(
        level
            .measures(&measure_values(&[FLAT_LINE], ""), &sketch)
            .is_empty()
    );
}

/// The place of the text selects the sector, and the edited angle keeps it (dimension-angular-02).
#[test]
fn the_place_of_the_text_chooses_the_sector_of_an_angle() {
    use crate::sketch::{SketchConstraintId, SketchEntityId};
    let turned = [0.0, 4.0];
    for (place, degrees, after) in [([3.0, 1.0], 45.0, 90.0), ([-1.0, 3.0], 135.0, 90.0)] {
        let mut sketch = Sketch2D::default();
        for (id, at) in [(1, [0.0, 0.0]), (2, [4.0, 0.0]), (3, [4.0, 4.0])] {
            sketch.add_point(SketchEntityId(id), at).expect("point");
        }
        let line = |sketch: &mut Sketch2D, id, ends: [u64; 2]| {
            let added = sketch.add_line(SketchEntityId(id), ends.map(SketchEntityId));
            added.expect("line");
        };
        line(&mut sketch, 4, [1, 2]);
        line(&mut sketch, 5, [1, 3]);
        let mut angle = request("angle", &[4, 5]);
        angle.text_point = Some(place.to_vec());
        let size = SketchConstraintSlice::measured_size(&sketch, &angle).expect("size");
        assert!((size.value.to_degrees() - degrees).abs() < 1e-9, "{size:?}"); // tol:test
        add(&mut sketch, &angle).expect("angle");
        // A driving angle keeps its sector when the lines turn.
        sketch
            .set_position(SketchEntityId(3), turned)
            .expect("turn");
        let now = sketch
            .measure_dimension(SketchConstraintId(90))
            .expect("size");
        assert!((now.value.to_degrees() - after).abs() < 1e-9, "{now:?}"); // tol:test
    }
}

#[test]
fn line_endpoint_and_non_parallel_line_resolve_as_angle_while_free_point_stays_offset() {
    let sketch = sketch_of_each_shape();
    let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
    let pick = |ids: &[u64]| {
        std::collections::BTreeMap::from([(
            "entities".to_owned(),
            PanelValue::Selection(ids.iter().map(u64::to_string).collect()),
        )])
    };
    let (_, angle_body) = slice
        .contract_request(0, &pick(&[1, STEEP_LINE]), &sketch)
        .expect("endpoint + non-parallel line");
    assert_eq!(angle_body["kind"], "angle");
    assert_eq!(
        angle_body["entities"],
        serde_json::json!([FLAT_LINE, STEEP_LINE])
    );

    let (_, offset_body) = slice
        .contract_request(0, &pick(&[FREE_POINT, STEEP_LINE]), &sketch)
        .expect("standalone point + line");
    assert_eq!(offset_body["kind"], "offsetDim");
    assert_eq!(
        offset_body["entities"],
        serde_json::json!([FREE_POINT, STEEP_LINE])
    );
}
