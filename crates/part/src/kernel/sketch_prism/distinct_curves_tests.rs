// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkbo::profile_extrusion::{ProfileCurveId, ProfilePlane, ProfileVertex};

fn profile(curves: Vec<ProfileCurve>) -> SketchProfile {
    let corner = |(number, point)| ProfileVertex {
        id: ProfileVertexId(number),
        point,
    };
    let corners = [
        (1, [0.0, 0.0]),
        (2, [1.0, 0.0]),
        (3, [-0.0, 0.0]),
        (4, [1.0, 0.0]),
    ];
    SketchProfile {
        plane: ProfilePlane {
            origin: [0.0; 3],
            x_direction: [1.0, 0.0, 0.0],
            normal: [0.0, 0.0, 1.0],
        },
        vertices: corners.map(corner).into(),
        curves,
    }
}

fn line(id: u64, [start, end]: [u64; 2]) -> ProfileCurve {
    ProfileCurve::Line {
        id: ProfileCurveId(id),
        start: ProfileVertexId(start),
        end: ProfileVertexId(end),
    }
}

fn arc(id: u64, [start, end]: [u64; 2], sense: ArcSense) -> ProfileCurve {
    ProfileCurve::Arc {
        id: ProfileCurveId(id),
        start: ProfileVertexId(start),
        end: ProfileVertexId(end),
        center: [0.5, 0.0],
        sense,
    }
}

fn spline(id: u64, [start, end]: [u64; 2], height: f64) -> ProfileCurve {
    ProfileCurve::Spline {
        id: ProfileCurveId(id),
        start: ProfileVertexId(start),
        end: ProfileVertexId(end),
        degree: 2,
        poles: vec![[0.0, 0.0], [0.5, height], [1.0, 0.0]],
        weights: None,
        knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
    }
}

fn kept(curves: Vec<ProfileCurve>) -> (Vec<u64>, usize) {
    let profile = profile(curves);
    let distinct = distinct_curves(&profile);
    let ids = distinct.curves.iter().map(|curve| curve.id().0).collect();
    (ids, distinct.vertices.len())
}

#[test]
fn the_first_of_equal_curves_stays() {
    let (counter, clockwise) = (ArcSense::CounterClockwise, ArcSense::Clockwise);
    assert_eq!(kept(vec![line(1, [1, 2]), line(2, [4, 3])]), (vec![1], 2));
    assert_eq!(
        kept(vec![arc(1, [1, 2], counter), arc(2, [4, 3], clockwise)]),
        (vec![1], 2)
    );
    assert_eq!(
        kept(vec![spline(1, [1, 2], 1.0), spline(2, [3, 4], 1.0)]),
        (vec![1], 2)
    );
}

#[test]
fn curves_with_only_the_same_ends_stay() {
    let (counter, clockwise) = (ArcSense::CounterClockwise, ArcSense::Clockwise);
    let arcs = vec![
        arc(1, [1, 2], counter),
        arc(2, [1, 2], clockwise),
        line(3, [1, 2]),
    ];
    assert_eq!(kept(arcs), (vec![1, 2, 3], 4));
    let splines = vec![spline(1, [1, 2], 1.0), spline(2, [1, 2], -1.0)];
    assert_eq!(kept(splines), (vec![1, 2], 4));
}

#[test]
fn a_full_circle_and_a_full_ellipse_have_one_copy() {
    let circle = |id, radius| ProfileCurve::Circle {
        id: ProfileCurveId(id),
        center: [0.0; 2],
        radius,
    };
    let ellipse = |id, minor_radius| ProfileCurve::Ellipse {
        id: ProfileCurveId(id),
        center: [0.0; 2],
        major_axis: [2.0, 0.0],
        minor_radius,
    };
    let curves = vec![
        circle(1, 1.0),
        circle(2, 1.0),
        circle(3, 2.0),
        ellipse(4, 1.0),
        ellipse(5, 1.0),
    ];
    assert_eq!(kept(curves), (vec![1, 3, 4], 0));
}
