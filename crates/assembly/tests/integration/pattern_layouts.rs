// SPDX-License-Identifier: GPL-2.0-only
//! A component pattern that refers to axes, and that the user edits (#4433).
use crate::wire_fixture::{WireAssembly, assert_near, position};
use oblikovati_api::wire::*;
use oblikovati_assembly::{AssemblyCommandSlice, PatternLayout, PatternRecord};
use serde_json::json;
use std::f64::consts::{FRAC_PI_2, TAU};

fn on_origin(entity: &str) -> Option<ConstraintGeomRef> {
    Some(ConstraintGeomRef {
        occurrence: 0,
        entity: entity.into(),
    })
}

fn grid(counts: [i64; 2]) -> PatternLayout {
    PatternLayout::Rectangular {
        along: [on_origin("X Axis"), on_origin("Y Axis")],
        reversed: [false, true],
        counts,
        spacings: [5.0, 3.0],
    }
}

fn ring(count: i64, angle: f64, fitted: bool, radius_point: bool) -> PatternLayout {
    PatternLayout::Circular {
        axis: on_origin("Z Axis").unwrap(),
        reversed: false,
        count,
        angle,
        fitted,
        radius_point: radius_point.then(|| ConstraintGeomRef {
            occurrence: 1,
            entity: "Center Point".into(),
        }),
    }
}

fn add(assembly: &mut WireAssembly, layout: &PatternLayout) -> PatternRecord {
    let (doc, sources) = (&mut assembly.document, &assembly.sources);
    AssemblyCommandSlice::add_pattern(doc, sources, &[1], layout).unwrap();
    doc.pattern_records().remove(0)
}

fn places(assembly: &mut WireAssembly) -> Vec<[f64; 3]> {
    assembly.components().iter().map(position).collect()
}

#[test]
fn a_pattern_follows_its_axes_and_gets_a_name() {
    let mut assembly = WireAssembly::with_bolts(&[[1.0, 0.0, 0.0]]);
    let made = add(&mut assembly, &grid([2, 2]));
    assert_eq!(made.name, "Component Pattern 1:1");
    assert_eq!(made.layout, Some(grid([2, 2])));
    assert_eq!(made.elements.len(), 4);
    let expected = [[1., 0., 0.], [6., 0., 0.], [1., -3., 0.], [6., -3., 0.]];
    for (actual, expected) in places(&mut assembly).into_iter().zip(expected) {
        assert_near(actual, expected);
    }
}

#[test]
fn an_edit_keeps_the_components_that_stay() {
    let mut assembly = WireAssembly::with_bolts(&[[1.0, 0.0, 0.0]]);
    let made = add(&mut assembly, &grid([3, 1]));
    let kept = made.elements[1].occurrences[0];
    let (doc, sources) = (&mut assembly.document, &assembly.sources);
    AssemblyCommandSlice::edit_pattern(doc, sources, made.id, &grid([2, 1])).unwrap();
    let edited = doc.pattern_records().remove(0);
    let elements = edited.elements.iter().map(|it| it.occurrences.clone());
    assert_eq!(elements.collect::<Vec<_>>(), [vec![1], vec![kept]]);
    assert_eq!(
        places(&mut assembly).len(),
        2,
        "the third component is gone"
    );
}

#[test]
fn a_fitted_angle_is_shared_by_all_elements() {
    for (angle, fitted, second) in [
        (FRAC_PI_2, false, [0., 2., 0.]),
        (TAU, true, [0., 2., 0.]),
        (3.0 * FRAC_PI_2, true, [0., 2., 0.]),
    ] {
        let mut assembly = WireAssembly::with_bolts(&[[2.0, 0.0, 0.0]]);
        let _ = add(&mut assembly, &ring(4, angle, fitted, false));
        assert_near(places(&mut assembly)[1], second);
    }
}

#[test]
fn a_fixed_orientation_moves_the_radius_point_only() {
    let mut assembly = WireAssembly::with_bolts(&[[2.0, 0.0, 0.0]]);
    let _ = add(&mut assembly, &ring(4, FRAC_PI_2, false, true));
    let second = assembly.components().remove(1);
    assert_near(position(&second), [0.0, 2.0, 0.0]);
    let across = [0, 4, 8].map(|cell| second.transform.cells[cell]);
    assert_near(across, [1.0, 0.0, 0.0]);
}

