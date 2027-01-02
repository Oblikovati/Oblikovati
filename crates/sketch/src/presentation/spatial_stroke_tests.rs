// SPDX-License-Identifier: GPL-2.0-only
//! The strokes of a 3D sketch, and the curve or the point at the cursor (#4308).

use super::spatial::SpatialStrokes;
use super::types::{SketchRenderBatch, SketchRenderPrimitive as Stroke};
use crate::document_sketch::{DocumentSketchId, DocumentSketches};
use crate::sketch::SketchEntityId as Id;
use crate::spatial_sketch::*;
use std::f64::consts::{FRAC_PI_2, PI};

const SKETCH: DocumentSketchId = DocumentSketchId(700);

fn points() -> Vec<SpatialSketchPoint> {
    let at = [
        [0., 0., 0.],
        [2., 0., 0.],
        [0., 2., 0.],
        [0., 0., 5.],
        [4., 4., 4.],
    ];
    let points = (1..).zip(at);
    points
        .map(|(id, position)| SpatialSketchPoint {
            id: Id(id),
            position,
        })
        .collect()
}

/// A line 10, a quarter arc 11, a circle 12, a control spline 13, a helix 14, a projected edge 15,
/// and a silhouette 16.
fn sketch() -> SpatialSketch {
    let line = SpatialSketchLine {
        id: Id(10),
        endpoints: [Id(4), Id(5)],
        construction: false,
    };
    let arc = SpatialSketchArc {
        id: Id(11),
        center: Id(1),
        start: Id(2),
        end: Id(3),
        normal: [0., 0., 1.],
        radius: 2.,
        sweep_radians: FRAC_PI_2,
        construction: false,
    };
    let base = SpatialSketch::with_complete_spatial_geometry(
        SKETCH,
        None,
        points(),
        vec![line],
        Vec::new(),
        vec![spline()],
        Vec::new(),
        vec![helix()],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        true,
    );
    let base = base.expect("sketch");
    let base = base.with_points_arcs_and_dimensions(points(), vec![arc], Vec::new());
    let base = base
        .expect("arc")
        .with_circles(vec![circle()])
        .expect("circle");
    let base = base.with_included_curves(vec![included()]).expect("edge");
    base.with_silhouette_curves(vec![silhouette()])
        .expect("silhouette")
}

fn helix() -> SpatialSketchHelix {
    SpatialSketchHelix {
        id: Id(14),
        axis_start: [20., 0., 0.],
        axis_end: [20., 0., 4.],
        start_point: [21., 0., 0.],
        diameter: 2.,
        pitch: 2.,
        revolutions: 2.,
        taper_radians: 0.,
        clockwise: false,
        start_angle_radians: 0.,
        construction: false,
        endpoints: None,
        variation: Default::default(),
    }
}

fn circle() -> SpatialSketchCircle {
    SpatialSketchCircle {
        id: Id(12),
        center: [10., 0., 1.],
        normal: [0., 0., 1.],
        x_axis: [1., 0., 0.],
        radius: 3.,
        construction: false,
    }
}

fn spline() -> SpatialSketchControlVertexSpline {
    SpatialSketchControlVertexSpline {
        id: Id(13),
        control_vertices: vec![Id(1), Id(2), Id(4), Id(5)],
        construction: false,
        polygon_visible: false,
        kind: SpatialSplineKind::ControlVertex,
    }
}

fn included() -> SpatialSketchIncludedCurve {
    SpatialSketchIncludedCurve {
        id: Id(15),
        endpoints: [Id(3), Id(5)],
        samples: vec![[0., 2., 0.], [1., 5., 1.], [4., 4., 4.]],
        source_edge_key: vec![1],
        link_broken: false,
        construction: false,
    }
}

fn silhouette() -> SpatialSketchSilhouetteCurve {
    SpatialSketchSilhouetteCurve {
        id: Id(16),
        ordinal: 1,
        body_name: "Solid1".into(),
        direction_label: "Z".into(),
        direction: [0., 0., 1.],
        exclude_straight_faces: false,
        exclude_internal_faces: false,
        excluded_faces: Vec::new(),
        segments: vec![
            [[30., 0., 0.], [31., 0., 0.]],
            [[31., 0., 0.], [31., 1., 0.]],
        ],
        arcs: vec![SpatialSilhouetteArc {
            round: None,
            path: vec![[31., 1., 0.], [30., 2., 0.], [30., 0., 0.]],
        }],
        construction: false,
    }
}

fn paths(sketch: &SpatialSketch, entity: u64, deflection: f64) -> Vec<Vec<[f64; 3]>> {
    let strokes = SpatialStrokes::capture(sketch).strokes(deflection);
    let own = strokes.into_iter().filter(|(id, _)| id.0 == entity);
    own.map(|(_, stroke)| stroke.expect("a shape")).collect()
}

