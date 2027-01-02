// SPDX-License-Identifier: GPL-2.0-only
//! Fit points, handles, and control polygons of the splines in a sketch (#4308).

use super::display::sample_display_batch;
use super::types::{
    SketchLineStyle, SketchOverlayPalette, SketchRenderPrimitive as Stroke, ViewportSketchDisplay,
    ViewportSketchSelection,
};
use crate::document_sketch::DocumentSketchId;
use crate::sketch::{Sketch2D, SketchEntityId as Id, SketchPlane, SketchSplineHandle2D};
use oblikovati_api::types::Rgba;

const SKETCH: DocumentSketchId = DocumentSketchId(500);
const SPLINE: Id = Id(5);
const POINTS: [[f64; 2]; 4] = [[0., 0.], [3., 4.], [6., 4.], [9., 0.]];

fn palette() -> SketchOverlayPalette {
    let gray = |r| Rgba {
        r,
        g: r,
        b: r,
        a: 1.0,
    };
    SketchOverlayPalette {
        geometry: gray(0.1),
        construction: gray(0.5),
        selected: gray(0.9),
        ..Default::default()
    }
}

fn points() -> (Sketch2D, Vec<Id>) {
    let mut sketch = Sketch2D::default();
    for (id, at) in (1..).zip(POINTS) {
        sketch.add_defining_point(Id(id), at).expect("point");
    }
    (sketch, (1..=4).map(Id).collect())
}

fn fit_spline() -> Sketch2D {
    let (mut sketch, points) = points();
    sketch
        .add_interpolation_spline(5, points, false, "")
        .expect("spline");
    sketch
}

fn control_spline(closed: bool) -> Sketch2D {
    let (mut sketch, points) = points();
    sketch
        .add_control_spline(5, points, closed)
        .expect("spline");
    sketch
}

/// The marks near a spline have no entity key. Each is a path or a point, with its color.
struct Marks {
    paths: Vec<(SketchLineStyle, f32, Vec<[f64; 2]>)>,
    points: Vec<(f32, [f64; 2])>,
}

fn marks(geometry: Sketch2D, selection: &ViewportSketchSelection) -> Marks {
    let sketch = ViewportSketchDisplay {
        working_scale: 1.,
        sketch: SKETCH,
        plane: SketchPlane::xy(),
        geometry,
        text_declines: Vec::new(),
        blocks: Vec::new(),
        line_color: None,
        curvature: Vec::new(),
        entity_states: Default::default(),
        wrapped_cylinder: None,
        line_types: Vec::new(),
    };
    let batch = sample_display_batch(&[sketch], 0.01, &palette(), selection).expect("strokes");
    let mut marks = Marks {
        paths: Vec::new(),
        points: Vec::new(),
    };
    for item in batch
        .items
        .into_iter()
        .filter(|item| item.entity_key.is_none())
    {
        match item.primitive {
            Stroke::Paths2D {
                mut paths,
                color,
                line_style,
                ..
            } => {
                marks.paths.push((line_style, color.r, paths.remove(0)));
            }
            Stroke::Point2D {
                position, color, ..
            } => marks.points.push((color.r, position)),
            other => panic!("{other:?}: expected a planar mark"),
        }
    }
    marks
}

