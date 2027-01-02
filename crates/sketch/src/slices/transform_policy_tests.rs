// SPDX-License-Identifier: GPL-2.0-only

use super::*;

/// The upper and the left side of a rectangle: a common corner at (0, 1).
fn corner() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, place) in [(1, [2.0, 1.0]), (2, [0.0, 1.0]), (3, [0.0, 0.0])] {
        sketch
            .add_defining_point(SketchEntityId(id), place)
            .expect("a point");
    }
    for (line, ends) in [(10, [1, 2]), (11, [2, 3])] {
        let ends = ends.map(SketchEntityId);
        sketch.add_line(SketchEntityId(line), ends).expect("a line");
    }
    sketch
}

fn values(angle: &str, settings: &[(&str, &str)]) -> BTreeMap<String, PanelValue> {
    let mut values = BTreeMap::from([
        ("entities".into(), PanelValue::Selection(vec!["10".into()])),
        (
            "points".into(),
            PanelValue::Selection(vec!["0 cm,1 cm".into()]),
        ),
        ("primary".into(), PanelValue::Expression(angle.into())),
    ]);
    for (field, value) in settings {
        values.insert((*field).into(), PanelValue::Text((*value).into()));
    }
    values
}

#[test]
fn only_a_question_policy_and_connected_geometry_ask() {
    let tool = SketchToolSlice::new(SketchToolKind::Rotate);
    let asks = |settings: &[(&str, &str)]| {
        let question = tool.transform_question(&values("0", settings), &corner());
        question == Some(RELATION_ANSWERS)
    };
    assert!(asks(&[]) && asks(&[("relations", "Prompt")]));
    for settings in [
        ("relations", "Always"),
        ("relations", "Never"),
        ("keep", "on"),
    ] {
        assert!(!asks(&[settings]), "{settings:?}");
    }
    let mut copy = values("0", &[]);
    copy.insert("copy".into(), PanelValue::Toggle(true));
    assert!(tool.transform_question(&copy, &corner()).is_none());
}

#[test]
fn the_answer_also_decides_about_the_dimensions() {
    let tool = SketchToolSlice::new(SketchToolKind::Rotate);
    let policy = |settings: &[(&str, &str)]| tool.turned_dimension_policy(&values("0", settings));
    assert_eq!(policy(&[]), Some(SKETCH_MOVE_DIMENSION_PROMPT));
    assert_eq!(
        policy(&[("break", "on")]),
        Some(SKETCH_MOVE_DIMENSION_ALWAYS)
    );
    let chosen = policy(&[("dimensions", "If No Equation"), ("keep", "on")]);
    assert_eq!(chosen, Some(SKETCH_MOVE_DIMENSION_IF_NO_EQUATION));
}

/// Stretch-15, stretch-25: only a dimension to other geometry can stop a stretch, and Scale also
/// changes the length of the line.
#[test]
fn stretch_asks_only_about_a_dimension_to_other_geometry() {
    use crate::sketch::{DistanceMeasure, PlanarConstraint, SketchConstraintId};
    let mut sketch = corner();
    let id = |id| SketchEntityId(id);
    let own = PlanarConstraint::Distance {
        points: [id(1), id(2)],
        measure: DistanceMeasure::Aligned,
        parameter: 1,
    };
    sketch
        .add_constraint(SketchConstraintId(1), own)
        .expect("a length");
    let question =
        |kind, values: &_| SketchToolSlice::new(kind).transform_question(values, &sketch);
    let values = values("0", &[]);
    assert_eq!(
        question(SketchToolKind::Stretch, &values),
        Some(RELATION_ANSWERS)
    );
    assert_eq!(
        question(SketchToolKind::Scale, &values),
        Some(DIMENSION_ANSWERS)
    );
    let mut answered = values.clone();
    answered.insert("hold".into(), PanelValue::Text("on".into()));
    assert_eq!(
        question(SketchToolKind::Scale, &answered),
        Some(RELATION_ANSWERS)
    );
}

/// Stretch-14: the policies of the panel count from the base point on, and stretch-09: an end of a
/// line takes its curves with it without a question.
#[test]
fn the_base_point_of_stretch_keeps_the_policies() {
    let recipe = |settings: &[(&str, &str)]| {
        SketchToolRecipe::from_values(SketchToolKind::Stretch, &values("0", settings))
    };
    let mut held = recipe(&[("relations", "Never")]);
    keep_base_policies(&mut held);
    held.fields.insert(RELATIONS.into(), ALWAYS.into());
    assert_eq!(policy(&held, RELATIONS), NEVER);
    assert_eq!(policy(&held, DIMENSIONS), PROMPT);
    let mut end = values("0", &[]);
    end.insert("entities".into(), PanelValue::Selection(vec!["2".into()]));
    let stretch = SketchToolSlice::new(SketchToolKind::Stretch);
    assert_eq!(stretch.transform_question(&end, &corner()), None);
}

/// Scale-20: the preview of Scale is the result of Apply, thus the relations hold the line again when
/// the dimensions keep their values.
#[test]
fn the_preview_of_scale_obeys_the_policy_never() {
    use crate::{
        sketch::{PlanarConstraint, SketchConstraintId},
        slices::click_preview::changed_copy,
    };
    let mut sketch = corner();
    for (id, point, position) in [(1, 1, [2.0, 1.0]), (2, 2, [0.0, 1.0])] {
        let point = SketchEntityId(point);
        let fixed = PlanarConstraint::Fix { point, position };
        let added = sketch.add_constraint(SketchConstraintId(id), fixed);
        added.expect("a fixed point");
    }
    let sheet = ParameterSheet::new(Default::default());
    let free_end = |policy: &str| {
        let values = values("2", &[("dimensions", policy)]);
        let recipe = SketchToolRecipe::from_values(SketchToolKind::Scale, &values);
        let (shown, _) = changed_copy(&recipe, &sketch, &sheet).expect("a preview");
        shown.point(SketchEntityId(1)).expect("the end").position[0]
    };
    assert!((free_end("Never") - 2.0).abs() < 1.0e-9);
    assert!((free_end("Always") - 4.0).abs() < 1.0e-9);
}
