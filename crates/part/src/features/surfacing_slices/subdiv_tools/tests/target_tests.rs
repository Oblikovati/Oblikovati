// SPDX-License-Identifier: GPL-2.0-only
//! The subdivision tools that follow a curve, a surface, a plane, or a direction (#4405).
use super::*;
use crate::{
    feature::surfacing_feature::{BridgeForm, BridgeProfile, CageTool},
    features::surfacing_slices::subdiv_tools::ARGS,
};
use oblikovati_api::wire::featureargs::{CagePathPoint, EditSubdiv, SurfacingEntityRef};
use serde_json::Value;

/// The vertices of the sheet on its side at X = 5 cm.
fn side(part: &mut Fixture, id: u64) -> PanelValue {
    let places = cage_of(part, id).vertices.unwrap();
    let on_side = (0..places.len()).filter(|at| places[*at][0] == 5.0);
    sel_val(
        on_side
            .map(|at| format!("freeform/{id}/vertex/{at}"))
            .collect(),
    )
}

fn made_places(part: &mut Fixture) -> Vec<[f64; 3]> {
    let made = *part.doc.shown_forms().last().unwrap();
    cage_of(part, made).vertices.unwrap()
}

/// A straight curve at X = 6, Z = 1, longer than the side.
fn add_line(part: &mut Fixture) -> String {
    let points = ["6,-8,1", "6,-3,1", "6,3,1", "6,8,1"];
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    let id = part.doc.features().features().last().unwrap().id().0;
    format!("feature:{id}")
}

#[test]
fn a_row_goes_to_a_curve_and_follows_it() {
    let (mut part, id) = with_sheet();
    let curve = add_line(&mut part);
    let values = [
        ("operation", chosen("Align to Curve")),
        ("vertices", side(&mut part, id)),
        ("curve", selected([&curve])),
        ("curveProjection", chosen("View")),
        ("viewDirection", PanelValue::Text("1,0,1".into())),
        ("distribution", chosen("Arc Length")),
        ("rangeStart", typed("0")),
        ("rangeEnd", typed("1")),
    ];
    part.panel(Kind::EditSubdiv, &values);
    let places = made_places(&mut part);
    let moved = places.iter().filter(|at| (at[0] - 6.0).abs() < 1e-6);
    assert!(moved.clone().count() == 5 && moved.clone().all(|at| (at[2] - 1.0).abs() < 1e-6));
    assert_shown(&part, &values[..2]);
    assert_shown(&part, &values[3..]);
    assert_eq!(part.doc.shown_forms().len(), 1, "it replaces the sheet");
    let line: u64 = curve["feature:".len()..].parse().unwrap();
    let higher =
        json!({ "id": line, "args": { "points": [[6, -8, 2], [6, -3, 2], [6, 3, 2], [6, 8, 2]] } });
    part.request("features.edit", &higher).unwrap();
    let places = made_places(&mut part);
    assert_eq!(
        places
            .iter()
            .filter(|at| (at[2] - 2.0).abs() < 1e-6)
            .count(),
        5
    );
}

#[test]
fn a_border_goes_to_a_surface() {
    let (mut part, id) = with_sheet();
    let row = |y: f64| [6.0, 8.0, 10.0, 12.0].map(|x: f64| [x, y, 0.5 * (x - 6.0) + 1.0]);
    let rows = [-8.0, -3.0, 3.0, 8.0].map(row);
    let made = part.add("networkSurface", json!({ "uCurves": rows }));
    let values = [
        ("operation", chosen("Align to Surface")),
        ("vertices", side(&mut part, id)),
        ("surface", selected([&format!("body:{}", made["id"])])),
        ("approximation", chosen("Degree 2")),
        ("align", chosen("Limit Surface")),
        ("surfaceProjection", chosen("Closest")),
    ];
    part.panel(Kind::EditSubdiv, &values);
    let places = made_places(&mut part);
    let on = places
        .iter()
        .filter(|at| (at[0] - 6.0).abs() < 1e-5 && (at[2] - 1.0).abs() < 1e-5);
    assert_eq!(on.count(), 5, "{places:?}");
    // The next row goes down along the slope of the surface.
    let next = places.iter().filter(|at| at[2] < -0.1);
    assert!(next.clone().count() == 5);
    assert!(
        next.clone()
            .all(|at| (at[2] - 1.0 - 0.5 * (at[0] - 6.0)).abs() < 1e-5)
    );
    assert_shown(&part, &values[..2]);
    assert_shown(&part, &values[3..]);
    assert!(matches!(part.shown("surface"), PanelValue::Selection(it) if it.len() == 1));
}

