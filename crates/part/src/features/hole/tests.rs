// SPDX-License-Identifier: GPL-2.0-only
//! The contract arguments and the panel of the Hole.
use crate::{
    feature::{
        hole::{HoleDrillPoint, HoleFastenerFit, HoleKind, HolePosition, HoleRecipe},
        part::PartFeatureDefinition,
    },
    features::{
        PartFeatureKind as Kind,
        args_fixture::{Fixture, chosen, fixture, selected, typed},
    },
};
use serde_json::{Value, json};
use std::f64::consts::PI;

const HOLE: &str = "hole";

/// A box of 1 x 1 x 2 cm, and the contract reference of its top face.
fn box_with_top() -> (Fixture, String) {
    let mut part = fixture();
    part.add_box();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    (part, top.trim_start_matches("face:").to_owned())
}

fn recipe(part: &Fixture) -> HoleRecipe {
    match part.last() {
        PartFeatureDefinition::Hole(hole) => hole.recipe(),
        other => panic!("{other:?}: expected a hole"),
    }
}

fn cylinder(diameter: f64, depth: f64) -> f64 {
    PI * diameter * diameter / 4.0 * depth
}

/// The volume that one hole with these arguments removes.
fn assert_removed(more: Value, removed: f64) {
    let (mut part, top) = box_with_top();
    let mut args = json!({ "faceRef": top, "diameter": "4 mm" });
    let given = more.as_object().unwrap().clone();
    args.as_object_mut().unwrap().extend(given);
    part.add(HOLE, args);
    part.assert_volume(2.0 - removed);
}

#[test]
fn the_depth_and_the_termination_set_the_length_of_the_bore() {
    assert_removed(json!({}), cylinder(0.4, 2.0));
    assert_removed(json!({ "depth": "5 mm" }), cylinder(0.4, 0.5));
    let through = json!({ "termination": "through-all" });
    assert_removed(through, cylinder(0.4, 2.0));
    let stop = json!({ "centroid": [1.5, 0.5, 0.0], "normal": [0.0, 0.0, -1.0] });
    let to_face = json!({ "termination": "to-face", "toFaceGeom": stop });
    assert_removed(to_face, cylinder(0.4, 2.0));
    let to_plane = json!({ "termination": "to-face", "toFace": "origin/plane/xy" });
    assert_removed(to_plane, cylinder(0.4, 2.0));
}

#[test]
fn a_seat_removes_its_own_material() {
    let counter = cylinder(0.8, 0.3) - cylinder(0.4, 0.3);
    for kind in ["counterbore", "spotface"] {
        let args = json!({ "type": kind, "counterDiameter": "8 mm", "counterDepth": "3 mm" });
        assert_removed(args, cylinder(0.4, 2.0) + counter);
    }
    let sink = json!({ "type": "countersink", "sinkDiameter": "8 mm", "includedAngle": "90 deg" });
    // A cone frustum from radius 0.4 to radius 0.2 cm, with a height of 0.2 cm.
    let frustum = PI * 0.2 / 3.0 * (0.16 + 0.08 + 0.04);
    let removed = cylinder(0.4, 2.0) + frustum - cylinder(0.4, 0.2);
    assert_removed(sink, removed);
}

#[test]
fn an_angled_drill_point_uses_the_twist_drill_angle() {
    let (mut part, top) = box_with_top();
    let args = json!({
        "faceRef": top, "diameter": "4 mm", "depth": "5 mm", "drillPoint": "angled",
    });
    part.add(HOLE, args.clone());
    let HoleDrillPoint::Angle(angle) = recipe(&part).options.drill_point else {
        panic!("expected an angled drill point");
    };
    assert!((angle - 118.0).abs() < 1e-9, "{angle}");
    assert!(part.volume() < 2.0 - cylinder(0.4, 0.5));
    let (mut part, _) = box_with_top();
    part.assert_refused(HOLE, &args, "drillPoint", json!("round"));
}

#[test]
fn the_center_moves_the_bore() {
    for center in [
        json!({ "center": [1.3, 0.3, 2.0] }),
        json!({ "centerExpr": ["13 mm", "3 mm", "20 mm"] }),
    ] {
        let (mut part, top) = box_with_top();
        let mut args = json!({ "faceRef": top, "diameter": "2 mm" });
        args.as_object_mut()
            .unwrap()
            .extend(center.as_object().unwrap().clone());
        part.add(HOLE, args.clone());
        let HolePosition::ModelPoint(point) = recipe(&part).position else {
            panic!("expected a point");
        };
        for (value, expected) in point.into_iter().zip([1.3, 0.3, 2.0]) {
            let value = value.resolve(part.doc.parameters()).unwrap();
            assert!((value - expected).abs() < 1e-12, "{value} != {expected}");
        }
        part.assert_refused(HOLE, &args, "centerExpr", json!(["1 mm"]));
    }
}

