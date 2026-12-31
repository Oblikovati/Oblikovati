// SPDX-License-Identifier: GPL-2.0-only
//! Lines that the user draws with the mouse, and what the window shows before the click (#4308).

use super::shape_fixture::no_parameters;
use crate::sketch::{
    LineRelation, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId as Id,
    SketchSpline2D, SketchSplineKind,
};
use crate::{SketchKernelService, SketchToolKind as Kind, SketchToolSlice, SketchWireSession};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;
use oblikovati_command_core::{
    CommandSlice, PanelValue, SketchRenderBatch, SketchRenderPlane, SketchRenderPrimitive, ToolPick,
};
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

/// Picks in centimetres; the tools read a number without a unit as millimetres.
fn points(items: &[&str]) -> Values {
    let picks = items.iter().map(|item| {
        let end = item.find(['~', '&']).unwrap_or(item.len());
        let (position, rest) = item.split_at(end);
        format!("{} cm{rest}", position.replace(',', " cm,"))
    });
    [("points".to_owned(), PanelValue::Selection(picks.collect()))].into()
}

fn draw(
    sketch: &mut Sketch2D,
    kind: Kind,
    values: &Values,
    session: &SketchWireSession,
) -> Vec<u64> {
    let mut ids = oblikovati_foundation::RecipeIdAllocator::default();
    ids.reserve_through(100);
    SketchToolSlice::new(kind)
        .edit_sketch(
            values,
            sketch,
            &no_parameters(),
            &mut ids,
            Some((session, 1)),
        )
        .unwrap_or_else(|cause| panic!("{values:?}: {cause}"))
        .0
}

fn relations(sketch: &Sketch2D) -> Vec<PlanarConstraint> {
    let rows = sketch.geometric_constraints();
    rows.map(|row| row.relation.clone()).collect()
}

fn ends(sketch: &Sketch2D, line: u64) -> [[f64; 2]; 2] {
    let ends = sketch.line(Id(line)).expect("line").endpoints;
    ends.map(|id| sketch.point(id).expect("point").position)
}

/// Lines 3 and, on request, a circle 5 around the point 4.
fn tilted_line() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, at) in [(1, [0., 0.]), (2, [3., 4.]), (4, [20., 0.])] {
        sketch.add_defining_point(Id(id), at).expect("point");
    }
    sketch.add_line(Id(3), [Id(1), Id(2)]).expect("line");
    sketch.add_circle(Id(5), Id(4), 2.).expect("circle");
    sketch
}

#[test]
fn a_line_near_the_level_becomes_exactly_level() {
    let session = SketchWireSession::default();
    for (end, vertical) in [("*10,0.05", false), ("*0.05,10", true)] {
        let mut sketch = Sketch2D::default();
        let made = draw(&mut sketch, Kind::Line, &points(&["*0,0", end]), &session);
        let line = Id(made[0]);
        let [a, b] = ends(&sketch, made[0]);
        let (along, expected) = if vertical {
            (b[0] - a[0], PlanarConstraint::LineVertical { line })
        } else {
            (b[1] - a[1], PlanarConstraint::LineHorizontal { line })
        };
        assert_eq!((along, relations(&sketch)), (0.0, vec![expected]));
    }
}

#[test]
fn a_typed_position_does_not_move() {
    let mut sketch = Sketch2D::default();
    let values = points(&["0,0", "10,0.05"]);
    let made = draw(
        &mut sketch,
        Kind::Line,
        &values,
        &SketchWireSession::default(),
    );
    assert_eq!(relations(&sketch), []);
    let [a, b] = ends(&sketch, made[0]);
    assert!((b[1] - a[1]) > 0.0);
}

#[test]
fn a_typed_length_keeps_its_size_in_the_aligned_direction() {
    let mut sketch = Sketch2D::default();
    let values = points(&["*0,0", "*10,0.05~7 cm"]);
    let made = draw(
        &mut sketch,
        Kind::Line,
        &values,
        &SketchWireSession::default(),
    );
    let [a, b] = ends(&sketch, made[0]);
    assert_eq!(b[1], a[1]);
    assert!((b[0] - a[0] - 7.0).abs() < 1e-9, "{b:?}");
}

#[test]
fn a_line_is_parallel_or_perpendicular_to_a_near_line() {
    let mut session = SketchWireSession::default();
    session.set_inference_scope(
        1,
        oblikovati_api::types::INFERENCE_SCOPE_ALL_GEOMETRY,
        Vec::new(),
    );
    for (end, relation) in [
        ("*13.01,3.99", LineRelation::Parallel),
        ("*6.01,2.99", LineRelation::Perpendicular),
    ] {
        let mut sketch = tilted_line();
        let made = draw(&mut sketch, Kind::Line, &points(&["*10,0", end]), &session);
        let lines = [Id(made[0]), Id(3)];
        assert_eq!(
            relations(&sketch),
            [PlanarConstraint::Lines { lines, relation }]
        );
        let [a, b] = ends(&sketch, made[0]);
        let (x, y) = (b[0] - a[0], b[1] - a[1]);
        let miss = match relation {
            LineRelation::Parallel => x * 4.0 - y * 3.0,
            _ => x * 3.0 + y * 4.0,
        };
        assert!(miss.abs() < 1e-9, "{relation:?}: {miss}");
    }
}

