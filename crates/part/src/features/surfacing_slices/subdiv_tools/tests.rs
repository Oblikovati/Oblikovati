// SPDX-License-Identifier: GPL-2.0-only
//! The panel of the subdivision tools makes features that Edit shows again (#4405).
use super::*;
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
};
use oblikovati_api::wire::{FreeformGetCageResult, METHOD_FREEFORM_GET_CAGE};
use serde_json::json;

mod target_tests;

/// A part with a sheet of 4 x 4 faces with a side of 10 cm, and the number of its feature.
fn with_sheet() -> (Fixture, u64) {
    let mut part = fixture();
    let id = add_sheet(&mut part);
    (part, id)
}

fn add_sheet(part: &mut Fixture) -> u64 {
    let args = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "level": 4 });
    part.add("freeformPlane", args);
    part.doc.features().features().last().unwrap().id().0
}

fn cage_of(part: &mut Fixture, id: u64) -> FreeformGetCageResult {
    let reply = part.request(METHOD_FREEFORM_GET_CAGE, &json!({ "id": id }));
    serde_json::from_value(reply.unwrap()).unwrap()
}

/// The number of faces of each form that the part shows.
fn face_counts(part: &mut Fixture) -> Vec<usize> {
    let forms = part.doc.shown_forms();
    let count = |id| cage_of(part, id).faces.unwrap().len();
    let mut counts: Vec<usize> = forms.into_iter().map(count).collect();
    counts.sort_unstable();
    assert_eq!(part.body_count(), counts.len());
    counts
}

/// The edge of the form `id` with its middle nearest to `at`.
fn edge(part: &mut Fixture, id: u64, at: [f64; 2]) -> String {
    let cage = cage_of(part, id);
    let (places, faces) = (cage.vertices.unwrap(), cage.faces.unwrap());
    let mut edges: Vec<[i64; 2]> = Vec::new();
    for face in faces {
        let face = face.vertices.unwrap();
        for (number, start) in face.iter().enumerate() {
            let end = face[(number + 1) % face.len()];
            if !edges.contains(&[*start, end]) && !edges.contains(&[end, *start]) {
                edges.push([*start, end]);
            }
        }
    }
    let far = |ends: &[i64; 2]| {
        let [a, b] = ends.map(|end| places[end as usize]);
        ((a[0] + b[0]) / 2.0 - at[0]).hypot((a[1] + b[1]) / 2.0 - at[1])
    };
    let nearest = (0..edges.len()).min_by(|a, b| far(&edges[*a]).total_cmp(&far(&edges[*b])));
    format!("freeform/{id}/edge/{}", nearest.unwrap())
}

fn assert_shown(part: &Fixture, values: &[(&str, PanelValue)]) {
    for (field, value) in values {
        assert_eq!(part.shown(field), *value, "{field}");
    }
}

#[test]
fn a_bevel_shows_its_values_again() {
    let (mut part, id) = with_sheet();
    let middle = edge(&mut part, id, [0.0, 1.25]);
    let mut values = vec![
        ("operation", chosen("Bevel")),
        ("edges", selected([&middle])),
        ("bevelWidth", typed("2 mm")),
        ("divisions", typed("2")),
        ("crown", typed("0.5")),
        ("edgeLoop", ON),
    ];
    part.panel(Kind::EditSubdiv, &values);
    assert_shown(&part, &values);
    assert_eq!(face_counts(&mut part), [16 + 4 * 2]);
    let (mut part, _) = with_sheet();
    values[2] = ("bevelShare", typed("0.1"));
    values.push(("offsetMode", chosen("Relative")));
    part.panel(Kind::EditSubdiv, &values);
    assert_shown(&part, &values);
}

#[test]
fn a_bridge_and_a_weld_make_one_body_of_two() {
    for (tool, gap, faces) in [("Bridge", 2.0, 34), ("Weld", 0.1, 32)] {
        let (mut part, first) = with_sheet();
        let second = add_sheet(&mut part);
        let count = cage_of(&mut part, second).vertices.unwrap().len();
        let all: Vec<usize> = (0..count).collect();
        let moved = json!({ "id": second, "vertices": all, "translation": [10.0 + gap, 0.0, 0.0] });
        part.request("freeform.moveVertices", &moved).unwrap();
        let side = |part: &mut Fixture, id, x| {
            let rows: &[f64] = if tool == "Weld" {
                &[-3.75, -1.25, 1.25, 3.75]
            } else {
                &[-1.25, 1.25]
            };
            let edges = rows.iter().map(|y| edge(part, id, [x, *y]));
            sel_val(edges.collect())
        };
        let values = [
            ("operation", chosen(tool)),
            ("edges", side(&mut part, first, 5.0)),
            ("otherEdges", side(&mut part, second, 5.0 + gap)),
        ];
        part.panel(Kind::EditSubdiv, &values);
        assert_shown(&part, &values);
        assert_eq!(face_counts(&mut part), [faces], "{tool}");
    }
}