#[test]
fn a_clearance_hole_gets_its_bore_from_the_fastener() {
    let bores = [("close", 0.32), ("", 0.34), ("free", 0.36)];
    for (fit, bore) in bores {
        let (mut part, top) = box_with_top();
        let args = json!({ "faceRef": top, "clearance": { "fastener": "M3x0.5", "fit": fit } });
        part.add(HOLE, args.clone());
        part.assert_volume(2.0 - cylinder(bore, 2.0));
        let options = recipe(&part).options;
        assert_eq!(options.kind, HoleKind::Clearance);
        assert_eq!(options.fastener.unwrap().size, "M3");
        for bad in [
            json!({ "fastener": "M7" }),
            json!({ "fastener": "M3", "fit": "tight" }),
            json!({ "fastener": "M3", "standard": "ANSI" }),
        ] {
            part.assert_refused(HOLE, &args, "clearance", bad);
        }
        part.assert_refused(HOLE, &args, "diameter", json!("4 mm"));
    }
}

#[test]
fn a_tap_records_its_thread() {
    let (mut part, top) = box_with_top();
    let args = json!({
        "faceRef": top, "diameter": "4.2 mm", "tap": "tapped", "designation": "M5x0.8",
        "leftHanded": true,
    });
    part.add(HOLE, args.clone());
    let options = recipe(&part).options;
    assert_eq!(options.kind, HoleKind::Tapped);
    let thread = options.thread.unwrap();
    assert_eq!(
        (thread.designation.as_str(), thread.left_hand),
        ("M5x0.8", true)
    );
    part.assert_refused(HOLE, &args, "designation", json!(""));
    part.assert_refused(HOLE, &args, "tap", json!("glued"));
    part.assert_refused(HOLE, &args, "threadClass", json!("6H"));
}

#[test]
fn arguments_without_an_effect_are_refused() {
    let (mut part, top) = box_with_top();
    let args = json!({ "faceRef": top, "diameter": "4 mm" });
    part.assert_refused(HOLE, &args, "sinkDiameter", json!("8 mm"));
    part.assert_refused(HOLE, &args, "tipAngle", json!("90 deg"));
    part.assert_refused(HOLE, &args, "toFace", json!("origin/plane/xy"));
    part.assert_refused(HOLE, &args, "placement", json!("linear"));
    part.assert_refused(HOLE, &args, "termination", json!("from-to"));
    part.assert_refused(HOLE, &args, "type", json!("square"));
    part.assert_refused(HOLE, &args, "diameter", json!("0 mm"));
}

#[test]
fn the_panel_makes_each_type_of_bore() {
    let cases = [
        (vec![], 0.6),
        (vec![("diameter", typed("4 mm"))], 0.4),
        (
            vec![
                ("hole_type", chosen("Clearance")),
                ("fastener", chosen("M3")),
                ("fit", chosen("Loose")),
            ],
            0.36,
        ),
        (
            vec![
                ("hole_type", chosen("Tapped")),
                ("thread", chosen("M4x0.7")),
            ],
            0.33,
        ),
        (
            vec![
                ("hole_type", chosen("TaperTapped")),
                ("thread", chosen("1/16-27 NPT")),
            ],
            0.62,
        ),
    ];
    for (mut values, bore) in cases {
        let (mut part, top) = box_with_top();
        values.push(("placement", selected([&format!("face:{top}")])));
        part.panel(Kind::Hole, &values);
        part.assert_volume(2.0 - cylinder(bore, 2.0));
    }
    let (mut part, top) = box_with_top();
    let mixed = [
        ("placement", selected([&top])),
        ("hole_type", chosen("TaperTapped")),
    ];
    part.assert_panel_refused(Kind::Hole, &mixed, "designation");
}

#[test]
fn the_panel_uses_the_termination_the_drill_point_and_the_seat() {
    let (mut part, top) = box_with_top();
    let base = [
        ("placement", selected([&top])),
        ("diameter", typed("4 mm")),
        ("termination", chosen("Distance")),
        ("depth", typed("8 mm")),
        ("drill_point", chosen("Angle")),
        ("tip_angle", typed("90 deg")),
        ("seat", chosen("Counterbore")),
        ("seat_diameter", typed("8 mm")),
        ("seat_depth", typed("2 mm")),
    ];
    part.panel(Kind::Hole, &base);
    let options = recipe(&part).options;
    let HoleDrillPoint::Angle(angle) = options.drill_point else {
        panic!("expected an angled drill point");
    };
    assert!((angle - 90.0).abs() < 1e-9, "{angle}");
    // The 90 deg cone has a height equal to its radius.
    let tip = PI * 0.2_f64.powi(3) / 3.0;
    let seat = cylinder(0.8, 0.2) - cylinder(0.4, 0.2);
    part.assert_volume(2.0 - cylinder(0.4, 0.8) - tip - seat);
    let (mut part, top) = box_with_top();
    let stop = [
        ("placement", selected([&top])),
        ("termination", chosen("ToSurface")),
    ];
    part.assert_panel_refused(Kind::Hole, &stop, "termination_surface");
}

#[test]
fn the_fit_of_a_clearance_hole_is_recorded() {
    let (mut part, top) = box_with_top();
    let values = [
        ("placement", selected([&top])),
        ("hole_type", chosen("Clearance")),
        ("fit", chosen("Close")),
    ];
    part.panel(Kind::Hole, &values);
    let fastener = recipe(&part).options.fastener.unwrap();
    assert_eq!(
        (fastener.size.as_str(), fastener.fit),
        ("M6", HoleFastenerFit::Close)
    );
}