#[test]
fn a_half_body_goes_to_the_symmetry_plane_of_the_part() {
    let (mut part, id) = with_sheet();
    let all: Vec<usize> = (0..25).collect();
    let moved = json!({ "id": id, "vertices": all, "translation": [5.05, 0.0, 0.0] });
    part.request("freeform.moveVertices", &moved).unwrap();
    let mut state = part.doc.symmetry_state();
    state.work_plane_ref = "origin/plane/yz".into();
    part.doc.set_symmetry_state(state);
    let body = format!("freeform/{id}");
    let values = [
        ("operation", chosen("Symmetry Align")),
        ("bodies", selected([&body])),
        ("seamTolerance", typed("1 mm")),
    ];
    part.panel(Kind::EditSubdiv, &values);
    let places = made_places(&mut part);
    assert_eq!(places.iter().filter(|at| at[0] == 0.0).count(), 5);
    assert_shown(&part, &values);
    assert_eq!(part.shown("symmetryPlane"), selected(["origin/plane/yz"]));
}

/// The middle of an edge needs no share, and a vertex is the end of an edge.
#[test]
fn a_cut_goes_from_an_edge_to_a_vertex() {
    let (mut part, id) = with_sheet();
    let start = edge(&mut part, id, [-5.0, 3.75]);
    let places = cage_of(&mut part, id).vertices.unwrap();
    let corner = places.iter().position(|at| [at[0], at[1]] == [-2.5, 5.0]);
    let vertex = format!("freeform/{id}/vertex/{}", corner.unwrap());
    let values = [
        ("operation", chosen("Cut")),
        ("cutPoints", selected([&start, &vertex])),
    ];
    part.panel(Kind::EditSubdiv, &values);
    assert_eq!(face_counts(&mut part), [17]);
    let PanelValue::Selection(shown) = part.shown("cutPoints") else {
        panic!("expected the selection of the cut points");
    };
    assert_eq!(shown[0], format!("{start}@0.5"));
    let again = [("operation", chosen("Cut")), ("cutPoints", sel_val(shown))];
    let (mut other, _) = with_sheet();
    other.panel(Kind::EditSubdiv, &again);
    assert_eq!(made_places(&mut other), made_places(&mut part));
}

#[test]
fn an_extrusion_takes_edges_and_a_direction() {
    let (sheet, id) = with_sheet();
    for (new_body, faces, bodies) in [(OFF, vec![17], 1), (ON, vec![1, 16], 2)] {
        let mut part = sheet.clone_of();
        let border = edge(&mut part, id, [5.0, 1.25]);
        let values = [
            ("operation", chosen("Extrude")),
            ("extrudeType", chosen("Subdiv Edges")),
            ("edges", selected([&border])),
            ("extrudeDistance", typed("20 mm")),
            ("directionType", chosen("Global")),
            ("directionAxis", chosen("X")),
            ("weldTogether", OFF),
            ("edgesAsNewBodies", new_body),
        ];
        part.panel(Kind::EditSubdiv, &values);
        assert_shown(&part, &values);
        assert_eq!((face_counts(&mut part), part.body_count()), (faces, bodies));
        let made = made_places(&mut part);
        assert_eq!(made.iter().filter(|at| at[0] == 7.0).count(), 2);
    }
}

