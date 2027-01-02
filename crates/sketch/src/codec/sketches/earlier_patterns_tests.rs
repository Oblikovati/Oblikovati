// SPDX-License-Identifier: GPL-2.0-only
use super::super::{restore_sketches, with_sketches};
use super::*;
use crate::document_sketch::DocumentSketches;
use crate::sketch::{PatternDefinition, SketchEntityId};
use oblikovati_foundation::Dimension;

/// A file of 2026-11-24: Sketch1 has a grid of 2 by 2 circles with the distances d2 and d3.
const SAVED: &str =
    include_str!("../../../../../test-utilities/fixtures/sketch-pattern/rectangular-recipe-16.opd");
const COPIES: [u64; 3] = [15, 17, 19];

fn package(text: &str) -> RawDocumentPackage {
    RawDocumentPackage::decode(text.as_bytes()).unwrap()
}

fn opened(text: &str) -> DocumentSketches {
    restore_sketches(&package(text)).unwrap().sketches
}

fn saved_again(text: &str, sketches: &DocumentSketches) -> RawDocumentPackage {
    with_sketches(&package(text), sketches, 1, 20).unwrap()
}

fn geometry(sketches: &DocumentSketches) -> &Sketch2D {
    sketches.sketches()[0].geometry()
}

#[test]
fn a_saved_grid_opens_with_the_same_copies_and_distances() {
    let sketches = opened(SAVED);
    assert!(sketches.open_notes().is_empty());
    let [pattern] = geometry(&sketches).rectangular_patterns() else {
        panic!("patterns: expected one");
    };
    let copies = pattern.members.iter().flat_map(|it| &it.entities);
    assert!(copies.map(|id| id.0).eq(COPIES));
    let directions = pattern.definition.directions.iter();
    let distances = directions.map(|it| (it.count, it.spacing, it.parameter));
    assert!(distances.eq([(2.0, 1.0, Some(3)), (2.0, 1.0, Some(4))]));
    assert_eq!(geometry(&sketches).pattern_offsets().len(), 3);
}

#[test]
fn a_saved_grid_has_the_present_version_after_the_next_save() {
    let sketches = opened(SAVED);
    let saved = saved_again(SAVED, &sketches);
    let recipe = &saved.root()["model"]["planarSketches"]["recipe"];
    let version = &recipe["sketches"][0]["geometry"]["version"];
    assert_eq!(version.as_u64(), Some(u64::from(SKETCH_RECIPE_VERSION)));
    let again = restore_sketches(&saved).unwrap().sketches;
    assert!(again.same_recipe(&sketches));
}

/// The distance of the record must be the one that the parameter gives to the copies.
#[test]
fn a_changed_parameter_moves_the_copies_and_changes_the_record() {
    let sketches = opened(SAVED);
    let restored = ParameterCodec::restore_document_parameters(&package(SAVED));
    let mut parameters = restored.unwrap().parameters;
    let set = parameters.set_scalar_expression(3, "25 mm", Dimension::Length);
    set.unwrap();
    let solved = geometry(&sketches).solve(&parameters, Default::default(), || false);
    let solved = solved.unwrap().into_candidate();
    let pattern = &solved.rectangular_patterns()[0];
    assert_eq!(pattern.definition.directions[0].spacing, 2.5);
    let center = |id| solved.point(SketchEntityId(id)).unwrap().position[0];
    assert!((center(16) - center(11) - 2.5).abs() < 1e-9);
}

/// Two copies for the count 2.3 is a pattern that the present record cannot have.
fn with_refused_count() -> String {
    let options =
        "suppressed: []\n              options:\n                count_values: [2.3, 2.0]";
    SAVED.replace("suppressed: []", options)
}

#[test]
fn a_grid_without_an_equal_becomes_geometry_with_a_message() {
    let broken = SAVED.replace("fitted: false", "fitted: maybe");
    for text in [with_refused_count(), broken] {
        let sketches = opened(&text);
        let sketch = geometry(&sketches);
        assert!(sketch.rectangular_patterns().is_empty());
        assert!(
            COPIES
                .iter()
                .all(|id| sketch.circle(SketchEntityId(*id)).is_ok())
        );
        let [note] = sketches.open_notes() else {
            panic!("messages: expected one");
        };
        let name = "Rectangular Pattern1 of Sketch1 is normal geometry now";
        assert!(note.message.starts_with(name), "{}", note.message);
        let again = restore_sketches(&saved_again(&text, &sketches)).unwrap();
        assert!(again.sketches.same_recipe(&sketches));
    }
}

/// Version 24 saved the two kinds in one file. The circle 12 turns about (8, 5), and only the copy at
/// half a turn is in the ring; the user left out the copy 1.
const CIRCULAR: &str = "          circular_patterns:
          - id: 20
            definition:
              seed: [12]
              center: [8.0, 5.0]
              count: 5
              sweep_radians: 6.283185307179586
              suppressed: [1]
              count_value: 4.5
              fitted: true
              reverse: true
              symmetric: false
              boundary:
                region: !Annulus
                  center: [8.0, 2.0]
                  outer_radius: 0.5
                  inner_radius: 0.0
                mode: Centroids
                base_point: [8.0, 8.0]
            members:
            - index: 2
              entities: [15]
          entity_order:";

#[test]
fn a_circular_pattern_of_version_24_has_the_same_settings_and_copies() {
    let text = SAVED.replacen("          version: 16", "          version: 24", 1);
    let text = text.replacen("          entity_order:", CIRCULAR, 1);
    let text = text.replacen("entityHighWater: 19", "entityHighWater: 20", 1);
    let sketches = opened(&text);
    assert!(sketches.open_notes().is_empty());
    let sketch = geometry(&sketches);
    assert_eq!(sketch.rectangular_patterns().len(), 1);
    let [pattern] = sketch.circular_patterns() else {
        panic!("patterns: expected one");
    };
    let settings = &pattern.definition;
    assert_eq!((settings.count_value, settings.reverse), (Some(4.5), true));
    let made = settings.occurrences(sketch, false).into_iter();
    let made: Vec<_> = made.map(|(index, _)| index).collect();
    assert_eq!(made, [pattern.members[0].index]);
    let again = restore_sketches(&saved_again(&text, &sketches)).unwrap();
    assert!(again.sketches.same_recipe(&sketches));
}
