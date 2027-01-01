// SPDX-License-Identifier: GPL-2.0-only
use super::{model_check::ModelDefect, tests::Model};
use crate::{
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
    spatial_sketch::SpatialSketch,
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

fn patch(width: f64) -> Value {
    json!({ "uCurves": [[[0.0, 0.0, 0.0], [width, 0.0, 0.0]], [[0.0, 5.0, 0.0], [width, 5.0, 0.0]]] })
}

fn on(field: &str) -> (String, PanelValue) {
    (field.into(), PanelValue::Toggle(true))
}

fn defects(model: &mut Model, fields: &[(String, PanelValue)]) -> Vec<ModelDefect> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    evaluated.model_defects(&model.doc, fields, &[]).unwrap()
}

fn lines_of(model: &mut Model, view: [&[(String, PanelValue)]; 2]) -> Vec<Vec<String>> {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    evaluated.model_check_lines(&model.doc, view)
}

fn problems(model: &mut Model, fields: &[(String, PanelValue)]) -> Vec<String> {
    let found = defects(model, fields).into_iter();
    found.map(|defect| defect.problem).collect()
}

#[test]
fn a_short_edge_has_its_length_and_its_place() {
    let mut model = Model::with("networkSurface", &patch(0.005));
    let found = defects(&mut model, &[]);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(
        found
            .iter()
            .all(|it| it.problem == "Short Edge 0.05 mm" && it.limit == "0.1 mm")
    );
    assert!(found.iter().all(|it| (it.at[0] - 0.0025).abs() < 1e-9));
    let longer = (
        "shortEdgeLength".into(),
        PanelValue::Expression("0.01 mm".into()),
    );
    assert!(defects(&mut model, &[longer]).is_empty());
}

#[test]
fn the_tip_of_a_cone_is_an_edge_without_a_length() {
    let cone = json!({
        "shape": "cone", "radius": "20 mm", "secondRadius": "0 mm", "height": "30 mm"
    });
    let mut model = Model::with("surfacePrimitive", &cone);
    assert_eq!(
        problems(&mut model, &[]),
        ["Zero Length Edge", "Multi-Knot 2"]
    );
    let more = problems(
        &mut model,
        &[on("checkRationals"), on("checkMultipleKnots")],
    );
    assert!(more.contains(&"Rational".to_owned()), "{more:?}");
}

#[test]
fn a_surface_without_a_problem_has_an_empty_list() {
    let mut model = Model::with("networkSurface", &patch(5.0));
    assert!(defects(&mut model, &[]).is_empty());
    let low = ("mostDegree".into(), PanelValue::Expression("1".into()));
    let spans = problems(&mut model, &[on("checkDegree"), on("checkSpans"), low]);
    assert!(spans.iter().all(|it| it.starts_with("Degree")), "{spans:?}");
}

#[test]
fn only_the_picked_surfaces_are_active() {
    let mut model = Model::with("networkSurface", &patch(0.005));
    let surface = defects(&mut model, &[])[0].surface.clone();
    let active = [("checkedObjects".into(), PanelValue::Choice("Active".into()))];
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let nothing = evaluated
        .model_defects(&model.doc, &active, &[])
        .unwrap_err();
    assert!(nothing.to_string().contains("Nothing to check"));
    let found = evaluated.model_defects(&model.doc, &active, &[surface]);
    assert_eq!(found.unwrap().len(), 2);
}

#[test]
fn a_row_tells_the_problem_and_the_object() {
    let mut model = Model::with("networkSurface", &patch(0.005));
    let found = defects(&mut model, &[]);
    let lines = lines_of(&mut model, [&[], &[on("details")]]);
    assert_eq!(lines[0], ["Problem", "Object", "Limit", "Location"]);
    let expected = ["Short Edge 0.05 mm", found[0].object.as_str(), "0.1 mm"];
    assert_eq!(lines[1][..3], expected);
    assert_eq!(lines.len(), 3);
}