/// The feature does not follow the axis, thus an edit without an axis keeps the direction.
#[test]
fn a_slanted_direction_stays_in_an_edit() {
    let (mut part, id) = with_sheet();
    let face = format!("freeform/{id}/face/5");
    let mut values = vec![
        ("operation", chosen("Extrude")),
        ("faces", selected([&face])),
        ("directionType", chosen("Vector")),
    ];
    part.assert_panel_refused(Kind::EditSubdiv, &values, "an axis");
    values.push(("directionKept", PanelValue::Text("3,0,4".into())));
    part.panel(Kind::EditSubdiv, &values);
    assert_shown(&part, &values);
    let places = made_places(&mut part);
    assert_eq!(
        places
            .iter()
            .filter(|at| (at[2] - 0.8).abs() < 1e-9)
            .count(),
        4
    );
}

fn two_sheets() -> (Fixture, [String; 2]) {
    let (mut part, first) = with_sheet();
    let second = add_sheet(&mut part);
    let all: Vec<usize> = (0..25).collect();
    let moved = json!({ "id": second, "vertices": all, "translation": [14.0, 0.0, 0.0] });
    part.request("freeform.moveVertices", &moved).unwrap();
    let sides = [(first, 5.0), (second, 9.0)].map(|(id, x)| edge(&mut part, id, [x, 1.25]));
    (part, sides)
}

#[test]
fn the_form_of_a_bridge_shows_after_its_sides_and_stays() {
    let (mut part, [first, second]) = two_sheets();
    let mut values = vec![
        ("operation", chosen("Bridge")),
        ("edges", selected([&first])),
        ("otherEdges", selected([&second])),
        ("divisions", typed("2")),
        ("bridgeProfile", chosen("Blend")),
        ("flip1", ON),
        ("flip2", ON),
    ];
    let shown = |values: &[(&str, PanelValue)]| {
        let values = values.iter().cloned();
        let values =
            InitialPanelValues::from_iter(values.map(|(id, value)| (id.to_owned(), value)));
        ["rotation", "flip1", "path", "bridgeProfile"].map(|field| is_shown(field, &values))
    };
    assert_eq!(shown(&values[..2]), [false; 4]);
    assert_eq!(shown(&values), [true; 4]);
    part.panel(Kind::EditSubdiv, &values);
    assert_shown(&part, &values);
    values.push(("rotation", typed("90 deg")));
    let (mut part, _) = two_sheets();
    part.assert_panel_refused(Kind::EditSubdiv, &values, "0 deg for an open side");
}

#[test]
fn a_bridge_follows_a_curve() {
    let (mut part, [first, second]) = two_sheets();
    let points = ["5,1.25,0", "6,1.25,4", "8,1.25,4", "9,1.25,0"];
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    let id = part.doc.features().features().last().unwrap().id().0;
    let values = [
        ("operation", chosen("Bridge")),
        ("edges", selected([&first])),
        ("otherEdges", selected([&second])),
        ("divisions", typed("2")),
        ("path", selected([&format!("feature:{id}")])),
    ];
    part.panel(Kind::EditSubdiv, &values);
    let places = made_places(&mut part);
    // The middle of a cubic curve with these points is at 3/4 of their height.
    let top = places.iter().filter(|at| (at[2] - 3.0).abs() < 1e-3);
    assert_eq!(top.count(), 2, "{places:?}");
    assert!(matches!(part.shown("path"), PanelValue::Selection(it) if it.len() == 1));
}

/// Bridges between faces had no form before #4405, and they were tangent to the body.
#[test]
fn a_bridge_of_an_old_file_keeps_its_form() {
    let read = |operation: &str| {
        let old = json!({ "operation": operation, "sides": [[[0, 1]], [[0, 2]]], "rows": 2 });
        serde_json::from_value::<CageTool>(old).unwrap()
    };
    let CageTool::BridgeFaces { form, .. } = read("bridgeFaces") else {
        panic!("expected a bridge between faces");
    };
    assert_eq!(form.profile, BridgeProfile::Blend);
    let CageTool::BridgeEdges { form, .. } = read("bridgeEdges") else {
        panic!("expected a bridge between edges");
    };
    assert_eq!(form, BridgeForm::default());
    let old = json!({ "operation": "extrude", "faces": [[0, 1]], "distanceCm": 2.0 });
    let extrude: CageTool = serde_json::from_value(old.clone()).unwrap();
    assert_eq!(serde_json::to_value(extrude).unwrap(), old);
}