#[test]
fn a_closed_chain_relates_its_lines_to_each_other() {
    let mut sketch = Sketch2D::default();
    let corners = ["*0,0", "*8,6", "*5.01,9.99", "*-2.99,4", "*0,0"];
    let made = draw(
        &mut sketch,
        Kind::Line,
        &points(&corners),
        &SketchWireSession::default(),
    );
    assert_eq!((made.len(), sketch.points().len()), (4, 4));
    let found = relations(&sketch);
    let pairs = |wanted: LineRelation| {
        let of = |row: &&PlanarConstraint| matches!(row, PlanarConstraint::Lines { relation, .. } if *relation == wanted);
        found.iter().filter(of).count()
    };
    assert!(pairs(LineRelation::Perpendicular) >= 1, "{found:?}");
    let structure = sketch.analyze(&no_parameters(), 1e-9).expect("analysis");
    assert_eq!(
        structure.redundant_equations, 0,
        "no relation repeats another"
    );
}

#[test]
fn the_settings_and_the_scope_limit_the_relations() {
    let mut session = SketchWireSession::default();
    let mut settings = session.settings().clone();
    settings.auto_apply_constraints = false;
    session.set_settings(settings);
    let mut sketch = Sketch2D::default();
    let made = draw(
        &mut sketch,
        Kind::Line,
        &points(&["*0,0", "*10,0.05"]),
        &session,
    );
    assert_eq!(relations(&sketch), []);
    let [_, end] = ends(&sketch, made[0]);
    assert!((end[1] - 0.05).abs() < 1e-12, "{end:?}");
}

#[test]
fn a_point_on_a_curve_stays_on_the_curve() {
    let session = SketchWireSession::default();
    let mut sketch = tilted_line();
    let values = points(&["1.5,2&3", "18.4,1.2&5"]);
    let made = draw(&mut sketch, Kind::Line, &values, &session);
    let [first, second] = sketch.line(Id(made[0])).expect("line").endpoints;
    let found = relations(&sketch);
    let on_line = PlanarConstraint::PointOnLine {
        point: first,
        line: Id(3),
    };
    let on_circle = PlanarConstraint::PointOnCircularCurve {
        point: second,
        curve: Id(5),
    };
    assert!(
        found.contains(&on_line) && found.contains(&on_circle),
        "{found:?}"
    );
}

fn command(kind: Kind) -> String {
    let descriptor = SketchToolSlice::new(kind).command_descriptor();
    descriptor.into_option().expect("command").id
}

fn preview(kind: Kind, values: &Values, pick: ToolPick, sketch: &Sketch2D) -> SketchRenderBatch {
    let id = command(kind);
    let session = SketchWireSession::default();
    let strokes = SketchKernelService::preview_click(
        (Some((id.as_str(), values)), Some(&pick)),
        (&[], &[], &[]),
        (sketch, SketchRenderPlane::XY),
        &no_parameters(),
        (&session, 1),
    );
    strokes.sample(0.01, &Default::default()).expect("strokes")
}

fn paths(batch: &SketchRenderBatch) -> Vec<Vec<[f64; 2]>> {
    let items = batch.items.iter().filter_map(|item| match &item.primitive {
        SketchRenderPrimitive::Paths2D {
            paths, transient, ..
        } => {
            assert!(transient, "a preview is not a part of the document");
            Some(paths.clone())
        }
        _ => None,
    });
    items.flatten().collect()
}

#[test]
fn the_preview_shows_the_aligned_line_and_changes_nothing() {
    let sketch = Sketch2D::default();
    let first = points(&["*0,0"]);
    let batch = preview(Kind::Line, &first, ToolPick::Point2D([10., 0.05]), &sketch);
    assert_eq!(paths(&batch), [vec![[0., 0.], [10., 0.]]]);
    assert!(sketch.lines().is_empty());
}

#[test]
fn a_tool_that_needs_more_points_shows_a_guide_line() {
    let values = points(&["0,0"]);
    let batch = preview(
        Kind::ThreePointArc,
        &values,
        ToolPick::Point2D([3., 1.]),
        &Sketch2D::default(),
    );
    assert_eq!(paths(&batch), [vec![[0., 0.], [3., 1.]]]);
    let none = preview(
        Kind::ThreePointArc,
        &points(&[]),
        ToolPick::Point2D([3., 1.]),
        &Sketch2D::default(),
    );
    assert!(none.items.is_empty());
}