#[test]
fn an_object_has_one_row_with_a_cell_for_each_check() {
    let mut model = Model::with("networkSurface", &patch(0.005));
    model.add("networkSurface", &patch(0.002));
    defects(&mut model, &[]);
    let lines = lines_of(&mut model, [&[], &[]]);
    let titles = [
        "Name",
        "Copies",
        "Multiple Knots",
        "Internal Tangent Discontinuity",
        "Short Edges (0.1 mm)",
    ];
    assert_eq!(lines[0], titles);
    let none = "\u{2014}";
    let [_, first, second] = &lines[..] else {
        panic!("expected a row for each object, got {lines:?}");
    };
    assert_eq!(first[1..], [none, none, none, "0.05 mm \u{d7}2"]);
    assert_eq!(second[1..], [none, none, none, "0.02 mm \u{d7}2"]);
    let title = PanelValue::Choice("Short Edges (0.1 mm)".into());
    let by_length = [("defects".to_owned(), title)];
    let sorted = lines_of(&mut model, [&[], &by_length]);
    assert_eq!(sorted[1..], [second.clone(), first.clone()]);
}

/// A sketch on XY with a line for each range along X.
fn add_sketch_lines(model: &mut Model, ranges: &[[f64; 2]]) -> u64 {
    let mut sketch = Sketch2D::default();
    for (row, ends) in (0_u32..).zip(ranges) {
        let first = 900 + 3 * u64::from(row);
        let points = [first, first + 1].map(SketchEntityId);
        for (id, x) in points.into_iter().zip(ends) {
            sketch.add_point(id, [*x, f64::from(row)]).unwrap();
        }
        let line = SketchEntityId(first + 2);
        sketch.add_line(line, points).unwrap();
    }
    let added = model.doc.add_sketch("Lines", SketchPlane::xy(), sketch);
    added.unwrap().0
}

#[test]
fn the_curves_of_the_shown_sketches_are_checked() {
    let mut model = Model::with("networkSurface", &patch(5.0));
    let sketch = add_sketch_lines(&mut model, &[[0.0, 0.005]]);
    let curves = (
        "checkedKinds".to_owned(),
        PanelValue::Choice("Curves".into()),
    );
    let found = defects(&mut model, std::slice::from_ref(&curves));
    let [short] = &found[..] else {
        panic!("expected one short line, got {found:?}");
    };
    assert_eq!(short.problem, "Short Edge 0.05 mm");
    assert!(
        short
            .surface
            .starts_with(&format!("sketch:{sketch}/entity/"))
    );
    assert!(defects(&mut model, &[]).is_empty(), "only the surfaces");
}

#[test]
fn a_curve_of_a_3d_sketch_has_its_own_item() {
    let mut model = Model::with("networkSurface", &patch(5.0));
    let recipe = json!({
        "id": 90, "name": "3D Sketch1", "visible": true, "editing": false,
        "points": [
            { "id": 100, "position": [0.0, 0.0, 1.0] },
            { "id": 101, "position": [0.0, 0.0, 1.005] }
        ],
        "lines": [{ "id": 102, "endpoints": [100, 101] }]
    });
    let recipe = serde_json::from_value(recipe).unwrap();
    let sketch = SpatialSketch::from_recipe(&recipe).unwrap();
    let added = model.doc.edit_spatial_sketches(|sketches, _, _| {
        sketches.add_spatial(sketch).unwrap();
        Ok(())
    });
    added.unwrap();
    let curves = (
        "checkedKinds".to_owned(),
        PanelValue::Choice("Curves".into()),
    );
    let found = defects(&mut model, std::slice::from_ref(&curves));
    let [short] = &found[..] else {
        panic!("expected one short line, got {found:?}");
    };
    assert_eq!(short.object, "3D Sketch1 Curve 102");
    assert_eq!(short.surface, "entity:102");
}
