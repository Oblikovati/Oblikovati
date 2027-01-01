// SPDX-License-Identifier: GPL-2.0-only
use super::{model_check::ModelDefect, tests::Model};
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
    let panel = model.doc.model_check_results("Inspect.CheckModel", &found);
    let shown = format!("{:?}", panel.sections[0].controls[0]);
    for text in ["Short Edge 0.05 mm", found[0].object.as_str(), "0.1 mm"] {
        assert!(shown.contains(text), "{text:?} in {shown}");
    }
}
