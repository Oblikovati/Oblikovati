// SPDX-License-Identifier: GPL-2.0-only
//! The displayed size of a work plane, and a work feature that lost its source (#4432, #1851).
use crate::codec::PartCodec;
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use oblikovati_api::wire::{
    METHOD_FEATURES_DELETE, METHOD_FEATURES_GET, METHOD_WORK_AXES_LIST, METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_FLIP_NORMAL, METHOD_WORK_PLANES_LIST,
    METHOD_WORK_PLANES_REDEFINE as REDEFINE, METHOD_WORK_POINTS_LIST,
};
use serde_json::{Value, json};

/// A box from (1, 0, 0) to (2, 1, 2) cm, and a plane 1 cm over the plane XY.
fn plane_over_box() -> Fixture {
    let mut part = fixture();
    part.add_box();
    let plane = json!({ "kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "1 cm" });
    part.request(METHOD_WORK_PLANES_CREATE, &plane).unwrap();
    part
}

fn last_plane(part: &mut Fixture) -> Value {
    let list = part.request(METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    list["planes"].as_array().unwrap().last().unwrap().clone()
}

fn redefined(part: &mut Fixture, mut change: Value) -> Result<Value, String> {
    change["index"] = last_plane(part)["index"].clone();
    let reply = part.request(REDEFINE, &change)?;
    Ok(reply["plane"].clone())
}

#[test]
fn a_plane_with_auto_resize_follows_the_size_of_the_box() {
    let mut part = plane_over_box();
    let fixed = json!([[-5.0, -5.0, 1.0], [5.0, 5.0, 1.0]]);
    assert_eq!(last_plane(&mut part)["size"], fixed);
    let plane = redefined(&mut part, json!({ "autoResize": true })).unwrap();
    assert_eq!(plane["autoResize"], true);
    // The margin is 0.3 cm, because one tenth of the longest side is less.
    let expected = [[0.7, -0.3, 1.0], [2.3, 1.3, 1.0]];
    for (corner, expected) in expected.iter().enumerate() {
        for (axis, expected) in expected.iter().enumerate() {
            let seen = plane["size"][corner][axis].as_f64().unwrap();
            assert!((seen - expected).abs() < 1.0e-6, "{plane}"); // tol:display
        }
    }
    let wide = json!({ "kind": "block", "min": [0.0, 0.0, 0.0], "max": [10.0, 1.0, 1.0] });
    let before = part.doc.features().features().len();
    part.add_primitive(&wide);
    assert!(part.doc.features().features().len() > before);
    let wider = last_plane(&mut part)["size"][1][0].as_f64().unwrap();
    assert!((wider - 11.0).abs() < 1.0e-6, "{wider}"); // tol:display
}

#[test]
fn the_list_shows_the_distance_that_a_change_of_the_plane_can_set() {
    let mut part = plane_over_box();
    let scalar = last_plane(&mut part)["scalars"][0].clone();
    assert_eq!(
        (&scalar["label"], &scalar["unit"]),
        (&json!("Offset"), &json!("cm"))
    );
    assert_eq!(scalar["value"], 1.0);
    let wanted = json!({ "scalars": [{ "index": scalar["index"], "value": "25 mm" }] });
    let plane = redefined(&mut part, wanted).unwrap();
    assert_eq!(plane["scalars"][0]["value"], 2.5);
    let list = part.request(METHOD_WORK_PLANES_LIST, &json!({})).unwrap();
    assert!(
        list["planes"][0].get("scalars").is_none(),
        "a plane of the origin"
    );
}

#[test]
fn a_plane_keeps_its_size_and_flags_in_the_file() {
    let mut part = plane_over_box();
    let size = json!([[1.0, 2.0, 1.0], [4.0, 6.0, 1.0]]);
    let change = json!({ "size": size, "grounded": true });
    let plane = redefined(&mut part, change).unwrap();
    assert_eq!((&plane["size"], &plane["grounded"]), (&size, &json!(true)));
    let saved = PartCodec::save_opd(&part.doc).unwrap();
    part.doc = PartCodec::load_opd(&saved).unwrap();
    let opened = last_plane(&mut part);
    assert_eq!(
        (&opened["size"], &opened["grounded"]),
        (&size, &json!(true))
    );
    let automatic = redefined(&mut part, json!({ "autoResize": true })).unwrap();
    assert_ne!(automatic["size"], size);
}

fn height(plane: &Value) -> &Value {
    &plane["origin"][2]
}

/// A new offset moves the plane although it is grounded, and the plane then stays there.
#[test]
fn a_grounded_plane_takes_new_inputs_and_a_flip_and_stays_again() {
    let mut part = plane_over_box();
    redefined(&mut part, json!({ "grounded": true })).unwrap();
    let up = last_plane(&mut part)["normal"].clone();
    let offset = json!({ "scalars": [{ "index": 0, "value": "3 cm" }] });
    let moved = redefined(&mut part, offset).unwrap();
    assert_eq!(
        (height(&moved), &moved["grounded"]),
        (&json!(3.0), &json!(true))
    );
    let index = json!({ "index": moved["index"] });
    part.request(METHOD_WORK_PLANES_FLIP_NORMAL, &index)
        .unwrap();
    let flipped = last_plane(&mut part);
    assert_eq!(height(&flipped), &json!(3.0));
    assert_ne!(flipped["normal"], up);
    let resized = redefined(&mut part, json!({ "autoResize": true })).unwrap();
    assert_eq!(resized["normal"], flipped["normal"]);
}

#[test]
fn a_wrong_size_is_refused_and_changes_nothing() {
    let mut part = plane_over_box();
    let before = last_plane(&mut part);
    let line = json!([[1.0, 2.0, 1.0], [1.0, 6.0, 1.0]]);
    let wrong = [
        (
            json!({ "size": line, "scalars": [{ "index": 0, "value": "9 cm" }] }),
            "rectangle",
        ),
        (json!({ "size": [[1.0, 2.0, 1.0]] }), "two corners"),
        (
            json!({ "size": [[0, 0, 0], [1, 1, 0]], "autoResize": true }),
            "automatic size",
        ),
    ];
    for (change, expected) in wrong {
        let cause = redefined(&mut part, change).unwrap_err();
        assert!(cause.contains(expected), "{cause}");
        assert_eq!(last_plane(&mut part), before);
    }
}

fn answers(part: &mut Fixture, method: &str, list: &str) -> Vec<Value> {
    let reply = part.request(method, &json!({})).unwrap();
    let items = reply[list].as_array().unwrap().clone();
    let is_own = |item: &Value| item["isOrigin"] != true;
    items.into_iter().filter(is_own).collect()
}

/// The plane told only that it has no geometry, and not the cause.
#[test]
fn a_work_feature_without_its_source_tells_the_cause_and_the_part_continues() {
    let mut part = plane_over_box();
    let edges = [[2.0, 1.0, 1.0], [2.0, 0.0, 1.0]].map(|middle| part.edge(middle));
    let edges = edges.each_ref().map(|edge| format!("edge:{edge}"));
    let [first, second] = &edges;
    let both = [("edge", selected([first.as_str(), second.as_str()]))];
    part.panel(Kind::WorkPlaneTwoEdges, &both);
    let one = [("edge", selected([first.as_str()]))];
    part.panel(Kind::WorkAxisFromGeometry, &one);
    let corner = [
        ("origin", selected(["2,1,2"])),
        ("x_point", selected(["3,1,2"])),
    ];
    part.panel(Kind::Ucs, &corner);
    part.panel(Kind::WorkPointCoordinates, &[("x", typed("9 cm"))]);
    let solid = part.doc.features().features()[0].id();
    part.doc.set_suppressed(solid, true).unwrap();
    let planes = answers(&mut part, METHOD_WORK_PLANES_LIST, "planes");
    let axes = answers(&mut part, METHOD_WORK_AXES_LIST, "axes");
    let points = answers(&mut part, METHOD_WORK_POINTS_LIST, "points");
    for well in [&planes[0], &points[0]] {
        assert_eq!(well["healthy"], true, "{well}");
    }
    for sick in [&planes[1], &axes[0]] {
        assert_eq!(sick["healthy"], false, "{sick}");
        let reason = sick["reason"].as_str().unwrap_or_default();
        let expected = "Extrusion1: the feature is suppressed or has no body";
        assert!(reason.contains(expected), "{sick}");
    }
    let ucs = part.doc.features().features();
    let ucs = ucs.iter().find(|feature| feature.name() == "UCS1").unwrap();
    let ucs = json!({ "id": ucs.id().0 });
    let ucs = part.request(METHOD_FEATURES_GET, &ucs).unwrap();
    assert!(
        ucs.to_string().contains("Extrusion1: the feature is"),
        "{ucs}"
    );
    part.doc.set_suppressed(solid, false).unwrap();
    let planes = answers(&mut part, METHOD_WORK_PLANES_LIST, "planes");
    assert_eq!(planes[1]["healthy"], true, "{}", planes[1]);
}

/// A plane, an axis, or a point that another feature reads stays in the part.
#[test]
fn a_work_feature_with_readers_is_not_deleted_and_the_answer_names_them() {
    let mut part = plane_over_box();
    let base = part.doc.features().features()[1].id();
    let over = format!("plane/{}", base.0);
    let over = json!({ "kind": "plane-offset", "refs": [over], "offset": "1 cm" });
    part.request(METHOD_WORK_PLANES_CREATE, &over).unwrap();
    let reader = part.doc.features().features()[2].id();
    let delete = |id: crate::feature::FeatureId| json!({ "id": id.0 });
    let refused = part.request(METHOD_FEATURES_DELETE, &delete(base));
    let refused = refused.unwrap_err();
    assert!(refused.contains(&reader.0.to_string()), "{refused}");
    println!("{refused}");
    assert_eq!(last_plane(&mut part)["healthy"], true);
    part.request(METHOD_FEATURES_DELETE, &delete(reader))
        .unwrap();
    part.request(METHOD_FEATURES_DELETE, &delete(base)).unwrap();
}
