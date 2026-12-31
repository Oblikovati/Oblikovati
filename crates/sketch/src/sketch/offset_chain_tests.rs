// SPDX-License-Identifier: GPL-2.0-only
use super::*;

/// The corners in order, with a line from each corner to the next one. Line n has the identity
/// 100 + n.
fn polygon(corners: &[[f64; 2]]) -> (Sketch2D, Vec<SketchEntityId>) {
    let mut sketch = Sketch2D::default();
    let count = corners.len() as u64;
    for (id, at) in (1..).zip(corners) {
        sketch.add_defining_point(SketchEntityId(id), *at).unwrap();
    }
    let lines = (0..count).map(|n| {
        let ends = [SketchEntityId(n + 1), SketchEntityId((n + 1) % count + 1)];
        sketch.add_line(SketchEntityId(100 + n), ends).unwrap();
        SketchEntityId(100 + n)
    });
    let lines = lines.collect();
    (sketch, lines)
}

fn place(sketch: &mut Sketch2D, chain: &OffsetChain, how: (f64, bool)) -> Vec<SketchEntityId> {
    let mut last = 1000;
    let mut next = || {
        last += 1;
        Ok(SketchEntityId(last))
    };
    chain.place(sketch, how, &mut next).unwrap()
}

fn ends(sketch: &Sketch2D, line: SketchEntityId) -> [[f64; 2]; 2] {
    let ends = sketch.line(line).unwrap().endpoints;
    ends.map(|point| sketch.point(point).unwrap().position)
}

fn assert_near(actual: [f64; 2], expected: [f64; 2]) {
    assert!(distance(actual, expected) < 1e-9, "{actual:?} {expected:?}");
}

#[test]
fn a_tapered_profile_keeps_its_corners_inside() {
    // The profile of the scenario "Offset a connected profile by one millimeter".
    let (mut sketch, lines) = polygon(&[[0.0, -0.3], [0.4, 0.0], [0.4, 1.1], [0.0, 1.4]]);
    let chain = OffsetChain::of(&sketch, &[lines[1], lines[0], lines[2], lines[3]]).unwrap();
    let made = place(&mut sketch, &chain, (chain.inward() * 0.1, true));
    let [low, high] = ends(&sketch, made[0]);
    assert_near(low, [0.3, 0.05]);
    assert_near(high, [0.3, 1.05]);
    // Four parallel lines, and three lines with the distance of the first one.
    let equal = |row: &&crate::sketch::SketchConstraint| {
        matches!(
            row.relation,
            crate::sketch::PlanarConstraint::EqualOffset { .. }
        )
    };
    assert_eq!(sketch.constraints().iter().filter(equal).count(), 3);
    assert_eq!(sketch.constraints().len(), 7);
    assert_eq!(
        sketch.line(made[1]).unwrap().endpoints[1],
        sketch.line(made[0]).unwrap().endpoints[0]
    );
}

#[test]
fn a_line_that_runs_the_other_way_goes_to_the_same_side() {
    let mut sketch = Sketch2D::default();
    let id = SketchEntityId;
    for (point, at) in [(1, [0.0, 0.0]), (2, [2.0, 0.0]), (3, [2.0, 2.0])] {
        sketch.add_defining_point(id(point), at).unwrap();
    }
    sketch.add_line(id(10), [id(1), id(2)]).unwrap();
    sketch.add_line(id(11), [id(3), id(2)]).unwrap();
    let chain = OffsetChain::of(&sketch, &[id(10), id(11)]).unwrap();
    let made = place(&mut sketch, &chain, (0.5, false));
    assert_near(ends(&sketch, made[0])[1], [1.5, 0.5]);
    assert_near(ends(&sketch, made[1])[0], [1.5, 2.0]);
    assert!(sketch.constraints().is_empty());
}

#[test]
fn a_distance_that_leaves_no_profile_is_refused() {
    let (sketch, lines) = polygon(&[[0.0, 0.0], [0.6, 0.0], [0.6, 1.1], [0.0, 1.1]]);
    let chain = OffsetChain::of(&sketch, &lines).unwrap();
    assert!(chain.shapes_at(0.29).is_ok());
    assert!(chain.shapes_at(0.3).is_err());
    assert!(chain.shapes_at(0.4).is_err());
    assert!(chain.shapes_at(-5.0).is_ok());
}

