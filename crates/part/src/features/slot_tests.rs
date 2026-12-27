// SPDX-License-Identifier: GPL-2.0-only
//! Slot from the API, from its panel, and through an edit (#4424).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{ON, chosen, selected, typed},
    test_modify_fixture::block,
};
use serde_json::{Value, json};
use std::f64::consts::PI;

const BOX: f64 = 2.0;

/// The area of a slot with round ends.
fn rounded(length: f64, width: f64) -> f64 {
    (length - width) * width + PI * width * width / 4.0
}

#[test]
fn a_slot_cuts_its_shape_to_its_end() {
    let round = rounded(0.6, 0.2);
    let cases = [
        (json!({ "depth": "5 mm" }), round * 0.5),
        (json!({}), round * BOX),
        (json!({ "termination": "through-all" }), round * BOX),
        (json!({ "shape": "rectangular", "depth": "5 mm" }), 0.06),
        (
            json!({ "depth": "5 mm", "rotation": "90 deg" }),
            round * 0.5,
        ),
        (
            json!({
                "shape": "rectangular", "depth": "5 mm", "type": "counterbore",
                "counterDiameter": "4 mm", "counterDepth": "1 mm",
            }),
            0.12 * 0.4 + 0.8 * 0.4 * 0.1,
        ),
    ];
    for (extra, removed) in cases {
        let (mut part, top) = block();
        let mut args = json!({ "faceRef": top, "length": "6 mm", "width": "2 mm" });
        for (key, value) in extra.as_object().unwrap() {
            args[key] = value.clone();
        }
        assert_eq!(part.add("slot", args)["name"], "Slot1");
        part.assert_volume(BOX - removed);
    }
}

#[test]
fn a_slot_names_the_argument_that_is_wrong() {
    let (mut part, top) = block();
    let base = json!({ "faceRef": top, "length": "6 mm", "width": "2 mm" });
    for (key, value) in [
        ("length", json!("1 mm")),
        ("length", Value::Null),
        ("width", json!("-1 mm")),
        ("shape", json!("oval")),
        ("depth", json!("0 mm")),
        ("counterDiameter", json!("4 mm")),
        ("flipDirection", json!("yes")),
    ] {
        part.assert_refused("slot", &base, key, value);
    }
    part.assert_volume(BOX);
}

#[test]
fn the_slot_panel_makes_and_edits_the_feature() {
    let (mut part, top) = block();
    let face = ("placement", selected([&format!("face:{top}")]));
    part.panel(
        Kind::Slot,
        &[
            face,
            ("shape", chosen("Rectangular")),
            ("length", typed("6 mm")),
            ("width", typed("2 mm")),
            ("rotation", typed("30 deg")),
            ("termination", chosen("Distance")),
            ("depth", typed("5 mm")),
            ("extend_start", ON),
        ],
    );
    part.assert_volume(BOX - 0.06);
    let detail = part.edit_last(json!({ "scalars": [{ "index": 2, "value": "1" }] }));
    assert_eq!(detail.unwrap()["scalars"][2]["value"], 1.0);
    part.assert_volume(BOX - 0.12);
}
