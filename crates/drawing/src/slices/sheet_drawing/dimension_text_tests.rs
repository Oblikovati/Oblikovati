// SPDX-License-Identifier: GPL-2.0-only
use super::super::draw_dimension;
use crate::model::{
    DrawingDimensionDefinition, DrawingDimensionKind, DrawingDocument, DrawingInspectionShape,
    DrawingToleranceMethod as Method,
};
use oblikovati_foundation::{SheetInk, SheetScene};

const AT: [f64; 2] = [140.0, 80.0];

fn scene(change: impl FnOnce(&mut DrawingDimensionDefinition)) -> SheetScene {
    let ends = [[60.0, 50.0], [220.0, 50.0]];
    let kind = DrawingDimensionKind::LinearHorizontal;
    let mut dimension = DrawingDimensionDefinition::new("D1", "", kind, ends[0], ends[1], AT, 40.0);
    change(&mut dimension);
    let mut scene = SheetScene::empty("S", [420.0, 297.0]);
    let doc = DrawingDocument::new();
    draw_dimension(&mut scene, &doc, &dimension, SheetInk::Dimension);
    scene
}

fn place(scene: &SheetScene, text: &str) -> [f64; 2] {
    let found = scene.texts.iter().find(|shown| shown.text == text);
    let texts: Vec<_> = scene.texts.iter().map(|shown| &shown.text).collect();
    found
        .unwrap_or_else(|| panic!("no text {text:?} in {texts:?}"))
        .position_mm
}

fn with_method(method: Method) -> SheetScene {
    scene(|dimension| {
        dimension.tolerance_method = method;
        dimension.upper_tolerance = 0.3;
        dimension.lower_tolerance = 0.2;
    })
}

/// The upper value is above the lower one, and both start at one place after the nominal value.
fn assert_stacked(scene: &SheetScene, [nominal, upper, lower]: [&str; 3]) {
    let [value, upper, lower] = [nominal, upper, lower].map(|text| place(scene, text));
    assert_eq!(upper[0], lower[0]);
    assert!(value[0] < upper[0] && upper[1] > value[1] && value[1] > lower[1]);
}

#[test]
fn dimension_text_stacks_the_deviations_beside_the_value() {
    let drawn = with_method(Method::Deviation);
    assert_stacked(&drawn, ["40.00", "+0.30", "-0.20"]);
}

#[test]
fn dimension_text_stacks_two_limits_without_the_value() {
    let drawn = with_method(Method::LimitsStacked);
    let [upper, lower] = ["40.30", "39.80"].map(|text| place(&drawn, text));
    assert!(upper[0] == lower[0] && upper[1] > lower[1]);
    assert_eq!(drawn.texts.len(), 2);
}

#[test]
fn dimension_text_has_a_line_between_the_classes_of_a_fit() {
    let drawn = with_method(Method::LimitsFitsStacked);
    assert_stacked(&drawn, ["40.00", "H7", "h7"]);
    let start = place(&drawn, "H7")[0];
    let is_divider = |points: &Vec<[f64; 2]>| points[0] == [start, AT[1]];
    assert!(drawn.strokes.iter().any(|(_, points)| is_divider(points)));
}

#[test]
fn dimension_text_puts_the_limits_of_a_fit_between_parentheses() {
    let drawn = with_method(Method::LimitsFitsShowTolerance);
    assert_stacked(&drawn, ["40.00 H7", "+0.03", "+0.00"]);
    let [open, upper, close] = ["(", "+0.03", ")"].map(|text| place(&drawn, text)[0]);
    assert!(open < upper && upper < close);
}

#[test]
fn dimension_text_keeps_the_words_before_and_after_a_stack() {
    let drawn = scene(|dimension| {
        dimension.tolerance_method = Method::Deviation;
        dimension.text_template = "2x <<>> TYP".into();
    });
    let [before, upper, after] = ["2x 40.00", "+0.00", " TYP"].map(|text| place(&drawn, text)[0]);
    assert!(before < upper && upper < after);
}

/// The strokes that are not on the level of the dimension line and not an extension line.
fn frame(scene: &SheetScene) -> Vec<Vec<[f64; 2]>> {
    let near = |points: &Vec<[f64; 2]>| {
        let is_near = |at: &[f64; 2]| (at[0] - AT[0]).abs() < 40.0 && (at[1] - AT[1]).abs() < 10.0;
        points.iter().all(is_near) && points.iter().any(|at| at[1] != AT[1])
    };
    let strokes = scene.strokes.iter().map(|(_, points)| points.clone());
    strokes.filter(near).collect()
}

#[test]
fn dimension_text_puts_a_basic_value_in_a_rectangle() {
    assert!(frame(&with_method(Method::Default)).is_empty());
    let sides = frame(&with_method(Method::Basic));
    assert_eq!(sides.len(), 4, "{sides:?}");
    // The dimension line stops at the frame.
    let left = sides
        .iter()
        .flatten()
        .map(|at| at[0])
        .fold(f64::MAX, f64::min);
    let drawn = with_method(Method::Basic);
    let mut line = drawn.strokes.iter().flat_map(|(_, points)| points);
    assert!(line.any(|at| *at == [left, AT[1]]), "{left}");
}

#[test]
fn dimension_text_puts_the_label_the_value_and_the_rate_in_an_inspection_frame() {
    let drawn = |shape: DrawingInspectionShape| {
        scene(|dimension| {
            dimension.inspection_enabled = true;
            dimension.inspection_shape = shape;
            dimension.inspection_label = "A".into();
            dimension.inspection_rate = "100%".into();
        })
    };
    let round = drawn(DrawingInspectionShape::Rounded);
    let [label, value, rate] = ["A", "40.00", "100%"].map(|text| place(&round, text)[0]);
    assert!(label < value && value < rate);
    let outline = |scene: &SheetScene| {
        let strokes = frame(scene).into_iter();
        let closed = strokes.filter(|points| points.len() > 5 && points.first() == points.last());
        closed.map(|points| points.len()).collect::<Vec<_>>()
    };
    assert_eq!(outline(&round), [27], "two half circles");
    assert_eq!(outline(&drawn(DrawingInspectionShape::Angular)), [7]);
    assert_eq!(frame(&round).len(), 3, "the outline and two lines in it");
}
