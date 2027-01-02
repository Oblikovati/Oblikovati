// SPDX-License-Identifier: GPL-2.0-only
//! Fillet Flange and Tube Flange through their panels, against the analytic places (#4405).
use super::{
    super::curve_line::CONTACT_CURVES,
    plate_tests::{Field, assert_edges, edges, entity, line_on, plate},
};
use crate::{
    document::PartDocument,
    features::{
        PartFeatureKind as Kind, PartFeatureSlice,
        test_args_fixture::{Fixture, OFF, ON, chosen, selected, typed},
    },
};
use oblikovati_api::wire::{
    METHOD_FEATURES_EDIT,
    featureargs::{KIND_FILLET_FLANGE, KIND_TUBE_FLANGE},
};
use oblikovati_command_core::PanelValue;
use oblikovati_storage::DocumentPackageCodec;
use serde_json::json;

fn with_edge(edge: &str, more: &[Field]) -> Vec<Field> {
    let mut fields = vec![(CONTACT_CURVES, edges([edge]))];
    fields.extend_from_slice(more);
    fields
}

fn text(rows: &str) -> PanelValue {
    PanelValue::Text(rows.to_owned())
}

/// The ball of 10 mm touches the plate and the wall x = 6, and the flange goes up in the wall.
#[test]
fn a_fillet_flange_keeps_the_perimeter() {
    let (mut part, edge) = plate();
    part.panel(Kind::FilletFlange, &with_edge(&edge, &[]));
    assert_edges(
        &mut part,
        [[5.0, 3.0, 0.0], [6.0, 3.0, 1.0], [6.0, 3.0, 2.0]],
    );
    assert_eq!(part.body_count(), 3, "the plate, the fillet and the flange");
    assert_eq!(part.shown("sectionMode"), chosen("G1 Circular"));
    assert_eq!(part.shown("wallType"), chosen("Normal"));
    assert_eq!(part.shown("modifyRange"), OFF);
}

/// The tube goes away from its contact, 10 mm out and 10 mm down, and then the flange down.
#[test]
fn a_tube_flange_starts_at_its_contact() {
    let (mut part, edge) = plate();
    part.panel(Kind::TubeFlange, &with_edge(&edge, &[]));
    let places = [[7.0, 3.0, -1.0], [7.0, 3.0, -2.0]];
    assert_edges(&mut part, places);
    assert_eq!(part.body_count(), 3, "the plate, the tube and the flange");
    let up = with_edge(&edge, &[("flipTube", ON), ("create", OFF)]);
    let (mut part, _) = plate();
    part.panel(Kind::TubeFlange, &up);
    assert_edges(&mut part, [[7.0, 3.0, 1.0]]);
    assert_eq!(part.body_count(), 2, "no flange");
}