#[test]
fn an_independent_element_stays_where_it_is() {
    let mut assembly = WireAssembly::with_bolts(&[[1.0, 0.0, 0.0]]);
    let made = add(&mut assembly, &grid([3, 1]));
    let (doc, sources) = (&mut assembly.document, &assembly.sources);
    AssemblyCommandSlice::free_element(doc, sources, (made.id, 1), true).unwrap();
    let wider = PatternLayout::Rectangular {
        along: [on_origin("X Axis"), None],
        reversed: [false; 2],
        counts: [3, 1],
        spacings: [7.0, 0.0],
    };
    AssemblyCommandSlice::edit_pattern(doc, sources, made.id, &wider).unwrap();
    assert!(doc.pattern_records()[0].elements[1].independent);
    let at = places(&mut assembly);
    assert_near(at[1], [6.0, 0.0, 0.0]);
    assert_near(at[2], [15.0, 0.0, 0.0]);
}

#[test]
fn a_plane_is_not_a_direction_and_changes_nothing() {
    let mut assembly = WireAssembly::with_bolts(&[[1.0, 0.0, 0.0]]);
    let wrong = PatternLayout::Rectangular {
        along: [on_origin("XY Plane"), None],
        reversed: [false; 2],
        counts: [2, 1],
        spacings: [1.0; 2],
    };
    let (doc, sources) = (&mut assembly.document, &assembly.sources);
    let refused = AssemblyCommandSlice::add_pattern(doc, sources, &[1], &wrong).unwrap_err();
    assert!(refused.to_string().contains("got a plane"), "{refused}");
    assert!(doc.pattern_records().is_empty());
    let none = AssemblyCommandSlice::free_element(doc, sources, (9, 1), true).unwrap_err();
    assert!(none.to_string().contains("got 9"), "{none}");
}

/// Two bolts, and a turn of 90 degrees that repeats both one time.
fn turned_pair() -> (WireAssembly, PatternRecord) {
    let mut assembly = WireAssembly::with_bolts(&[[2.0, 0.0, 0.0], [3.0, 1.0, 0.0]]);
    let (doc, sources) = (&mut assembly.document, &assembly.sources);
    let layout = ring(2, FRAC_PI_2, false, false);
    AssemblyCommandSlice::add_pattern(doc, sources, &[1, 2], &layout).unwrap();
    let made = doc.pattern_records().remove(0);
    (assembly, made)
}

#[test]
fn two_components_keep_their_places_beside_each_other() {
    let (mut assembly, made) = turned_pair();
    assert_eq!(made.elements[0].occurrences, [1, 2]);
    assert_eq!(made.elements[1].occurrences.len(), 2);
    let at = places(&mut assembly);
    assert_eq!(at.len(), 4);
    assert_near(at[2], [0.0, 2.0, 0.0]);
    assert_near(at[3], [-1.0, 3.0, 0.0]);
}

#[test]
fn a_command_on_an_element_changes_all_its_components() {
    let (mut assembly, made) = turned_pair();
    let suppress = json!({"pattern": made.id, "element": 1, "suppressed": true});
    let _: PatternInfo = assembly.call(METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS, suppress);
    let suppressed = assembly.components().into_iter().map(|own| own.suppressed);
    assert_eq!(suppressed.collect::<Vec<_>>(), [false, false, true, true]);
    let mut to = assembly.component(3).transform;
    to.cells[11] += 4.0;
    let moved = json!({"pattern": made.id, "element": 1, "transform": to});
    let _: PatternInfo = assembly.call(METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION, moved);
    assert_near(places(&mut assembly)[3], [-1.0, 3.0, 4.0]);
    let _: DeletePatternResult =
        assembly.call(METHOD_ASSEMBLY_PATTERN_DELETE, json!({"pattern": made.id}));
    assert_eq!(
        places(&mut assembly).len(),
        2,
        "the repeated components stay"
    );
}

#[test]
fn a_component_that_is_deleted_leaves_the_pattern() {
    let (mut assembly, made) = turned_pair();
    let _: serde_json::Value = assembly.call(METHOD_ASSEMBLY_REMOVE, json!({"id": 2}));
    let (doc, sources) = (&mut assembly.document, &assembly.sources);
    let layout = ring(3, FRAC_PI_2, false, false);
    AssemblyCommandSlice::edit_pattern(doc, sources, made.id, &layout).unwrap();
    let edited = doc.pattern_records().remove(0);
    let counts = edited.elements.iter().map(|it| it.occurrences.len());
    assert_eq!(counts.collect::<Vec<_>>(), [1, 1, 1]);
}

#[test]
fn a_pattern_of_nothing_or_of_one_component_two_times_is_refused() {
    let mut assembly = WireAssembly::with_bolts(&[[1.0, 0.0, 0.0]]);
    let (doc, sources) = (&mut assembly.document, &assembly.sources);
    for wrong in [&[][..], &[1, 1]] {
        let refused = AssemblyCommandSlice::add_pattern(doc, sources, wrong, &grid([2, 1]));
        let refused = refused.unwrap_err().to_string();
        assert!(refused.contains(&format!("{wrong:?}")), "{refused}");
    }
    assert!(doc.pattern_records().is_empty());
}
