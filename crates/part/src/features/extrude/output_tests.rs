// SPDX-License-Identifier: GPL-2.0-only
//! The surface output of the Extrude panel (extrusion-19, #4432).
use crate::{
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::{SketchPrismDefinition, SketchPrismOutput},
    },
    features::{
        PartFeatureKind::Extrude,
        test_args_fixture::{Fixture, ON, chosen, fixture, selected, typed},
    },
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use std::collections::BTreeSet;

fn square(part: &Fixture) -> String {
    let sketch = part.doc.sketches().sketches().first().unwrap().id();
    format!("sketch:{}/profile/0", sketch.0)
}

/// Add a sketch with one line, or with two lines that make one open chain.
fn open_chain(part: &mut Fixture, lines: usize) -> Vec<String> {
    let mut sketch = Sketch2D::default();
    let corners = [[5.0, 0.0], [7.0, 0.0], [7.0, 1.0]];
    for (id, at) in (101..).zip(corners) {
        sketch.add_point(SketchEntityId(id), at).unwrap();
    }
    for id in (0..lines as u64).map(|index| 101 + index) {
        let ends = [SketchEntityId(id), SketchEntityId(id + 1)];
        sketch.add_line(SketchEntityId(id + 100), ends).unwrap();
    }
    let sketch = part.doc.add_sketch("Open", SketchPlane::xy(), sketch);
    let sketch = sketch.unwrap().0;
    let item = |index| format!("sketch:{sketch}/entity/{}", 201 + index);
    (0..lines).map(item).collect()
}

/// The surfaces and the solids of the part, and the faces and the edges of its first body.
fn bodies(part: &mut Fixture) -> [usize; 4] {
    let result = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (result.scope(), result.document_guid());
    let all: Vec<_> = result.evaluation().ordered_bodies().collect();
    let surfaces = all.iter().filter(|body| body.is_surface()).count();
    let first = all.first().expect("a body");
    let faces = first.face_reference_keys(scope, guid).unwrap();
    let edges = first.edge_reference_keys(scope, guid).unwrap();
    let edges: BTreeSet<_> = edges.into_iter().collect();
    [surfaces, all.len() - surfaces, faces.len(), edges.len()]
}

fn prism(part: &Fixture) -> &SketchPrismDefinition {
    match part.doc.features().features().last().unwrap().definition() {
        PartFeatureDefinition::SketchPrism(prism) => prism,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_closed_profile_gives_its_sides_without_caps() {
    let mut part = fixture();
    let values = [("profiles", selected([&square(&part)])), ("surface", ON)];
    let made = part.panel(Extrude, &values);
    assert_eq!(made["name"], "ExtrusionSrf1", "{made}");
    assert_eq!(bodies(&mut part), [1, 0, 4, 12]);
    assert_eq!(part.shown("surface"), ON);
}

#[test]
fn one_open_line_gives_one_face_with_four_named_edges() {
    let mut part = fixture();
    let line = open_chain(&mut part, 1);
    let values = [
        ("profiles", selected([&line[0]])),
        ("surface", ON),
        ("distance", typed("5 mm")),
    ];
    part.panel(Extrude, &values);
    assert_eq!(bodies(&mut part), [1, 0, 1, 4]);
    assert_eq!(part.shown("profiles"), selected([&line[0]]));
}

#[test]
fn one_curve_stands_for_all_of_its_open_chain() {
    let mut part = fixture();
    let lines = open_chain(&mut part, 2);
    for direction in ["Default", "Symmetric", "Flipped"] {
        let values = [
            ("profiles", selected([&lines[1]])),
            ("surface", ON),
            ("direction", chosen(direction)),
        ];
        part.panel(Extrude, &values);
        assert_eq!(prism(&part).selection().outer.len(), 2, "{direction}");
    }
    assert_eq!(bodies(&mut part), [3, 0, 2, 7]);
}

#[test]
fn a_solid_of_an_open_curve_and_a_surface_with_a_taper_are_refused() {
    let mut part = fixture();
    let line = open_chain(&mut part, 1);
    let open = [("profiles", selected([&line[0]]))];
    part.assert_panel_refused(Extrude, &open, "a profile");
    let tapered = [
        ("profiles", selected([&square(&part)])),
        ("surface", ON),
        ("taper", typed("5 deg")),
    ];
    part.assert_panel_refused(Extrude, &tapered, "taper");
}

#[test]
fn the_saved_recipe_keeps_the_surface_output() {
    let mut part = fixture();
    part.panel(
        Extrude,
        &[("profiles", selected([&square(&part)])), ("surface", ON)],
    );
    let recipe = prism(&part).recipe();
    assert_eq!((recipe.version, recipe.surface), (10, true));
    let loaded = SketchPrismDefinition::from_recipe(&recipe).unwrap();
    assert!(loaded.is_surface() && loaded.same_recipe(prism(&part)));
    let mut two_profiles = recipe.clone();
    two_profiles.additional_outputs = vec![SketchPrismOutput {
        slot: 1,
        selection: recipe.selection.clone(),
    }];
    let error = SketchPrismDefinition::from_recipe(&two_profiles).unwrap_err();
    assert!(error.to_string().contains("surface"), "{error}");
}