#[test]
fn a_weld_to_the_midpoint_is_in_the_middle_of_the_gap() {
    let (mut part, first) = with_sheet();
    let second = add_sheet(&mut part);
    let all: Vec<usize> = (0..25).collect();
    let moved = json!({ "id": second, "vertices": all, "translation": [10.2, 0.0, 0.0] });
    part.request("freeform.moveVertices", &moved).unwrap();
    let mut side = |id, x| {
        let rows = [-3.75, -1.25, 1.25, 3.75].into_iter();
        sel_val(rows.map(|y| edge(&mut part, id, [x, y])).collect())
    };
    let values = [
        ("operation", chosen("Weld")),
        ("edges", side(first, 5.0)),
        ("otherEdges", side(second, 5.2)),
        ("weldType", chosen("To Midpoint")),
    ];
    part.panel(Kind::EditSubdiv, &values);
    let made = part.doc.shown_forms()[0];
    let places = cage_of(&mut part, made).vertices.unwrap();
    let merged = places.iter().filter(|at| (at[0] - 5.1).abs() < 1e-9);
    assert_eq!((places.len(), merged.count()), (45, 5), "{places:?}");
}

#[test]
fn a_bridge_between_edges_inside_a_body_is_refused() {
    let (mut part, id) = with_sheet();
    let [left, right] = [-2.5, 2.5].map(|x| edge(&mut part, id, [x, 1.25]));
    let values = [
        ("operation", chosen("Bridge")),
        ("edges", selected([&left])),
        ("otherEdges", selected([&right])),
    ];
    part.assert_panel_refused(Kind::EditSubdiv, &values, "expected an edge of the border");
}

#[test]
fn an_extraction_makes_a_body_of_each_group_of_faces() {
    let faces = |id: u64, faces: &[usize]| {
        let names = faces
            .iter()
            .map(|face| format!("freeform/{id}/face/{face}"));
        sel_val(names.collect())
    };
    let all: Vec<usize> = (0..16).collect();
    for (picked, keeps, expected) in [
        (&[0, 15][..], OFF, vec![1, 1, 14]),
        (&[0, 1, 4, 5], OFF, vec![4, 12]),
        (&[0, 1, 4, 5], ON, vec![4, 16]),
        (&all, OFF, vec![16]),
    ] {
        let (mut part, id) = with_sheet();
        let values = [
            ("operation", chosen("Extract")),
            ("faces", faces(id, picked)),
            ("keepOriginal", keeps),
        ];
        part.panel(Kind::EditSubdiv, &values);
        assert_eq!(face_counts(&mut part), expected);
    }
}

#[test]
fn a_cut_through_a_form_makes_two_bodies() {
    let (mut part, id) = with_sheet();
    let line = [-3.75, -1.25, 1.25, 3.75].map(|x| edge(&mut part, id, [x, 0.0]));
    let values = [
        ("operation", chosen("Unweld Edges")),
        ("edges", sel_val(line.to_vec())),
    ];
    part.panel(Kind::EditSubdiv, &values);
    assert_shown(&part, &values);
    assert_eq!(face_counts(&mut part), [8, 8]);
}

#[test]
fn two_bodies_get_a_thickness_each() {
    let (mut part, first) = with_sheet();
    let second = add_sheet(&mut part);
    let [first, second] = [first, second].map(|id| format!("freeform/{id}"));
    let values = [
        ("operation", chosen("Thicken")),
        ("bodies", selected([&first, &second])),
        ("thickness", typed("-3 mm")),
        ("creaseEdges", ON),
    ];
    part.panel(Kind::EditSubdiv, &values);
    assert_eq!(face_counts(&mut part), [48, 48]);
    assert_shown(&part, &[values[2].clone(), ("bodies", selected([&second]))]);
}

