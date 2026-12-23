// SPDX-License-Identifier: GPL-2.0-only
//! Wire requests for component patterns.
use crate::wire_fixture::{WireAssembly, assert_near, at, position};
use oblikovati_api::wire::*;
use serde_json::{Value, json};
use std::f64::consts::FRAC_PI_2;

fn circular(count: i64) -> Value {
    json!({
        "seed": 1, "kind": "circular", "origin": [10, 0, 0], "axis": [0, 0, 3],
        "angle": FRAC_PI_2, "count": count, "direction1": [0, 0, 0], "direction2": [0, 0, 0],
    })
}

fn rectangular(count1: i64, count2: i64) -> Value {
    json!({
        "seed": 1, "kind": "rectangular", "origin": [0, 0, 0], "axis": [0, 0, 0],
        "direction1": [2, 0, 0], "spacing1": 5, "count1": count1,
        "direction2": [0, 1, 0], "spacing2": 3, "count2": count2,
    })
}

fn with_circular(count: i64) -> (WireAssembly, CreatePatternResult) {
    let mut assembly = WireAssembly::with_bolts(&[[12.0, 0.0, 1.0]]);
    let created = assembly.call(METHOD_ASSEMBLY_PATTERN_CREATE, circular(count));
    (assembly, created)
}

fn active(assembly: &mut WireAssembly) -> Vec<u64> {
    let components = assembly.components().into_iter();
    let shown = components.filter(|component| !component.suppressed);
    shown.map(|component| component.id).collect()
}

#[test]
fn a_circular_pattern_turns_about_the_axis_through_its_origin() {
    let (_, created) = with_circular(4);
    let copies = created.created.unwrap();
    let expected = [[10.0, 2.0, 1.0], [8.0, 0.0, 1.0], [10.0, -2.0, 1.0]];
    assert_eq!(copies.len(), expected.len());
    for (copy, expected) in copies.iter().zip(expected) {
        assert_near(position(copy), expected);
    }
    let x_axis = [0, 4, 8].map(|cell| copies[0].transform.cells[cell]);
    assert_near(x_axis, [0.0, 1.0, 0.0]);
    let pattern = created.pattern;
    assert_eq!(pattern.elements.unwrap().len(), 4, "with the seed");
    assert_eq!(
        (pattern.kind.as_str(), pattern.suppression.as_str()),
        ("circular", "none")
    );
}

#[test]
fn a_rectangular_pattern_makes_a_grid_from_its_seed() {
    let mut assembly = WireAssembly::with_bolts(&[[1.0, 1.0, 0.0]]);
    let created: CreatePatternResult =
        assembly.call(METHOD_ASSEMBLY_PATTERN_CREATE, rectangular(3, 2));
    let positions: Vec<_> = created.created.unwrap().iter().map(position).collect();
    let expected = [[6.0, 1.0], [11.0, 1.0], [1.0, 4.0], [6.0, 4.0], [11.0, 4.0]];
    assert_eq!(positions, expected.map(|[x, y]| [x, y, 0.0]));
    let bom = json!({"view": "structured"});
    let bom: BOMViewResult = assembly.call(METHOD_ASSEMBLY_BOM_VIEW, bom);
    let rows = bom.rows.unwrap();
    assert_eq!((rows.len(), rows[0].quantity), (1, 6), "one part number");
}

#[test]
fn a_suppressed_pattern_keeps_its_seed() {
    let (mut assembly, created) = with_circular(3);
    let id = created.pattern.id;
    let mut suppress = |suppressed| {
        let request = json!({"pattern": id, "suppressed": suppressed});
        let info: PatternInfo = assembly.call(METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED, request);
        (info.suppression, active(&mut assembly))
    };
    assert_eq!(suppress(true), ("all".to_owned(), vec![1]));
    assert_eq!(suppress(false), ("none".to_owned(), vec![1, 2, 3]));
}

#[test]
fn one_element_can_be_suppressed_or_moved() {
    let (mut assembly, created) = with_circular(3);
    let id = created.pattern.id;
    let mut suppress = |element| {
        let request = json!({"pattern": id, "element": element, "suppressed": true});
        let info: PatternInfo = assembly.call(METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS, request);
        info.suppression
    };
    assert_eq!([suppress(2), suppress(1)], ["some", "all"]);
    let moved = RepositionPatternElementArgs {
        pattern: id,
        element: 1,
        transform: at(9.0, 9.0, 0.0),
    };
    let info: PatternInfo = assembly.call(METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION, moved);
    let flags: Vec<_> = info
        .elements
        .unwrap()
        .iter()
        .map(|e| e.repositioned)
        .collect();
    assert_eq!(flags, [false, true, false]);
    assert_eq!(position(&assembly.component(2)), [9.0, 9.0, 0.0]);
}

#[test]
fn an_element_request_names_its_method_and_refuses_the_seed() {
    let (mut assembly, created) = with_circular(3);
    let id = created.pattern.id;
    let methods = [
        METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
        METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
    ];
    for (method, (pattern, element)) in methods
        .into_iter()
        .flat_map(|method| [(id, 0), (id, 3), (id, -1), (99, 1)].map(|case| (method, case)))
    {
        let transform = at(5.0, 0.0, 0.0).cells;
        let request = json!({
            "pattern": pattern, "element": element, "suppressed": true, "transform": transform,
        });
        let refused = assembly.refusal(method, request);
        assert!(refused.contains(method), "{refused}");
        let value = if pattern == id { element } else { 99 };
        assert!(refused.contains(&format!("got {value}")), "{refused}");
    }
}

#[test]
fn a_deleted_pattern_removes_its_copies_and_keeps_its_seed() {
    let (mut assembly, created) = with_circular(3);
    let request = json!({"pattern": created.pattern.id});
    let deleted: DeletePatternResult = assembly.call(METHOD_ASSEMBLY_PATTERN_DELETE, &request);
    assert_eq!(deleted.deleted, created.pattern.id);
    assert_eq!(active(&mut assembly), [1]);
    let listed: PatternListResult = assembly.call(METHOD_ASSEMBLY_PATTERN_LIST, json!({}));
    assert!(listed.patterns.unwrap().is_empty());
    let refused = assembly.refusal(METHOD_ASSEMBLY_PATTERN_DELETE, request);
    assert!(refused.contains("existing pattern id"), "{refused}");
}

#[test]
fn a_pattern_without_a_count_or_a_direction_is_refused() {
    let mut assembly = WireAssembly::with_bolts(&[[0.0; 3]]);
    let mut flat = circular(3);
    flat["axis"] = json!([0, 0, 0]);
    let mut spiral = circular(3);
    spiral["kind"] = json!("spiral");
    let mut line = rectangular(2, 2);
    line["direction2"] = json!([0, 0, 0]);
    let cases = [
        (circular(0), "count >= 1, got 0"),
        (rectangular(2, 0), "got (2, 0)"),
        (flat, "axis"),
        (line, "direction2"),
        (spiral, "\"spiral\""),
    ];
    for (request, expected) in cases {
        let refused = assembly.refusal(METHOD_ASSEMBLY_PATTERN_CREATE, request);
        assert!(refused.contains(expected), "{expected}: {refused}");
    }
}