#[test]
fn each_option_of_a_fillet_flange_is_shown_again() {
    let (mut part, edge) = plate();
    let options = [
        ("wallType", chosen("Draft")),
        ("draftVector", chosen("View")),
        ("viewDirection", text("-1,0,-4")),
        ("wallAngle", typed("3 deg")),
        ("sectionMode", chosen("G2 Curvature")),
        ("specify", chosen("Tangent offset")),
        ("tangentOffset", typed("8 mm")),
        ("formFactor", typed("0.8")),
        ("flangeType", chosen("Tangent")),
        ("length", typed("12 mm")),
        ("variable", chosen("Length")),
        ("lengthStations", text(r#"[["0.5","14 mm"]]"#)),
        ("modifyRange", ON),
        ("rangeStart", typed("0.1")),
        ("rangeEnd", typed("0.8")),
        ("chainSelect", OFF),
        ("showWall", ON),
        ("autoTrim", ON),
    ];
    part.panel(Kind::FilletFlange, &with_edge(&edge, &options));
    let shown = [
        "wallType",
        "draftVector",
        "viewDirection",
        "sectionMode",
        "specify",
        "flangeType",
        "variable",
        "modifyRange",
        "showWall",
        "autoTrim",
    ];
    for (field, value) in options.iter().filter(|(field, _)| shown.contains(field)) {
        assert_eq!(part.shown(field), *value, "{field}");
    }
    let PanelValue::Text(rows) = part.shown("lengthStations") else {
        panic!("{:?}", part.shown("lengthStations"));
    };
    let rows: Vec<[String; 2]> = serde_json::from_str(&rows).unwrap();
    let positions: Vec<_> = rows.iter().map(|[position, _]| position.as_str()).collect();
    assert_eq!(positions, ["0", "0.5", "1"]);
    assert_eq!(
        part.body_count(),
        4,
        "the plate, the fillet, the flange and the wall"
    );
}

/// The flange is 12 mm long in its middle and 10 mm at its ends.
#[test]
fn the_stations_of_one_size_stay_when_the_panel_shows_another_one() {
    let (mut part, edge) = plate();
    let options = [
        ("variable", chosen("Length")),
        ("radiusStations", text(r#"[["0.5","8 mm"]]"#)),
        ("lengthStations", text(r#"[["0.5","12 mm"]]"#)),
    ];
    part.panel(Kind::TubeFlange, &with_edge(&edge, &options));
    assert_edges(&mut part, [[6.8, 3.0, -0.8], [6.8, 3.0, -2.0]]);
}

/// A direction is a list of numbers, and the file must accept it in each place.
#[test]
fn a_saved_draft_opens_again() {
    let draft = [
        ("wallType", chosen("Draft")),
        ("draftVector", chosen("Z")),
        ("wallAngle", typed("5 deg")),
    ];
    let pulled = [
        ("flangeType", chosen("Draft angle")),
        ("draftVector", chosen("Z")),
    ];
    for (kind, options) in [
        (Kind::FilletFlange, &draft[..]),
        (Kind::TubeFlange, &pulled[..]),
    ] {
        let (mut part, edge) = plate();
        part.panel(kind, &with_edge(&edge, options));
        let saved = part.doc.encode_package().unwrap();
        let before = part.shown("draftVector");
        part.doc = PartDocument::decode_package(&saved).unwrap();
        assert_eq!(part.shown("draftVector"), before, "{kind:?}");
    }
}

/// The draft is 5 degrees from the pull direction -Z.
#[test]
fn a_drafted_tube_follows_its_pull_direction() {
    let (mut part, edge) = plate();
    let options = [
        ("flangeType", chosen("Draft angle")),
        ("draftAngle", typed("5 deg")),
        ("draftVector", chosen("Z")),
    ];
    part.panel(Kind::TubeFlange, &with_edge(&edge, &options));
    assert_eq!(part.shown("draftVector"), chosen("Z"));
    let ends: Vec<_> = part.edges().into_iter().map(|(_, at)| at).collect();
    let low = ends
        .iter()
        .copied()
        .min_by(|a, b| a[2].total_cmp(&b[2]))
        .unwrap();
    let high = ends
        .iter()
        .copied()
        .filter(|at| at[2] < -0.5 && at[2] > low[2] + 0.9)
        .max_by(|a, b| a[2].total_cmp(&b[2]))
        .unwrap();
    let angle = (low[0] - high[0])
        .atan2(high[2] - low[2])
        .abs()
        .to_degrees();
    assert!((angle - 5.0).abs() < 1e-3, "{angle}: {low:?} {high:?}");
}

#[test]
fn a_wrong_size_is_refused_with_its_range() {
    let (mut part, edge) = plate();
    for (field, value, reason) in [
        (
            "wallAngle",
            "95 deg",
            "wall angle 95 degrees: expected -89 to 89",
        ),
        ("radius", "0 mm", "radius 0 mm: expected 0.01 to 1000 mm"),
        ("length", "1200 mm", "flange length 1200 mm"),
        ("angle", "200 deg", "flange angle 200 degrees"),
    ] {
        let fields = with_edge(&edge, &[(field, typed(value))]);
        part.assert_panel_refused(Kind::FilletFlange, &fields, reason);
    }
}

/// The name of a parameter stays in the field, and the surface follows the parameter.
#[test]
fn the_sizes_follow_their_parameters() {
    let (mut part, edge) = plate();
    part.doc.add_user_parameter("R", "8 mm").unwrap();
    let fields = [("radius", typed("R")), ("length", typed("R"))];
    part.panel(Kind::FilletFlange, &with_edge(&edge, &fields));
    assert_eq!(part.shown("radius"), typed("R"));
    assert_eq!(part.shown("length"), typed("R"));
    assert_edges(&mut part, [[5.2, 3.0, 0.0], [6.0, 3.0, 1.6]]);
    part.doc.set_parameter_expression("R", "10 mm").unwrap();
    assert_edges(&mut part, [[5.0, 3.0, 0.0], [6.0, 3.0, 2.0]]);
}

#[test]
fn an_edit_changes_one_part_of_the_feature() {
    let (mut part, edge) = plate();
    let made = part.add(KIND_TUBE_FLANGE, json!({ CONTACT_CURVES: entity(&edge) }));
    let args = json!({ "flange": { "length": "20 mm" } });
    let edit = json!({ "id": made["id"], "args": args });
    part.request(METHOD_FEATURES_EDIT, &edit).unwrap();
    assert_edges(&mut part, [[7.0, 3.0, -1.0], [7.0, 3.0, -3.0]]);
}

/// A curve inside the plate is a contact for a tube, and a free curve is none for the two tools.
#[test]
fn a_curve_on_the_surface_and_a_free_curve() {
    let (mut part, _) = plate();
    let line = line_on(&mut part, 3.0);
    part.panel(Kind::TubeFlange, &[(CONTACT_CURVES, selected([&line]))]);
    part.panel(
        Kind::CvCurve,
        &[("points", selected(["0,0,3", "1,0,3", "2,0,3", "3,0,3"]))],
    );
    let id = part.doc.features().features().last().unwrap().id().0;
    let free = format!("feature:{id}");
    for kind in [Kind::FilletFlange, Kind::TubeFlange] {
        let slice = PartFeatureSlice::new(kind);
        let why = slice.pick_refusal(&mut part.doc, &mut part.eval, CONTACT_CURVES, &free);
        assert!(why.unwrap().contains("free curve"));
        part.assert_panel_refused(kind, &[(CONTACT_CURVES, selected([&free]))], "free curve");
    }
}

/// The chain goes from the edge of the plate to the edge that continues it, and not round a corner.
#[test]
fn a_chain_stops_at_a_corner() {
    let (mut part, edge) = plate();
    part.panel(
        Kind::FilletFlange,
        &with_edge(&edge, &[("chainSelect", ON)]),
    );
    let PanelValue::Selection(curves) = part.shown(CONTACT_CURVES) else {
        panic!("{:?}", part.shown(CONTACT_CURVES));
    };
    assert_eq!(curves.len(), 1, "{curves:?}");
}

/// An option without a function gives its name and its value.
#[test]
fn an_unready_option_is_refused_by_name() {
    let (mut part, edge) = plate();
    let base = json!({ CONTACT_CURVES: entity(&edge) });
    let refused = |part: &mut Fixture, kind, key: &str, value| {
        part.assert_refused(kind, &base, key, value);
    };
    let fillet = KIND_FILLET_FLANGE;
    refused(&mut part, fillet, "shiftMethod", json!("filletOnly"));
    refused(&mut part, fillet, "trimType", json!("curvesOnSurface"));
    refused(
        &mut part,
        fillet,
        "wallDirectionRef",
        json!({ "featureId": 1 }),
    );
    refused(&mut part, fillet, "wallType", json!("vertical"));
    refused(&mut part, fillet, "wallDirection", json!([0, 0, 1]));
    refused(&mut part, fillet, "structure", json!({ "degreeU": 5 }));
    refused(&mut part, fillet, "flange", json!({ "flip": true }));
    refused(&mut part, fillet, "section", json!({ "specify": "both" }));
    refused(
        &mut part,
        KIND_TUBE_FLANGE,
        "pullDirection",
        json!([0, 0, 1]),
    );
    refused(
        &mut part,
        KIND_TUBE_FLANGE,
        "flange",
        json!({ "type": "draftAngle" }),
    );
}
