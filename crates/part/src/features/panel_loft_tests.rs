// SPDX-License-Identifier: GPL-2.0-only
//! A Loft through closed profiles that are not two circles (#4425).
#[path = "panel_loft_loop_tests.rs"]
mod loops;

use super::PartFeatureKind as Kind;
use super::test_args_fixture::{Fixture, ON, chosen, fixture, selected};
use crate::feature::part::PartFeatureDefinition as Definition;
use crate::feature::sketch_loft::{SketchLoftDefinition, SketchLoftSections};
use oblikovati_command_core::PanelValue;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;
use std::f64::consts::PI;

fn plane(height: f64) -> SketchPlane {
    let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
    let origin = [0.0, 0.0, height];
    SketchPlane::from_directions(origin, axes[0], axes[1], Default::default()).unwrap()
}

/// A section: a circle with this radius, or a polygon. Both have the origin as center.
#[derive(Clone)]
enum Shape {
    Circle(f64),
    Polygon(Vec<[f64; 2]>),
}

fn square(half: f64) -> Shape {
    Shape::Polygon(vec![
        [-half, -half],
        [half, -half],
        [half, half],
        [-half, half],
    ])
}

/// A part has one number for each sketch entity, so each section starts at its own number.
fn sketch(first: u64, shape: &Shape) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let id = |offset: u64| SketchEntityId(first + offset);
    let corners = match shape {
        Shape::Circle(radius) => {
            sketch.add_point(id(0), [0.0, 0.0]).unwrap();
            sketch.add_circle(id(1), id(0), *radius).unwrap();
            return sketch;
        }
        Shape::Polygon(corners) => corners,
    };
    let count = corners.len() as u64;
    for (offset, corner) in (0..).zip(corners) {
        sketch.add_point(id(offset), *corner).unwrap();
    }
    for offset in 0..count {
        let ends = [id(offset), id((offset + 1) % count)];
        sketch.add_line(id(count + offset), ends).unwrap();
    }
    sketch
}

