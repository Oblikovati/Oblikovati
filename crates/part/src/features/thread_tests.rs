// SPDX-License-Identifier: GPL-2.0-only
//! Thread from the API, from its panel, and through an edit (#4424).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, OFF, ON, chosen, selected, typed},
    test_modify_fixture::{TOP, UP, drilled_box, rod},
};
use crate::feature::{
    part::PartFeatureDefinition,
    thread::{ThreadHandedness, ThreadRecipe},
};
use serde_json::json;

fn thread(part: &Fixture) -> ThreadRecipe {
    match part.last() {
        PartFeatureDefinition::Thread(thread) => thread.recipe(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_class_and_the_standard_come_from_the_face_and_the_tables() {
    for (mut part, designation, standard, class) in [
        (rod(), "M10x1.5", "ISO", "6g"),
        (drilled_box(), "M6x1", "ISO", "6H"),
        (rod(), "3/8-16 UNC", "ANSI", "2A"),
        (drilled_box(), "1/4-20 UNC", "ANSI", "2B"),
    ] {
        let face = part.round_face();
        let volume = part.volume();
        let args = json!({ "faceRef": face, "designation": designation });
        assert_eq!(part.add("thread", args)["name"], "Thread1");
        let spec = thread(&part).spec;
        assert_eq!(
            (spec.thread_type.as_str(), spec.class.as_str()),
            (standard, class)
        );
        assert!(thread(&part).full_depth);
        part.assert_volume(volume);
    }
}

#[test]
fn a_thread_is_right_handed_until_the_request_tells_the_other_hand() {
    for (args, hand) in [
        (
            json!({ "designation": "M10x1.5" }),
            ThreadHandedness::RightHand,
        ),
        (
            json!({ "designation": "M10x1.5-LH" }),
            ThreadHandedness::LeftHand,
        ),
        (
            json!({ "designation": "M10x1.5", "leftHanded": true }),
            ThreadHandedness::LeftHand,
        ),
    ] {
        let mut part = rod();
        let mut args = args;
        args["faceRef"] = json!(part.round_face());
        part.add("thread", args);
        assert_eq!(thread(&part).spec.handedness, hand);
        assert_eq!(thread(&part).spec.designation, "M10x1.5");
    }
}

#[test]
fn a_thread_names_the_arguments_that_it_cannot_do() {
    let mut part = rod();
    let base = json!({ "faceRef": part.round_face(), "designation": "M10x1.5" });
    for (key, value) in [
        ("cut", json!(true)),
        ("tapered", json!(true)),
        ("modelDiameter", json!("minor")),
        ("offset", json!("1 mm")),
        ("length", json!("0 mm")),
        ("class", json!("6H")),
        ("designation", json!("M7x9")),
    ] {
        part.assert_refused("thread", &base, key, value);
    }
    let mut late = base;
    late["length"] = json!("5 mm");
    part.assert_refused("thread", &late, "offset", json!("-1 mm"));
    late["offset"] = json!("30 mm");
    part.add("thread", late);
    assert_eq!(
        thread(&part).offset,
        Some(crate::feature::work_geometry::DatumLength::Constant(3.0))
    );
}

#[test]
fn a_thread_needs_a_round_face() {
    let mut part = drilled_box();
    let top = part.face([1.5, 0.5, 0.0], UP.map(|axis| -axis));
    let args = json!({ "faceRef": top.trim_start_matches("face:"), "designation": "M6x1" });
    let error = part.try_add("thread", args).unwrap_err();
    assert!(
        error.contains("a cylindrical or conical face"),
        "{error}: {TOP:?}"
    );
}

#[test]
fn the_thread_panel_makes_and_edits_the_feature() {
    let mut part = rod();
    let face = selected([&format!("face:{}", part.round_face())]);
    part.panel(
        Kind::Thread,
        &[
            ("face", face.clone()),
            ("full_length", OFF),
            ("length", typed("12 mm")),
            ("offset", typed("3 mm")),
            ("left_handed", ON),
        ],
    );
    assert_eq!(thread(&part).spec.handedness, ThreadHandedness::LeftHand);
    let detail = part.edit_last(json!({ "scalars": [{ "index": 0, "value": "1.5" }] }));
    assert_eq!(detail.unwrap()["scalars"][0]["value"], 1.5);
    let args = json!({ "args": { "designation": "M10x1", "class": "6g" } });
    part.edit_last(args).unwrap();
    assert_eq!(thread(&part).spec.designation, "M10x1");
    let wrong = [("face", face), ("class", chosen("6H"))];
    part.assert_panel_refused(Kind::Thread, &wrong, "for an external ISO thread");
}
