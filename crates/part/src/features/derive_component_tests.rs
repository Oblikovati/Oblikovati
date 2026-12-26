// SPDX-License-Identifier: GPL-2.0-only
//! A derived component of an assembly: its place, and the details that it loses (#4433).
use super::test_args_fixture::{Fixture, fixture};
use super::test_modify_fixture::drilled_box;
use crate::feature::derived_part::component::DetailKind;
use crate::feature::part::PartFeatureDefinition;
use serde_json::{Value, json};
use std::f64::consts::PI;

const SOURCE: &str = "/parts/plate.opd";
const BOX: f64 = 2.0;
/// The hole of 6 mm goes through the box of 20 mm.
const HOLE: f64 = PI * 0.3 * 0.3 * 2.0;
const AT_ORIGIN: [f64; 16] = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

fn target(source: &Fixture) -> Fixture {
    let mut part = fixture();
    part.doc.register_derived_source(SOURCE, &source.doc);
    part
}

fn component(placement: [f64; 16], removed: Value) -> Value {
    json!({
        "assembly": "/parts/machine.oad",
        "occurrence": "plate:1",
        "placement": placement,
        "removed": removed,
    })
}

fn assert_derived_volume(source: &Fixture, removed: Value, expected: f64) {
    let mut part = target(source);
    let component = component(AT_ORIGIN, removed);
    part.add(
        "derive",
        json!({ "sourcePath": SOURCE, "component": component }),
    );
    part.assert_volume(expected);
}

#[test]
fn a_derived_component_is_at_its_place_in_the_assembly() {
    let mut source = fixture();
    source.add_box();
    let mut part = target(&source);
    let mut placement = AT_ORIGIN;
    // A turn of 90 degrees about Z, and then a movement along X.
    placement[..8].copy_from_slice(&[0.0, -1.0, 0.0, 10.0, 1.0, 0.0, 0.0, 0.0]);
    let component = component(placement, json!([]));
    part.add(
        "derive",
        json!({ "sourcePath": SOURCE, "component": component }),
    );
    part.assert_volume(BOX);
    let shape = part.eval.evaluate(&mut part.doc).unwrap();
    let center = shape.bounds_center().unwrap();
    for (found, expected) in center.into_iter().zip([9.5, 1.5, 1.0]) {
        assert!((found - expected).abs() < 1e-6, "{center:?}");
    }
}

#[test]
fn a_derived_component_loses_the_holes_up_to_a_size() {
    let source = drilled_box();
    assert_derived_volume(&source, json!([]), BOX - HOLE);
    assert_derived_volume(&source, json!([{ "kind": "hole" }]), BOX);
    let up_to = |max: f64| json!([{ "kind": "hole", "max_cm": max }]);
    assert_derived_volume(&source, up_to(0.6), BOX);
    assert_derived_volume(&source, up_to(0.5), BOX - HOLE);
    assert_derived_volume(&source, json!([{ "kind": "fillet" }]), BOX - HOLE);
}

#[test]
fn a_derived_component_loses_its_chamfers() {
    let mut source = fixture();
    source.add_box();
    let edge = source.edge([1.5, 0.0, 2.0]);
    source.add("chamfer", json!({ "edgeRefs": [edge], "distance": "2 mm" }));
    assert_derived_volume(&source, json!([]), BOX - 0.02);
    assert_derived_volume(&source, json!([{ "kind": "chamfer", "max_cm": 0.2 }]), BOX);
}

#[test]
fn a_component_that_is_not_complete_is_refused_by_name() {
    let mut source = fixture();
    source.add_box();
    let mut part = target(&source);
    let base = json!({ "sourcePath": SOURCE });
    let mut flat = component(AT_ORIGIN, json!([]));
    flat["placement"] = json!([1.0, 0.0]);
    let mut nameless = component(AT_ORIGIN, json!([]));
    nameless["occurrence"] = json!(" ");
    let zero = component(AT_ORIGIN, json!([{ "kind": "hole", "max_cm": 0.0 }]));
    let unknown = component(AT_ORIGIN, json!([{ "kind": "screw" }]));
    for value in [flat, nameless, zero, unknown] {
        part.assert_refused("derive", &base, "component", value);
    }
}

#[test]
fn the_recipe_keeps_the_component() {
    let mut part = target(&drilled_box());
    let component = component(AT_ORIGIN, json!([{ "kind": "hole", "max_cm": 0.6 }]));
    part.add(
        "derive",
        json!({ "sourcePath": SOURCE, "component": component }),
    );
    let PartFeatureDefinition::DerivedPart(derived) = part.last() else {
        panic!("{:?}", part.last());
    };
    let kept = derived.resolve(None).component.unwrap();
    assert_eq!(kept.occurrence, "plate:1");
    assert_eq!(kept.removed[0].kind, DetailKind::Hole);
    let stored = serde_json::to_value(derived.recipe()).unwrap();
    let read = serde_json::from_value(stored).unwrap();
    assert_eq!(derived.recipe(), read);
}
