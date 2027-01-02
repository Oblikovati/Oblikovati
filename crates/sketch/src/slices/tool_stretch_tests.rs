// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::slices::SketchToolKind;

/// Two lines with the common corner (2, 0).
fn corner() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, place) in [(1, [0.0, 0.0]), (2, [2.0, 0.0]), (3, [2.0, 1.0])] {
        let point = sketch.add_defining_point(SketchEntityId(id), place);
        point.expect("a point");
    }
    for (line, ends) in [(10, [1, 2]), (11, [2, 3])] {
        let ends = ends.map(SketchEntityId);
        sketch.add_line(SketchEntityId(line), ends).expect("a line");
    }
    sketch
}

fn values(points: &[&str], fields: &[(&str, &str)]) -> BTreeMap<String, PanelValue> {
    let selection = |picks: &[&str]| {
        PanelValue::Selection(picks.iter().map(|pick| (*pick).to_owned()).collect())
    };
    let mut values = BTreeMap::from([
        ("entities".to_owned(), selection(&["10"])),
        ("points".to_owned(), selection(points)),
    ]);
    for (field, value) in fields {
        values.insert((*field).into(), PanelValue::Text((*value).into()));
    }
    values
}

fn edited(kind: SketchToolKind, values: &BTreeMap<String, PanelValue>) -> Result<Sketch2D, String> {
    let (mut sketch, sheet) = (corner(), ParameterSheet::new(Default::default()));
    let mut ids = RecipeIdAllocator::default();
    ids.reserve_through(100);
    let tool = SketchToolSlice::new(kind);
    let done = tool.edit_sketch(values, &mut sketch, &sheet, &mut ids, None);
    done.map(|_| sketch).map_err(|cause| cause.to_string())
}

fn ends(sketch: &Sketch2D, line: u64) -> [[f64; 2]; 2] {
    let line = sketch.line(SketchEntityId(line)).expect("a line");
    line.endpoints
        .map(|end| sketch.point(end).expect("an end").position)
}

#[test]
fn a_stretch_takes_the_corner_with_it_or_leaves_it() {
    let points = ["0 cm,0 cm", "0 cm,1 cm"];
    let kept = edited(SketchToolKind::Stretch, &values(&points, &[])).expect("a stretch");
    assert_eq!(ends(&kept, 10), [[0.0, 1.0], [2.0, 1.0]]);
    assert_eq!(ends(&kept, 11), [[2.0, 1.0], [2.0, 1.0]]);
    let free = values(&points, &[("break", "on")]);
    let free = edited(SketchToolKind::Stretch, &free).expect("a stretch");
    assert_eq!(ends(&free, 10), [[0.0, 1.0], [2.0, 1.0]]);
    assert_eq!(ends(&free, 11), [[2.0, 0.0], [2.0, 1.0]]);
}

/// Scale-08: a curve of the size zero is not geometry.
#[test]
fn the_factor_zero_removes_the_curve_and_a_negative_factor_is_refused() {
    let scaled = |factor| {
        edited(
            SketchToolKind::Scale,
            &values(&["0,0"], &[("primary", factor)]),
        )
    };
    assert_eq!(
        ends(&scaled("2").expect("twice"), 10),
        [[0.0, 0.0], [4.0, 0.0]]
    );
    let gone = scaled("0").expect("zero is a factor");
    assert!(gone.line(SketchEntityId(10)).is_err() && gone.line(SketchEntityId(11)).is_ok());
    for refused in ["-1", "2/", "10 mm", ""] {
        assert!(scaled(refused).is_err(), "{refused:?}");
    }
}

#[test]
fn begin_stretch_gives_the_picks_and_the_distance() {
    let (mut sketch, sheet) = (corner(), ParameterSheet::new(Default::default()));
    let tool = SketchToolSlice::new(SketchToolKind::Stretch);
    let picks = values(&["1 cm,0 cm", "3 cm,-1 cm"], &[]);
    let plan = tool.begin_stretch(&picks, &mut sketch, &sheet, &mut Default::default());
    assert_eq!(plan.expect("a plan"), (vec![10], [2.0, -1.0]));
    assert_eq!(sketch, corner(), "the relations stay without an answer");
}

/// The entities that the preview of Stretch draws for the pick `picked`.
fn previewed(picked: &str, fields: &[(&str, &str)]) -> Vec<u64> {
    let mut values = values(&["2 cm,0 cm", "3 cm,0 cm"], fields);
    values.insert(
        "entities".into(),
        PanelValue::Selection(vec![picked.into()]),
    );
    let (mut sketch, sheet) = (corner(), ParameterSheet::new(Default::default()));
    let mut ids = RecipeIdAllocator::default();
    ids.reserve_through(100);
    let tool = SketchToolSlice::new(SketchToolKind::Stretch);
    let shown = tool.edit_sketch(&values, &mut sketch, &sheet, &mut ids, None);
    let shown = shown.expect("a stretch");
    shown.0
}

#[test]
fn the_preview_of_an_end_point_has_the_lines_at_this_point() {
    assert_eq!(previewed("1", &[]), [1, 10]);
    assert_eq!(previewed("2", &[]), [2, 10, 11]);
}

#[test]
fn the_preview_of_a_line_has_the_line_that_follows_it() {
    assert_eq!(previewed("10", &[]), [10, 11]);
    assert_eq!(previewed("10", &[("break", "on")]), [10]);
}