fn gap(a: [f64; 3], b: [f64; 3]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}

#[test]
fn each_curve_is_drawn_through_its_own_geometry() {
    let sketch = sketch();
    let path = |id| paths(&sketch, id, 0.01).remove(0);
    assert_eq!(path(10), [[0., 0., 5.], [4., 4., 4.]]);
    let arc = path(11);
    assert!(
        arc.iter()
            .all(|at| (at[0].hypot(at[1]) - 2.).abs() < 1e-9 && at[2] == 0.)
    );
    assert!(gap(arc[0], [2., 0., 0.]) < 1e-9 && gap(arc[arc.len() - 1], [0., 2., 0.]) < 1e-9);
    let circle = path(12);
    assert!(
        circle
            .iter()
            .all(|&at| (gap(at, [10., 0., 1.]) - 3.).abs() < 1e-9)
    );
    let spline = path(13);
    assert!(gap(spline[0], [0.; 3]) < 1e-9 && gap(spline[spline.len() - 1], [4.; 3]) < 1e-9);
    let helix = path(14);
    assert!(
        helix
            .iter()
            .all(|at| ((at[0] - 20.).hypot(at[1]) - 1.).abs() < 1e-9)
    );
    assert!((helix[helix.len() - 1][2] - 4.).abs() < 1e-9);
    assert_eq!(path(15), included().samples);
    let lines = silhouette().segments.into_iter().map(Vec::from);
    let arcs = silhouette().arcs.into_iter().map(|arc| arc.path);
    let outline: Vec<_> = lines.chain(arcs).collect();
    assert_eq!(paths(&sketch, 16, 0.01), outline);
}

#[test]
fn a_smaller_deflection_gives_more_chords_within_its_limits() {
    let sketch = sketch();
    let chords = |deflection| paths(&sketch, 12, deflection)[0].len() - 1;
    // The largest distance from a chord to the circle is r (1 - cos(pi / n)).
    let fine = chords(0.001);
    assert!(3. * (1. - (PI / fine as f64).cos()) <= 0.001, "{fine}");
    assert_eq!((chords(10.), chords(0.)), (24, 512));
}

#[test]
fn the_batch_has_one_item_for_each_stroke_and_each_point() {
    let mut batch = SketchRenderBatch::default();
    SpatialStrokes::capture(&sketch()).append(0.01, (&Default::default(), false), &mut batch);
    assert_eq!(batch.declines, []);
    let dots = batch.items.iter().filter_map(|item| match &item.primitive {
        Stroke::Point3D { position, .. } => Some((item.entity_key, *position)),
        _ => None,
    });
    let expected: Vec<_> = points()
        .iter()
        .map(|point| (Some((SKETCH.0, point.id.0)), point.position))
        .collect();
    assert_eq!(dots.collect::<Vec<_>>(), expected);
    // 5 curves + 1 dotted helix axis + 9 points.
    assert_eq!(batch.items.len(), 5 + 1 + 9);
}

fn document(editing: bool) -> DocumentSketches {
    let mut sketches = DocumentSketches::default();
    sketches
        .add_spatial(sketch().with_editing(editing))
        .expect("3D sketch");
    sketches
}

/// A view line parallel to Z accepts a position that is less than 0.1 cm away.
fn near(x: f64, y: f64) -> impl Fn([f64; 3]) -> Option<f64> {
    move |at| Some((at[0] - x).hypot(at[1] - y)).filter(|distance| *distance < 0.1)
}

#[test]
fn a_click_finds_the_nearest_curve_of_the_open_or_of_a_visible_sketch() {
    let view = |x, y| [[x, y, 50.], [0., 0., -1.]];
    let sketches = document(true);
    let (id, at) = sketches
        .spatial_curve_at(view(2., 2.), near(2., 2.))
        .expect("line");
    assert_eq!(id, 10);
    assert!(gap(at, [2., 2., 4.5]) < 1e-9, "{at:?}");
    let circle = sketches.spatial_curve_at(view(13.05, 0.), near(13.05, 0.));
    assert_eq!(circle.map(|hit| hit.0), Some(12));
    assert_eq!(
        sketches.spatial_curve_at(view(50., 50.), near(50., 50.)),
        None
    );
    let closed = document(false);
    let found = closed.spatial_curve_at(view(2., 2.), near(2., 2.));
    assert_eq!(found.map(|hit| hit.0), Some(10));
}

#[test]
fn a_hidden_sketch_gives_no_curve() {
    let mut hidden = DocumentSketches::default();
    hidden
        .add_spatial(sketch().with_visible(false))
        .expect("3D sketch");
    let view = [[2., 2., 50.], [0., 0., -1.]];
    assert_eq!(hidden.spatial_curve_at(view, near(2., 2.)), None);
    assert_eq!(hidden.spatial_curve_path(15), None);
}