#[test]
fn fit_points_show_without_handles_until_the_curve_is_selected() {
    let plain = marks(fit_spline(), &Default::default());
    assert!(plain.paths.is_empty());
    assert_eq!(plain.points, POINTS.map(|at| (0.1, at)));

    let mut selection = ViewportSketchSelection {
        entities: vec![(SKETCH, SPLINE), (SKETCH, Id(2))],
        ..Default::default()
    };
    let selected = marks(fit_spline(), &selection);
    assert_eq!(selected.points[1], (0.9, POINTS[1]));
    let bars: Vec<_> = selected
        .paths
        .iter()
        .filter(|path| path.0 == SketchLineStyle::Dash)
        .collect();
    let rings = selected
        .paths
        .iter()
        .filter(|path| path.0 == SketchLineStyle::Solid)
        .count();
    assert_eq!((bars.len(), rings), (4, 4));
    // The extent of the points is 9 by 4, and a handle reaches 14 % of its diagonal to each side.
    let reach = 9.0_f64.hypot(4.0) * 0.14;
    for ((_, color, bar), at) in bars.iter().zip(POINTS) {
        assert_eq!(*color, 0.1);
        let middle = [(bar[0][0] + bar[1][0]) / 2., (bar[0][1] + bar[1][1]) / 2.];
        assert!(
            (middle[0] - at[0]).hypot(middle[1] - at[1]) < 1e-9,
            "{bar:?} at {at:?}"
        );
        let length = (bar[1][0] - bar[0][0]).hypot(bar[1][1] - bar[0][1]);
        assert!((length - 2. * reach).abs() < 1e-9, "{length}");
    }
    selection.spline_handles_hidden = true;
    assert!(marks(fit_spline(), &selection).paths.is_empty());
}

#[test]
fn an_active_handle_shows_its_end_and_the_opposite_end() {
    let mut sketch = fit_spline();
    sketch.add_defining_point(Id(6), [4., 6.]).expect("point");
    let handle = SketchSplineHandle2D::new(SPLINE, 1, Id(6)).expect("handle");
    sketch.add_spline_handle(handle).expect("active handle");
    let bar = |selection: &ViewportSketchSelection| {
        let shown = marks(sketch.clone(), selection);
        assert_eq!(shown.paths.len(), 2, "one bar and one ring");
        let ring = &shown.paths[1].2;
        let radius = 1.0_f64.hypot(2.0) * 0.12;
        for at in ring {
            assert!(((at[0] - 3.).hypot(at[1] - 4.) - radius).abs() < 1e-9);
        }
        shown.paths[0].clone()
    };
    let expected = vec![[2., 2.], [4., 6.]];
    let dash = SketchLineStyle::Dash;
    assert_eq!(bar(&Default::default()), (dash, 0.1, expected.clone()));
    let picked = ViewportSketchSelection {
        spline_handles: vec![(SKETCH, SPLINE, 1)],
        ..Default::default()
    };
    assert_eq!(bar(&picked), (dash, 0.9, expected));
}

#[test]
fn a_selected_handle_that_is_not_active_shows_alone() {
    let picked = ViewportSketchSelection {
        spline_handles: vec![(SKETCH, SPLINE, 2)],
        ..Default::default()
    };
    let shown = marks(fit_spline(), &picked);
    assert_eq!(shown.paths.len(), 2);
    assert!(shown.paths.iter().all(|path| path.1 == 0.9));
}

#[test]
fn a_control_polygon_goes_through_the_vertices() {
    for (closed, count) in [(false, 3), (true, 4)] {
        let selection = ViewportSketchSelection {
            spline_polygon_segments: vec![(SKETCH, SPLINE, 1)],
            entities: vec![(SKETCH, Id(4))],
            ..Default::default()
        };
        let shown = marks(control_spline(closed), &selection);
        assert_eq!((shown.paths.len(), shown.points.len()), (count, 4));
        let expected = |index: usize| vec![POINTS[index], POINTS[(index + 1) % 4]];
        for (index, (style, color, path)) in shown.paths.iter().enumerate() {
            let segment_color = if index == 1 { 0.9 } else { 0.5 };
            assert_eq!((*style, *color), (SketchLineStyle::Dot, segment_color));
            assert_eq!(*path, expected(index));
        }
        assert_eq!((shown.points[0].0, shown.points[3].0), (0.1, 0.9));
        let mut without_polygon = control_spline(closed);
        without_polygon
            .set_spline_polygon_visible(SPLINE, false)
            .expect("control spline");
        let hidden = marks(without_polygon, &selection);
        assert!(hidden.paths.is_empty() && hidden.points.is_empty());
    }
}