/// Spline-interpolation-02 and -17: after a click, the pointer is on the point of that click.
#[test]
fn a_spline_preview_does_not_use_the_last_point_two_times() {
    let sketch = Sketch2D::default();
    let shown = |clicks: &[&str], pointer| {
        let pointer = ToolPick::Point2D(pointer);
        paths(&preview(Kind::Spline, &points(clicks), pointer, &sketch))
    };
    assert!(shown(&["0,0"], [0., 0.]).is_empty());
    let after_click = shown(&["0,0", "4,1"], [4., 1.]);
    assert_eq!(after_click, shown(&["0,0"], [4., 1.]));
    assert_eq!(after_click.len(), 1);
}

#[test]
fn a_circle_preview_is_round() {
    let batch = preview(
        Kind::Circle,
        &points(&["1,1"]),
        ToolPick::Point2D([3., 1.]),
        &Sketch2D::default(),
    );
    let round = paths(&batch)
        .into_iter()
        .max_by_key(Vec::len)
        .expect("circle");
    assert!(round.len() > 8);
    assert!(
        round
            .iter()
            .all(|at| ((at[0] - 1.).hypot(at[1] - 1.) - 2.).abs() < 1e-9)
    );
}

#[test]
fn a_split_preview_shows_the_changed_copy_and_the_used_line() {
    let mut sketch = tilted_line();
    let fixed = PlanarConstraint::LineHorizontal { line: Id(3) };
    assert!(sketch.add_constraint(SketchConstraintId(9), fixed).is_ok());
    let sketch = tilted_line();
    let pick = ToolPick::Entity {
        id: "3@1.5,2".into(),
        role: "curve".into(),
    };
    let batch = preview(Kind::Split, &Values::new(), pick, &sketch);
    let shown = paths(&batch);
    assert!(
        shown.contains(&vec![[0., 0.], [3., 4.]]),
        "the line now: {shown:?}"
    );
    assert_eq!(sketch.lines().len(), 1, "the document stays the same");
}

#[test]
fn the_cursor_shows_the_entity_and_the_selection_without_a_command() {
    let sketch = tilted_line();
    let pick = ToolPick::Entity {
        id: "3".into(),
        role: "curve".into(),
    };
    let strokes = SketchKernelService::preview_click(
        (None, Some(&pick)),
        (&[5], &[], &[]),
        (&sketch, SketchRenderPlane::XY),
        &no_parameters(),
        (&SketchWireSession::default(), 1),
    );
    let batch = strokes.sample(0.01, &Default::default()).expect("strokes");
    let shown = paths(&batch);
    assert_eq!(shown.len(), 2);
    assert_eq!(shown[1], [[0., 0.], [3., 4.]]);
}

/// Ellipse outline (#4430): the selected relation shows which half axis it holds level.
#[test]
fn a_selected_relation_of_an_ellipse_shows_its_axis() {
    let (point, ellipse) = (Id(1), Id(2));
    let mut sketch = Sketch2D::default();
    sketch.add_point(point, [1., 1.]).unwrap();
    sketch
        .add_ellipse_xy(ellipse, point, [1., 0.], [4., 2.])
        .unwrap();
    let relation = PlanarConstraint::EllipseAxisAlignment {
        ellipse,
        major_axis: true,
        vertical: false,
    };
    sketch
        .add_constraint(SketchConstraintId(3), relation)
        .unwrap();
    for (chosen, expected) in [(vec![3], vec![vec![[1., 1.], [5., 1.]]]), (vec![], vec![])] {
        let strokes = SketchKernelService::preview_click(
            (None, None),
            (&[], &chosen, &[]),
            (&sketch, SketchRenderPlane::XY),
            &no_parameters(),
            (&SketchWireSession::default(), 1),
        );
        let batch = strokes.sample(0.01, &Default::default()).expect("strokes");
        assert_eq!(paths(&batch), expected);
    }
}