#[test]
fn curves_without_a_connection_are_refused() {
    let (mut sketch, lines) = polygon(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]);
    let id = SketchEntityId;
    sketch.add_defining_point(id(50), [5.0, 5.0]).unwrap();
    sketch.add_circle(id(51), id(50), 1.0).unwrap();
    assert!(OffsetChain::of(&sketch, &[lines[0], id(51)]).is_err());
    assert!(OffsetChain::of(&sketch, &[id(50)]).is_err());
}

#[test]
fn a_circle_shares_its_center_only_when_it_is_associated() {
    let mut sketch = Sketch2D::default();
    let id = SketchEntityId;
    sketch.add_defining_point(id(1), [-2.0, 0.0]).unwrap();
    sketch.add_circle(id(2), id(1), 0.6).unwrap();
    let chain = OffsetChain::of(&sketch, &[id(2)]).unwrap();
    assert!((chain.distance_to([-1.0, 0.0]) + 0.4).abs() < 1e-12);
    let made = place(&mut sketch.clone(), &chain, (0.2, false));
    assert_eq!(made, [id(1002)], "the center is a new point");
    let made = place(&mut sketch, &chain, (-0.4, true));
    let circle = *sketch.circle(made[0]).unwrap();
    assert_eq!(circle.center, id(1));
    assert!((circle.radius - 1.0).abs() < 1e-12);
    assert!(chain.shapes_at(0.6).is_err());
    assert!(chain.shapes_at(0.7).is_err());
}

#[test]
fn a_slot_keeps_its_tangent_arcs() {
    let mut sketch = Sketch2D::default();
    let id = SketchEntityId;
    let points = [
        [0.0, -1.0],
        [3.0, -1.0],
        [3.0, 1.0],
        [0.0, 1.0],
        [3.0, 0.0],
        [0.0, 0.0],
    ];
    for (point, at) in (1..).zip(points) {
        sketch.add_defining_point(id(point), at).unwrap();
    }
    sketch.add_line(id(10), [id(1), id(2)]).unwrap();
    sketch.add_arc(id(11), id(5), [id(2), id(3)], true).unwrap();
    sketch.add_line(id(12), [id(3), id(4)]).unwrap();
    // This arc goes against the chain.
    sketch
        .add_arc(id(13), id(6), [id(1), id(4)], false)
        .unwrap();
    let chain = OffsetChain::of(&sketch, &[id(10), id(11), id(12), id(13)]).unwrap();
    assert_eq!(chain.inward(), 1.0);
    let made = place(&mut sketch, &chain, (0.25, true));
    assert_near(ends(&sketch, made[0])[1], [3.0, -0.75]);
    assert!((sketch.arc_radius(made[1]).unwrap() - 0.75).abs() < 1e-12);
    assert!((sketch.arc_radius(made[3]).unwrap() - 0.75).abs() < 1e-12);
    assert!(chain.shapes_at(1.0).is_err());
}

#[test]
fn an_ellipse_goes_through_the_pointer() {
    let mut sketch = Sketch2D::default();
    let id = SketchEntityId;
    sketch.add_defining_point(id(1), [1.0, 1.0]).unwrap();
    let ellipse = SketchEllipse2D::new(id(2), id(1), [0.0, 1.0], [2.0, 1.0]).unwrap();
    sketch.add_ellipse(ellipse).unwrap();
    let chain = OffsetChain::of(&sketch, &[id(2)]).unwrap();
    assert!((chain.distance_to([1.0, 3.5]) + 0.5).abs() < 1e-12);
    assert!((chain.distance_to([1.75, 1.0]) - 0.25).abs() < 1e-12);
    let made = place(&mut sketch, &chain, (-0.5, true));
    let made = sketch.ellipse(made[0]).unwrap();
    assert_eq!((made.center(), made.radii()), (id(1), [2.5, 1.5]));
}