fn part(sections: Vec<(f64, Shape)>) -> (Fixture, (&'static str, PanelValue)) {
    let mut part = fixture();
    let mut picks = Vec::new();
    for (first, (height, shape)) in (100..).step_by(100).zip(sections) {
        let name = format!("Section at {height}");
        let id = part
            .doc
            .add_sketch(&name, plane(height), sketch(first, &shape))
            .unwrap();
        picks.push(format!("sketch:{}/profile/0", id.0));
    }
    (part, ("sections", PanelValue::Selection(picks)))
}

fn faces(part: &mut Fixture) -> usize {
    let loft = part.doc.features().features().last().unwrap().id();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    evaluated.face_reference_keys(loft).unwrap().len()
}

#[test]
fn a_loft_between_two_squares_is_a_frustum_with_one_face_for_each_side() {
    let (mut part, sections) = part(vec![(0.0, square(1.0)), (3.0, square(0.5))]);
    part.panel(Kind::Loft, &[sections]);
    // h/3 (A1 + A2 + sqrt(A1 A2))
    part.assert_volume(4.0 + 1.0 + 2.0);
    assert_eq!(faces(&mut part), 6);
}

#[test]
fn a_loft_goes_through_each_of_three_sections() {
    let equal = [0.0, 1.0, 3.0].map(|height| (height, square(1.0)));
    let (mut part, sections) = self::part(equal.to_vec());
    part.panel(Kind::Loft, &[sections]);
    part.assert_volume(12.0);
    assert_eq!(faces(&mut part), 6);
    let Definition::SketchLoft(loft) = part.last() else {
        panic!("expected a loft");
    };
    assert_eq!(loft.source_sketches().count(), 3);

    let round = vec![
        (0.0, Shape::Circle(1.0)),
        (1.0, Shape::Circle(1.0)),
        (2.0, Shape::Circle(1.0)),
    ];
    let (mut part, sections) = self::part(round);
    part.panel(Kind::Loft, &[sections]);
    part.assert_volume(2.0 * PI);
    assert_eq!(faces(&mut part), 3);
}

#[test]
fn a_loft_joins_profiles_with_different_curves() {
    let (mut part, sections) = part(vec![(0.0, square(1.0)), (2.0, Shape::Circle(1.0))]);
    part.panel(Kind::Loft, &[sections]);
    // The start of the circle divides one side of the square, so the wall has five faces.
    assert_eq!(faces(&mut part), 7);
    let volume = part.volume();
    assert!(2.0 * PI < volume && volume < 8.0, "{volume}");
    let triangle = Shape::Polygon(vec![[-1.0, -1.0], [1.0, -1.0], [0.0, 1.0]]);
    let (mut part, sections) = self::part(vec![(0.0, square(1.0)), (2.0, triangle)]);
    part.panel(Kind::Loft, &[sections]);
    assert!(faces(&mut part) >= 6);
}

/// Four squares around the Y axis, each at a distance of 5 cm from it.
fn ring() -> (Fixture, (&'static str, PanelValue)) {
    let mut part = fixture();
    let mut picks = Vec::new();
    for (first, quarter) in (100..).step_by(100).zip(0..4) {
        let (sin, cos) = (f64::from(quarter) * PI / 2.0).sin_cos();
        let out = [cos, 0.0, sin];
        let origin = out.map(|part| 5.0 * part);
        let plane = SketchPlane::from_directions(origin, out, [0.0, 1.0, 0.0], Default::default());
        let name = format!("Section {quarter}");
        let drawn = sketch(first, &square(0.5));
        let id = part.doc.add_sketch(&name, plane.unwrap(), drawn).unwrap();
        picks.push(format!("sketch:{}/profile/0", id.0));
    }
    (part, ("sections", PanelValue::Selection(picks)))
}

/// Scenario loft-15 needs the option; the loft refused it (#4432).
#[test]
fn a_closed_loop_comes_back_to_the_first_section_and_has_no_caps() {
    let (mut part, sections) = ring();
    part.panel(Kind::Loft, &[sections.clone(), ("closed", ON)]);
    assert_eq!(faces(&mut part), 4);
    // A smooth ring through four sections is near the ring of a full turn (2 pi R A).
    let (volume, turned) = (part.volume(), 2.0 * PI * 5.0);
    assert!((volume - turned).abs() < 0.05 * turned, "{volume}");
    part.edit_last(json!({ "args": { "surface": true } }))
        .unwrap();
    assert_eq!(faces(&mut part), 4);
    let Definition::SketchLoft(loft) = part.last() else {
        panic!("expected a loft");
    };
    assert!(loft.recipe().closed);
}

#[test]
fn a_closed_loop_names_the_sections_that_it_needs() {
    let (mut part, sections) = part(vec![(0.0, square(1.0)), (3.0, square(0.5))]);
    let closed = ("closed", ON);
    part.assert_panel_refused(Kind::Loft, &[sections, closed.clone()], "three sections");
    let parallel = [0.0, 1.0, 3.0].map(|height| (height, square(1.0)));
    let (mut part, sections) = self::part(parallel.to_vec());
    part.assert_panel_refused(Kind::Loft, &[sections, closed.clone()], "around an axis");
    let circles = vec![(0.0, Shape::Circle(1.0)), (3.0, Shape::Circle(0.5))];
    let (mut part, sections) = self::part(circles);
    part.assert_panel_refused(Kind::Loft, &[sections, closed], "Center Line");
}

#[test]
fn a_surface_loft_has_only_the_wall() {
    let (mut part, sections) = part(vec![(0.0, square(1.0)), (3.0, square(0.5))]);
    part.panel(Kind::Loft, &[sections, ("output", chosen("Surface"))]);
    assert_eq!(faces(&mut part), 4);
}

#[test]
fn a_file_keeps_the_profiles() {
    let (mut part, sections) = part(vec![(0.0, square(1.0)), (3.0, square(0.5))]);
    part.panel(Kind::Loft, &[sections]);
    let Definition::SketchLoft(loft) = part.last() else {
        panic!("expected a loft");
    };
    let text = serde_json::to_string(loft.recipe()).unwrap();
    let restored = SketchLoftDefinition::from_recipe(serde_json::from_str(&text).unwrap());
    assert_eq!(restored.unwrap(), **loft);
    assert!(matches!(
        loft.recipe().sections,
        SketchLoftSections::Profiles(_)
    ));
}

#[test]
fn a_loft_refuses_what_the_builder_cannot_make() {
    let (mut part, sections) = part(vec![(0.0, square(1.0)), (3.0, square(0.5))]);
    let angle = [
        sections.clone(),
        ("output", chosen("Surface")),
        ("start", chosen("Angle")),
    ];
    part.assert_panel_refused(Kind::Loft, &angle, "two circles");
    let PanelValue::Selection(picks) = &sections.1 else {
        panic!("expected a selection");
    };
    let twice = ("sections", selected([picks[0].as_str(), picks[0].as_str()]));
    part.assert_panel_refused(Kind::Loft, &[twice], "its own sketch");
}

#[test]
fn a_guided_loft_follows_its_rail_from_the_panel_and_reopens() {
    let (mut part, sections) = part(vec![(0.0, square(1.0)), (4.0, square(1.0))]);
    let rail_plane = SketchPlane::from_directions(
        [0.0, 1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        Default::default(),
    )
    .unwrap();
    let mut rail_sketch = Sketch2D::default();
    rail_sketch
        .add_point(SketchEntityId(500), [1.0, 2.0])
        .unwrap();
    rail_sketch
        .add_point(SketchEntityId(501), [1.0, 0.0])
        .unwrap();
    rail_sketch
        .add_point(SketchEntityId(502), [1.0, 4.0])
        .unwrap();
    rail_sketch
        .add_arc(
            SketchEntityId(503),
            SketchEntityId(500),
            [SketchEntityId(501), SketchEntityId(502)],
            true,
        )
        .unwrap();
    let rail_id = part
        .doc
        .add_sketch("Rail", rail_plane, rail_sketch)
        .unwrap();
    let rail_pick = format!("sketch:{}/entity/503", rail_id.0);
    part.panel(Kind::Loft, &[sections, ("rails", selected([&rail_pick]))]);
    let vol = part.volume();
    assert!(
        vol > 16.5,
        "expected bulging guided loft volume > 16.5, got {vol}"
    );
    let Definition::SketchLoft(loft) = part.last() else {
        panic!("expected a loft");
    };
    assert_eq!(loft.recipe().rails.len(), 1);
    let text = serde_json::to_string(loft.recipe()).unwrap();
    let restored = SketchLoftDefinition::from_recipe(serde_json::from_str(&text).unwrap()).unwrap();
    assert_eq!(restored, **loft);
}