/// Constraint-glyph-hover: the geometry of the relation below the pointer is green, also when the
/// relation is selected.
#[test]
fn a_pointed_out_curve_is_above_its_selection_color() {
    let mut sketch = Sketch2D::default();
    for (id, at) in [(1, [0., 0.]), (2, [2., 0.])] {
        sketch.add_point(Id(id), at).unwrap();
    }
    sketch.add_line(Id(3), [Id(1), Id(2)]).unwrap();
    let strokes = SketchKernelService::preview_click(
        (None, None),
        (&[3], &[], &[]),
        (&sketch, SketchRenderPlane::XY),
        &no_parameters(),
        (&SketchWireSession::default(), 1),
    );
    let gone = 99;
    let strokes =
        SketchKernelService::point_out(strokes, SketchRenderPlane::XY, &sketch, &[3, gone]);
    let palette = oblikovati_command_core::SketchOverlayPalette::default();
    let batch = strokes.sample(0.01, &palette).expect("strokes");
    let colors: Vec<_> = batch
        .items
        .iter()
        .filter_map(|item| match &item.primitive {
            SketchRenderPrimitive::Paths2D { color, .. } => Some(color.clone()),
            _ => None,
        })
        .collect();
    let [selected, pointed] = &colors[..] else {
        panic!("expected two strokes of the line, got {colors:?}");
    };
    assert_eq!(*selected, palette.selected);
    assert!(
        pointed.g > 0.8 && pointed.r < 0.3 && pointed.b < 0.5,
        "{pointed:?}"
    );
}

/// A selected handle has its line and a marker at each end; a segment of a polygon has only its
/// line, because the vertices are there already (#4430).
#[test]
fn a_selected_part_of_a_spline_shows_without_its_curve() {
    let fit = SketchSplineKind::Fit {
        method: SPLINE_FIT_SMOOTH,
    };
    for (kind, marks) in [(SketchSplineKind::Control, 0), (fit, 2)] {
        let mut sketch = Sketch2D::default();
        for (id, at) in [(1, [0., 0.]), (2, [2., 2.]), (3, [4., 0.])] {
            sketch.add_defining_point(Id(id), at).unwrap();
        }
        let points = vec![Id(1), Id(2), Id(3)];
        let spline = SketchSpline2D::new(Id(9), points, false, kind).unwrap();
        sketch.add_spline(spline).unwrap();
        let line = sketch.spline_part_line((Id(9), 0)).expect("a line");
        let strokes = SketchKernelService::preview_click(
            (None, None),
            (&[], &[], &[(Id(9), 0)]),
            (&sketch, SketchRenderPlane::XY),
            &no_parameters(),
            (&SketchWireSession::default(), 1),
        );
        let batch = strokes.sample(0.01, &Default::default()).expect("strokes");
        assert_eq!(paths(&batch), [line.to_vec()]);
        assert_eq!(batch.items.len(), 1 + marks);
    }
}

/// The factor zero removes the circle, thus its preview has no stroke of the circle (scale-10). The
/// refused factor -1 shows the circle again (scale-11).
#[test]
fn the_preview_of_scale_replaces_the_selected_circle() {
    let mut sketch = Sketch2D::default();
    sketch.add_defining_point(Id(1), [2., 1.]).unwrap();
    sketch.add_circle(Id(2), Id(1), 1.).unwrap();
    let strokes_at = |factor: &str| {
        let values = Values::from([
            ("entities".into(), PanelValue::Selection(vec!["2".into()])),
            (
                "points".into(),
                PanelValue::Selection(vec!["2 cm,1 cm".into()]),
            ),
            ("base_point".into(), PanelValue::Toggle(true)),
            ("primary".into(), PanelValue::Expression(factor.into())),
        ]);
        let strokes = SketchKernelService::preview_click(
            (Some(("Sketch.Scale", &values)), None),
            (&[], &[], &[]),
            (&sketch, SketchRenderPlane::XY),
            &no_parameters(),
            (&SketchWireSession::default(), 1),
        );
        let batch = strokes.sample(0.01, &Default::default()).expect("strokes");
        paths(&batch).len()
    };
    assert_eq!(strokes_at("0"), 0);
    assert_eq!(strokes_at("-1"), 1);
}

/// Viewport-entity-interaction:32: a click selects the line, and the line stays green below the
/// pointer until the pointer goes away.
#[test]
fn a_selected_line_below_the_pointer_is_green() {
    let sketch = tilted_line();
    let last_color = |pick: Option<&ToolPick>| {
        let strokes = SketchKernelService::preview_click(
            (None, pick),
            (&[3], &[], &[]),
            (&sketch, SketchRenderPlane::XY),
            &no_parameters(),
            (&SketchWireSession::default(), 1),
        );
        let batch = strokes.sample(0.01, &Default::default()).expect("strokes");
        let mut colors = batch.items.iter().filter_map(|item| match &item.primitive {
            SketchRenderPrimitive::Paths2D { color, .. } => Some(color.clone()),
            _ => None,
        });
        colors.next_back().expect("a stroke of the line")
    };
    let selected = oblikovati_command_core::SketchOverlayPalette::default().selected;
    assert_eq!(last_color(None), selected);
    let below = ToolPick::Entity {
        id: "3".into(),
        role: "curve".into(),
    };
    let color = last_color(Some(&below));
    assert!(color.g > 0.8 && color.r < 0.3, "{color:?}");
}