/// Two lines from (0, 0, 5): the line 10 of the common sketch, and the newer line 20.
fn document_with_a_joint() -> DocumentSketches {
    let base = sketch();
    let newer = SpatialSketchLine {
        id: Id(20),
        endpoints: [Id(4), Id(1)],
        construction: false,
    };
    let lines = [base.lines(), &[newer]].concat();
    let mut recipe = base.recipe();
    recipe.lines = lines;
    let joined = SpatialSketch::from_recipe(&recipe).expect("joint");
    let mut sketches = DocumentSketches::default();
    let joined = joined.with_editing(true);
    sketches.add_spatial(joined).expect("3D sketch");
    sketches
}

#[test]
fn the_newest_curve_at_a_common_end_comes_first() {
    let sketches = document_with_a_joint();
    let ids = |at: [f64; 3], side: [f64; 3]| -> Vec<u64> {
        let hits = sketches.spatial_curves_at([at, side], |place| {
            let away = gap(place, [0., 0., 5.]);
            Some(away).filter(|away| *away < 0.1)
        });
        hits.into_iter().map(|hit| hit.0).collect()
    };
    let from_line = ids([4., 0., 5.02], [-1., 0., 0.]);
    assert_eq!(from_line, [20, 10]);
}

#[test]
fn a_curve_path_is_for_an_entity_of_a_shown_sketch() {
    let sketches = document(true);
    assert_eq!(sketches.spatial_curve_path(15), Some(included().samples));
    assert_eq!(sketches.spatial_curve_path(99), None);
    let closed = document(false);
    assert_eq!(closed.spatial_curve_path(15), Some(included().samples));
}

#[test]
fn a_click_finds_a_point_of_each_visible_sketch() {
    let sketches = document(false);
    assert_eq!(
        sketches.spatial_point_at(near(4.02, 4.)),
        Some((5, [4.; 3]))
    );
    let mut hidden = DocumentSketches::default();
    hidden
        .add_spatial(sketch().with_visible(false))
        .expect("3D sketch");
    assert_eq!(hidden.spatial_point_at(near(4., 4.)), None);
}

/// The common sketch with the points 1 to 5, and a newer one with the points 91 and 92 at the
/// places of the points 4 and 5 and a line 90 between them.
fn two_sketches(edited: Option<u64>) -> DocumentSketches {
    let mut newer = points().split_off(3);
    for (point, id) in newer.iter_mut().zip([91, 92]) {
        point.id = Id(id);
    }
    let line = SpatialSketchLine {
        id: Id(90),
        endpoints: [Id(91), Id(92)],
        construction: false,
    };
    let mut small = SpatialSketch::with_complete_spatial_geometry(
        DocumentSketchId(701),
        None,
        newer,
        vec![line],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        true,
    )
    .expect("newer sketch");
    let mut common = sketch();
    match edited {
        Some(700) => common = common.with_editing(true),
        Some(_) => small = small.with_editing(true),
        None => {}
    }
    let mut sketches = DocumentSketches::default();
    sketches.add_spatial(common).expect("common sketch");
    sketches.add_spatial(small).expect("newer sketch");
    sketches
}

#[test]
fn at_one_place_the_edited_sketch_wins_and_then_the_newest_one() {
    let point = |edited| {
        let hit = two_sketches(edited).spatial_point_at(near(4., 4.));
        hit.expect("point").0
    };
    assert_eq!(point(None), 92);
    assert_eq!(point(Some(700)), 5);
    assert_eq!(point(Some(701)), 92);
}

#[test]
fn the_curves_of_closed_sketches_have_their_sketch_and_tell_whether_they_end_there() {
    let view = |x, y| [[x, y, 50.], [0., 0., -1.]];
    let curves =
        |edited, at| two_sketches(edited).closed_spatial_curves_at(view(at, at), near(at, at));
    let newer = DocumentSketchId(701);
    assert_eq!(curves(None, 2.), [(SKETCH, 10, false), (newer, 90, false)]);
    // The projected edge 15 and the spline 13 also end at this place.
    let ending = [(SKETCH, 15), (SKETCH, 13), (SKETCH, 10), (newer, 90)];
    let ending = ending.map(|(sketch, id)| (sketch, id, true));
    assert_eq!(curves(None, 4.), ending);
    assert_eq!(curves(Some(700), 4.), [(newer, 90, true)]);
}

#[test]
fn a_point_and_a_curve_have_an_owner() {
    let sketches = two_sketches(None);
    let owners = [5, 10, 92, 90, 99].map(|id| sketches.spatial_item_owner(id));
    let newer = Some(DocumentSketchId(701));
    assert_eq!(owners, [Some(SKETCH), Some(SKETCH), newer, newer, None]);
}
