// SPDX-License-Identifier: GPL-2.0-only
//! Horizontal and vertical distances for the next point of a tool (#4430).

use super::{
    SketchToolKind as Kind, SketchToolSlice,
    tool_cartesian::{mark_distances, takes_mode},
    tool_recipe::SketchToolRecipe,
    tool_steps::{check_pick, shown_sizes, step_fields},
};
use crate::sketch::Sketch2D;
use oblikovati_api::wire::AddDimensionArgs;
use oblikovati_command_core::{PanelValue, SketchPickCheck};
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;

const ROUNDED: f64 = 1.0e-9; // tol:test

fn sheet() -> ParameterSheet {
    ParameterSheet::new(UnitsOfMeasure::default())
}

fn tool(kind: Kind, points: &[&str], typed: [&str; 2]) -> SketchToolRecipe {
    let mut recipe = SketchToolRecipe::new(kind);
    assert!(takes_mode(
        &mut recipe,
        "cartesian",
        &PanelValue::Toggle(true)
    ));
    recipe.points = points.iter().map(|point| (*point).into()).collect();
    for (id, text) in ["dx", "dy"].into_iter().zip(typed) {
        recipe.fields.insert(id.into(), text.into());
    }
    recipe
}

fn fields(recipe: &SketchToolRecipe) -> Vec<&'static str> {
    step_fields(recipe).map(|field| field.label).collect()
}

fn drawn(recipe: &SketchToolRecipe) -> (Sketch2D, Vec<AddDimensionArgs>) {
    let mut sketch = Sketch2D::default();
    let mut ids = RecipeIdAllocator::default();
    let edited = SketchToolSlice::new(recipe.kind).edit_sketch(
        &recipe.to_values(),
        &mut sketch,
        &sheet(),
        &mut ids,
        None,
    );
    let (_, sizes) = edited.expect("the shape");
    (sketch, sizes)
}

fn line_vector(sketch: &Sketch2D) -> [f64; 2] {
    let [start, end] = sketch.lines()[0].endpoints;
    let [start, end] = [start, end].map(|id| sketch.point(id).expect("an end").position);
    [end[0] - start[0], end[1] - start[1]]
}

fn orientations(sizes: &[AddDimensionArgs]) -> Vec<(&str, &str)> {
    let rows = sizes.iter();
    rows.map(|size| (size.orientation.as_str(), size.expression.as_str()))
        .collect()
}

#[test]
fn the_mode_changes_the_fields_of_a_length_and_an_angle_only() {
    let mut line = tool(Kind::Line, &["0,0"], ["", ""]);
    assert_eq!(fields(&line), ["Horizontal", "Vertical"]);
    takes_mode(&mut line, "cartesian", &PanelValue::Toggle(false));
    assert_eq!(fields(&line), ["Length", "Angle"]);
    let arc = tool(Kind::CenterPointArc, &["0,0"], ["", ""]);
    assert_eq!(fields(&arc), ["Radius", "Start Angle"]);
    let circle = tool(Kind::Circle, &["0,0"], ["", ""]);
    assert_eq!(fields(&circle), ["Diameter"]);
}

#[test]
fn a_new_mode_drops_the_typed_size_of_the_old_one() {
    let mut line = tool(Kind::Line, &["0,0"], ["3 mm", ""]);
    takes_mode(&mut line, "cartesian", &PanelValue::Toggle(true));
    assert_eq!(line.text("dx"), "3 mm", "the same mode keeps it");
    takes_mode(&mut line, "cartesian", &PanelValue::Toggle(false));
    assert_eq!(line.text("dx"), "");
}

#[test]
fn a_line_has_the_typed_distances_on_the_side_of_the_pointer() {
    let mut line = tool(Kind::Line, &["0,0"], ["30 mm", "20 mm"]);
    let end = mark_distances(&mut line, "*-1 cm,4 cm".into());
    line.points.push(end);
    let (sketch, sizes) = drawn(&line);
    let [x, y] = line_vector(&sketch);
    assert!(
        (x + 3.0).abs() < ROUNDED && (y - 2.0).abs() < ROUNDED,
        "{x} {y}"
    );
    let expected = [("horizontal", "30 mm"), ("vertical", "20 mm")];
    assert_eq!(orientations(&sizes), expected);
}

#[test]
fn the_pointer_gives_the_distance_that_is_not_typed() {
    let mut line = tool(Kind::Line, &["0,0"], ["", "20 mm"]);
    let end = mark_distances(&mut line, "*1.25 cm,4 cm".into());
    line.points.push(end);
    let (sketch, sizes) = drawn(&line);
    assert_eq!(line_vector(&sketch), [1.25, 2.0]);
    assert_eq!(orientations(&sizes), [("vertical", "20 mm")]);
}

#[test]
fn a_slot_and_a_centered_line_have_the_full_distances() {
    for kind in [Kind::StraightSlot, Kind::ThreePointRectangle] {
        let shape = tool(kind, &["0,0", "1,1", "0,1"], ["30 mm", "40 mm"]);
        let (_, sizes) = drawn(&shape);
        assert_eq!(sizes.len(), 2, "{kind:?}: {sizes:?}");
    }
    let line = tool(Kind::MidpointLine, &["0,0", "1,1"], ["30 mm", "40 mm"]);
    let (sketch, sizes) = drawn(&line);
    assert_eq!(line_vector(&sketch).map(f64::abs), [3.0, 4.0]);
    assert_eq!(sizes.len(), 2);
}

#[test]
fn one_distance_can_be_zero_but_not_both_and_none_is_negative() {
    let check = |typed: [&str; 2]| {
        let before = tool(Kind::Line, &["0,0"], typed);
        let mut after = before.clone();
        let end = mark_distances(&mut after, "*1 cm,1 cm".into());
        after.points.push(end);
        check_pick(&before, &after, &Sketch2D::default(), &sheet())
    };
    assert_eq!(check(["10 mm", "0"]), SketchPickCheck::Fits);
    assert!(matches!(check(["0", "0"]), SketchPickCheck::Refused { .. }));
    let refused = SketchPickCheck::Refused {
        field: Some("dx"),
        reason: None,
    };
    assert_eq!(check(["-1", "2"]), refused);
}

#[test]
fn an_empty_field_shows_the_distance_at_the_pointer() {
    let line = tool(Kind::Line, &["0,0", "*-3 cm,4 cm"], ["", ""]);
    let shown = shown_sizes(&line, &Sketch2D::default(), &sheet()).expect("the distances");
    let expected = [("dx", "30.000 mm"), ("dy", "40.000 mm")];
    assert_eq!(shown, expected.map(|(id, text)| (id, text.to_owned())));
}