/// A complete request of the contract type has no name that the table does not have.
#[test]
fn the_table_has_the_arguments_of_the_contract() {
    let target = || {
        Some(Box::new(SurfacingEntityRef {
            feature_id: 1,
            ..Default::default()
        }))
    };
    let request = EditSubdiv {
        picks: Some(vec![[0, 1]]),
        other_picks: Some(vec![[0, 1]]),
        keep_original: true,
        edge_loop: true,
        piece: Some(Box::new(1)),
        distance: "1".into(),
        share: Some(Box::new(0.5)),
        divisions: 1,
        crown: Some(Box::new(1.0)),
        bridges_faces: true,
        rotation: "1".into(),
        flip1: true,
        flip2: true,
        bridge_profile: "linear".into(),
        path: target(),
        sharpness: Some(Box::new(1.0)),
        cut_path: Some(vec![CagePathPoint { edge: 1, at: 0.5 }]),
        direction_type: "normal".into(),
        direction: Some(vec![1.0]),
        weld_together: Some(Box::new(true)),
        edges_as_new_bodies: true,
        single_face: true,
        both_sides: true,
        edge_flow: true,
        crosses: true,
        one_face: true,
        normal: Some(vec![1.0]),
        adaptive: true,
        lock_ends: Some(Box::new(true)),
        mode: "smooth".into(),
        strength: Some(Box::new(1.0)),
        crease_edges: true,
        tolerance: "1".into(),
        align_target: target(),
        align: "controlCage".into(),
        approximation: 3,
        projection: "closest".into(),
        distribution: "parameter".into(),
        range_start: Some(Box::new(0.0)),
        range_end: Some(Box::new(1.0)),
        plane: "xy".into(),
        ..Default::default()
    };
    let request = serde_json::to_value(request).unwrap();
    let mut given: Vec<&str> = request
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut known: Vec<&str> = ARGS.names();
    known.retain(|name| *name != "name");
    given.sort_unstable();
    known.sort_unstable();
    assert_eq!(given, known);
}

fn refusal(part: &mut Fixture, args: Value) -> String {
    part.try_add("editSubdiv", args).unwrap_err()
}

#[test]
fn an_option_without_a_function_is_refused_by_its_name() {
    let (mut part, id) = with_sheet();
    let bodies = json!([format!("#{id}")]);
    let line = add_line(&mut part);
    let line: u64 = line.strip_prefix("feature:").unwrap().parse().unwrap();
    let curve = json!({ "operation": "alignToCurve", "bodies": bodies, "picks": [[0, 0], [0, 1], [0, 2]],
        "alignTarget": { "featureId": line } });
    for (base, key, value, expected) in [
        (&curve, "approximation", json!(5), "3 for a curve"),
        (&curve, "distribution", json!("arcLength"), "its own point"),
        (
            &curve,
            "projection",
            json!("view"),
            "a direction for the projection",
        ),
        (&curve, "projection", json!("x"), "one of"),
        (&curve, "rangeEnd", json!(1.5), "from 0 to 1"),
        (&curve, "crown", json!(1.0), "for this operation"),
    ] {
        let mut args = base.clone();
        args[key] = value;
        let reason = refusal(&mut part, args);
        assert!(reason.contains(expected), "{key}: {reason}");
    }
    let crease =
        json!({ "operation": "crease", "bodies": bodies, "picks": [[0, 1]], "sharpness": 11 });
    assert!(refusal(&mut part, crease).contains("0 to 10"));
    let extrude = json!({ "operation": "extrude", "bodies": bodies, "picks": [[0, 1]],
        "distance": "1 cm", "directionType": "vector" });
    assert!(refusal(&mut part, extrude).contains("a direction for the type"));
}
