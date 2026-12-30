// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::sketch::PlanarConstraint;
use oblikovati_foundation::RecipeIdAllocator;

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

fn rotate(sketch: &mut Sketch2D, values: &BTreeMap<String, PanelValue>) -> Result<(), DomainError> {
    let sheet = ParameterSheet::new(Default::default());
    let mut ids = RecipeIdAllocator::default();
    ids.reserve_through(100);
    let tool = SketchToolSlice::new(SketchToolKind::Rotate);
    tool.edit_sketch(values, sketch, &sheet, &mut ids, None)
        .map(drop)
}

fn ends(sketch: &Sketch2D, line: u64) -> [[f64; 2]; 2] {
    let line = sketch.line(SketchEntityId(line)).expect("a line");
    line.endpoints
        .map(|end| sketch.point(end).expect("an end").position)
}

#[test]
fn always_turns_the_curve_and_leaves_its_neighbor() {
    let mut sketch = corner();
    rotate(&mut sketch, &values("90", &[("relations", "Always")])).expect("a rotation");
    let [free, center] = ends(&sketch, 10);
    assert!(
        (free[0]).hypot(free[1] - 3.0) < 1.0e-12,
        "X turns to Y: {free:?}"
    );
    assert_eq!(center, [0.0, 1.0]);
    assert_eq!(ends(&sketch, 11), [[0.0, 1.0], [0.0, 0.0]]);
    assert!(!sketch.is_connected_outside(&[SketchEntityId(10)]));
}

#[test]
fn never_refuses_connected_geometry_and_the_answer_replaces_the_question() {
    let mut sketch = corner();
    for settings in [("relations", "Never"), ("keep", "on")] {
        let refused = rotate(&mut sketch, &values("45", &[settings]));
        let refused = refused.expect_err("the corner holds the line").to_string();
        assert!(SketchToolSlice::is_held_rotation(&refused), "{refused}");
    }
    assert_eq!(sketch, corner());
    rotate(&mut sketch, &values("0", &[("keep", "on")])).expect("zero changes nothing");
    rotate(&mut sketch, &values("45", &[("break", "on")])).expect("the user said yes");
    assert_eq!(ends(&sketch, 11)[0], [0.0, 1.0]);
}

#[test]
fn never_refuses_a_line_that_must_be_horizontal() {
    let mut sketch = corner();
    let line = SketchEntityId(10);
    let level = PlanarConstraint::LineHorizontal { line };
    let id = crate::sketch::SketchConstraintId(1);
    sketch.add_constraint(id, level).expect("a relation");
    let mut both = values("30", &[("relations", "Never")]);
    let picks = ["10", "11"].map(String::from).to_vec();
    both.insert("entities".into(), PanelValue::Selection(picks));
    let refused = rotate(&mut sketch, &both).expect_err("a level line");
    assert!(SketchToolSlice::is_held_rotation(&refused.to_string()));
}

#[test]
fn only_a_question_policy_and_connected_geometry_ask() {
    let tool = SketchToolSlice::new(SketchToolKind::Rotate);
    let asks =
        |settings: &[(&str, &str)]| tool.asks_about_relations(&values("0", settings), &corner());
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
    assert!(!tool.asks_about_relations(&copy, &corner()));
}

#[test]
fn a_full_turn_and_an_incomplete_expression_are_refused() {
    let tool = SketchToolSlice::new(SketchToolKind::Rotate);
    let sheet = ParameterSheet::new(Default::default());
    for (angle, is_refused) in [
        ("0", false),
        ("90/2", false),
        ("-359", false),
        ("90/", true),
        ("360", true),
        ("-360", true),
        ("", true),
    ] {
        let field = tool.refused_field(&values(angle, &[]), &sheet);
        assert_eq!(field.is_some(), is_refused, "{angle:?}");
    }
    assert!(rotate(&mut corner(), &values("360", &[])).is_err());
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