#[test]
fn the_other_tools_show_their_values_again() {
    let (mut part, id) = with_sheet();
    let [left, right] = [-1.25, 1.25].map(|x| edge(&mut part, id, [x, 0.0]));
    let edges = || ("edges", selected([&left, &right]));
    let vertex = format!("freeform/{id}/vertex/12");
    let face = format!("freeform/{id}/face/5");
    for values in [
        vec![
            edges(),
            ("operation", chosen("Crease")),
            ("sharpness", typed("0.4")),
        ],
        vec![
            ("faces", selected([&face])),
            ("operation", chosen("Extrude")),
            ("extrudeDistance", typed("7 mm")),
        ],
        vec![
            ("faces", selected([&face])),
            ("operation", chosen("Delete")),
        ],
        vec![
            ("edges", selected([&left])),
            ("operation", chosen("Insert Edge")),
            ("insertMode", chosen("Perpendicular")),
            ("insertOffset", chosen("Distance")),
            ("parameterDistance", typed("5 mm")),
            ("pickLoop", OFF),
            ("sidesMode", chosen("Both")),
        ],
        vec![
            edges(),
            ("operation", chosen("Planarize Edges")),
            ("planeType", chosen("Z")),
            ("projectionType", chosen("Adaptive")),
            ("lockEnds", OFF),
        ],
        vec![
            edges(),
            ("operation", chosen("Planarize Edges")),
            ("viewDirection", PanelValue::Text("1,2,30".into())),
        ],
        vec![
            ("vertices", selected([&vertex])),
            ("operation", chosen("Smooth")),
            ("smoothMode", chosen("Relax")),
            ("strength", typed("0.5")),
        ],
    ] {
        let mut part = part.clone_of();
        part.panel(Kind::EditSubdiv, &values);
        assert_shown(&part, &values);
    }
}

#[test]
fn a_filled_hole_has_one_face_or_several() {
    for (mode, faces) in [("Single Face", 15), ("Multiple Faces", 17)] {
        let (mut part, id) = with_sheet();
        let picked = [5, 9].map(|face| format!("freeform/{id}/face/{face}"));
        let values = [
            ("operation", chosen("Delete")),
            ("faces", sel_val(picked.to_vec())),
        ];
        part.panel(Kind::EditSubdiv, &values);
        let open = part.doc.shown_forms()[0];
        let border = edge(&mut part, open, [-2.5, -1.25]);
        let values = [
            ("operation", chosen("Fill Hole")),
            ("edges", selected([&border])),
            ("fillMode", chosen(mode)),
        ];
        part.panel(Kind::EditSubdiv, &values);
        assert_shown(&part, &values);
        assert_eq!(face_counts(&mut part), [faces]);
    }
}

/// The sides of a cylinder are straight, thus the surface stays when the new loop is on them.
#[test]
fn a_new_loop_with_edge_flow_stays_on_the_sides_of_a_cylinder() {
    let mut part = fixture();
    let args = json!({
        "radius": "5 cm", "height": "10 cm", "facesAround": 8, "facesAlong": 1, "capped": false
    });
    part.add("freeformCylinder", args);
    let id = part.doc.shown_forms()[0];
    let values = [
        ("operation", chosen("Insert Edge")),
        ("edges", selected([&format!("freeform/{id}/edge/1")])),
        ("insertMode", chosen("Perpendicular")),
        ("parameter", typed("0.5")),
        ("edgeFlow", ON),
    ];
    part.panel(Kind::EditSubdiv, &values);
    let made = part.doc.shown_forms()[0];
    let places = cage_of(&mut part, made).vertices.unwrap();
    // The cage of a smooth cylinder with 8 faces is larger than its surface.
    let radius = 15.0 / (2.0 + std::f64::consts::FRAC_PI_4.cos());
    let is_on_side = |at: &[f64; 3]| (at[0].hypot(at[1]) - radius).abs() < 1e-6;
    assert!(places.iter().all(is_on_side), "{places:?}");
    let ring = places.iter().filter(|at| (at[2] - 5.0).abs() < 1e-6);
    assert_eq!((places.len(), ring.count()), (24, 8), "{places:?}");
}

#[test]
fn each_tool_shows_its_own_fields_and_disables_those_without_effect() {
    let mut values = panel_map([("operation", chosen("Bevel"))]);
    assert!(is_shown("crown", &values) && !is_shown("bevelShare", &values));
    assert!(!is_shown("faces", &values));
    assert_eq!(disabled(&values), ["crown"]);
    values.insert("divisions".into(), typed("2"));
    assert!(disabled(&values).is_empty());
    values.insert("operation".into(), chosen("Bridge"));
    assert!(is_shown("edges", &values) && !is_shown("faces", &values));
    values.insert("pickType".into(), chosen("Faces"));
    assert!(!is_shown("edges", &values) && is_shown("otherFaces", &values));
    values.insert("operation".into(), chosen("Weld"));
    assert_eq!(disabled(&values), ["weldTolerance"]);
    values.insert("operation".into(), chosen("Symmetry Align"));
    assert_eq!(disabled(&values), ["symmetryPlane"], "no body is picked");
    values.insert("bodies".into(), selected(["freeform/1"]));
    assert!(disabled(&values).is_empty());
    values.insert("operation".into(), chosen("Weld"));
    values.insert("weldType".into(), chosen("To Tolerance"));
    assert!(disabled(&values).is_empty());
}
