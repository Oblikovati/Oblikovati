// SPDX-License-Identifier: GPL-2.0-only
use super::{SpatialSketch, angle_shape, dimension_labels};
use crate::document_sketch::DocumentSketchId;
use crate::sketch::SketchEntityId;
use crate::spatial_sketch::{
    SpatialSketchArc, SpatialSketchDimension, SpatialSketchDimensionKind as Kind,
    SpatialSketchLine, SpatialSketchPoint,
};
use oblikovati_command_core::{SketchAnnotation, SketchDimensionLabel};

fn point(id: u64, position: [f64; 3]) -> SpatialSketchPoint {
    SpatialSketchPoint {
        id: SketchEntityId(id),
        position,
    }
}

fn line(id: u64, ends: [u64; 2]) -> SpatialSketchLine {
    SpatialSketchLine {
        id: SketchEntityId(id),
        endpoints: ends.map(SketchEntityId),
        construction: false,
    }
}

fn dimension(id: u64, kind: Kind, value: f64) -> SpatialSketchDimension {
    SpatialSketchDimension {
        id: SketchEntityId(id),
        name: format!("d{id}"),
        kind,
        value,
        driven: false,
        text_position: [0.0; 3],
    }
}

/// A line of 30 mm along X, a line up from its end, and a half circle beside them.
fn sketch(dimensions: Vec<SpatialSketchDimension>) -> SpatialSketch {
    let places = [
        [0.0; 3],
        [3.0, 0.0, 0.0],
        [3.0, 0.0, 3.0],
        [0.0, 0.0, 9.0],
        [2.0, 0.0, 9.0],
        [-2.0, 0.0, 9.0],
    ];
    let points: Vec<_> = (1..).zip(places).map(|(id, at)| point(id, at)).collect();
    let arc = SpatialSketchArc {
        id: SketchEntityId(12),
        center: SketchEntityId(4),
        start: SketchEntityId(5),
        end: SketchEntityId(6),
        normal: [0.0, 0.0, 1.0],
        radius: 2.0,
        sweep_radians: std::f64::consts::PI,
        construction: false,
    };
    let lines = vec![line(10, [1, 2]), line(11, [2, 3])];
    let sketch = SpatialSketch::with_complete_geometry(
        DocumentSketchId(1),
        None,
        points.clone(),
        lines,
        vec![arc],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        true,
    );
    let sketch = sketch.expect("sketch");
    let sketch = sketch.with_points_arcs_and_dimensions(points, vec![arc], dimensions);
    sketch.expect("dimensions")
}

fn only_label(sketch: &SpatialSketch) -> SketchDimensionLabel {
    match dimension_labels(sketch).as_slice() {
        [SketchAnnotation::Dimension(label)] => (**label).clone(),
        other => panic!("expected one dimension label, got {other:?}"),
    }
}

fn is_near(one: [f64; 3], other: [f64; 3]) -> bool {
    one.iter().zip(other).all(|(a, b)| (a - b).abs() < 1e-3)
}

#[test]
fn a_length_label_is_beside_its_line_and_away_from_the_other_points() {
    let line = SketchEntityId(10);
    let label = only_label(&sketch(vec![dimension(20, Kind::Length { line }, 30.0)]));
    assert_eq!((label.text.as_str(), label.constraint), ("30", 20));
    assert_eq!(label.witnesses, Some([[0.0; 3], [3.0, 0.0, 0.0]]));
    let [from, to] = label.line.expect("dimension line");
    assert!(is_near(from, [0.0, 0.0, -0.6]), "{from:?}");
    assert!(is_near(to, [3.0, 0.0, -0.6]), "{to:?}");
    assert!(is_near(label.at, [1.5, 0.0, -0.6]), "{:?}", label.at);
}

#[test]
fn the_label_of_an_arc_is_between_its_center_and_its_middle() {
    let arc = SketchEntityId(12);
    let label = only_label(&sketch(vec![dimension(20, Kind::Radius { arc }, 20.0)]));
    let [center, rim] = label.line.expect("radius line");
    assert_eq!((center, label.text.as_str()), ([0.0, 0.0, 9.0], "20"));
    assert!(is_near(rim, [0.0, 2.0, 9.0]), "{rim:?}");
}

#[test]
fn the_line_of_an_angle_is_an_arc_from_one_line_to_the_other() {
    let kind = Kind::Angle {
        first_line: SketchEntityId(10),
        second_line: SketchEntityId(11),
    };
    let label = only_label(&sketch(vec![dimension(20, kind, 90.0)]));
    let [from, to] = label.line.expect("arc");
    assert!(is_near(from, [1.5, 0.0, 0.0]), "{from:?}");
    assert!(is_near(to, [3.0, 0.0, 1.5]), "{to:?}");
    assert_eq!((label.text.as_str(), label.bend.len()), ("90.00", 17));
    let side = 1.5 * std::f64::consts::FRAC_1_SQRT_2;
    assert!(is_near(label.at, [3.0 - side, 0.0, side]), "{:?}", label.at);
}

#[test]
fn lines_without_a_common_end_have_no_arc() {
    let first = [[0.0; 3], [1.0, 0.0, 0.0]];
    let second = [[0.0, 0.0, 1.0], [0.0, 1.0, 1.0]];
    assert_eq!(angle_shape(first, second), None);
}

#[test]
fn hidden_dimensions_have_no_label() {
    let line = SketchEntityId(10);
    let shown = sketch(vec![dimension(20, Kind::Length { line }, 30.0)]);
    let hidden = shown.with_dimensions_visible(false);
    assert!(dimension_labels(&hidden).is_empty());
}
