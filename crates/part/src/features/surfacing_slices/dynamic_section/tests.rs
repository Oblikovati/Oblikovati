// SPDX-License-Identifier: GPL-2.0-only
//! The dynamic section through the wire methods, the panel edits, and the file (#4405).

use super::{DynamicSectionConfig, try_dispatch_dynamic_section};
use crate::{
    PartCodec,
    features::test_args_fixture::{Fixture, chosen, fixture, selected, typed},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

fn call(part: &mut Fixture, method: &str, args: Value) -> Result<Value, String> {
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    let method = format!("dynamicSection.{method}");
    let reply = try_dispatch_dynamic_section(doc, eval, &method, &args.to_string()).unwrap();
    let reply = reply.map_err(|cause| cause.to_string())?;
    Ok(serde_json::from_str(&reply).unwrap())
}

/// A pipe along X from X = 0 to 10 cm with a radius of 2 cm.
fn part_with_pipe() -> (Fixture, Value) {
    let mut part = fixture();
    let pipe = json!({ "shape": "cylinder", "radius": "2 cm", "height": "10 cm",
        "position": [0, 0, 0], "axis": [1, 0, 0] });
    let pipe = part.add("surfacePrimitive", pipe);
    let args = json!({ "surfaces": [{ "featureId": pipe["id"] }], "origin": [2, 0, 0],
        "normal": [1, 0, 0], "planeCount": 3, "stepSize": "1 cm" });
    (part, args)
}

fn config(part: &Fixture) -> DynamicSectionConfig {
    part.doc.dynamic_section().unwrap().clone()
}

fn edit(part: &mut Fixture, field: &str, value: &PanelValue) {
    let edited = part.doc.edited_dynamic_section(config(part), field, value);
    let edited = edited.unwrap();
    part.doc.set_dynamic_section(Some(edited)).unwrap();
}

#[test]
fn each_plane_gives_the_length_and_the_curvature_of_its_section() {
    let (mut part, args) = part_with_pipe();
    let features = part.doc.features().features().len();
    let reply = call(&mut part, "set", args).unwrap();
    assert_eq!(reply["active"], true);
    let curves = reply["curves"].as_array().unwrap();
    for plane in 0..3 {
        let own = curves.iter().filter(|it| it["planeIndex"] == plane);
        let length: f64 = own.map(|it| it["length"].as_f64().unwrap()).sum();
        assert!(
            (length - 4.0 * std::f64::consts::PI).abs() < 1e-6,
            "{length}"
        );
    }
    for curve in curves {
        // The section is an approximation of the circle within 1e-7 cm.
        assert!((curve["maxCurvature"].as_f64().unwrap() - 0.5).abs() < 1e-4);
        assert_eq!(curve["quillCount"], 50);
    }
    assert_eq!(part.doc.features().features().len(), features);
}

#[test]
fn a_plane_beside_the_surface_is_no_error() {
    let (mut part, mut args) = part_with_pipe();
    args["origin"] = json!([20, 0, 0]);
    let reply = call(&mut part, "set", args).unwrap();
    assert!(
        reply["active"] == true && reply.get("curves").is_none(),
        "{reply}"
    );
}

#[test]
fn clear_and_a_part_without_sections_answer_that_nothing_is_active() {
    let (mut part, args) = part_with_pipe();
    assert_eq!(call(&mut part, "get", json!({})).unwrap()["active"], false);
    call(&mut part, "set", args).unwrap();
    assert_eq!(call(&mut part, "get", json!({})).unwrap()["active"], true);
    assert_eq!(
        call(&mut part, "clear", json!({})).unwrap()["active"],
        false
    );
    assert!(part.doc.dynamic_section().is_none());
}

#[test]
fn a_wrong_value_is_named_and_the_sections_stay() {
    let (mut part, args) = part_with_pipe();
    call(&mut part, "set", args.clone()).unwrap();
    let before = config(&part);
    for (key, value) in [
        ("surfaces", json!([])),
        ("surfaces", json!([{ "featureId": 99 }])),
        ("planeCount", json!(0)),
        ("planeCount", json!(1001)),
        ("stepSize", json!("0 mm")),
        ("curvatureSamples", json!(1)),
        ("curvatureScale", json!(0)),
        ("planeRef", json!("XY")),
    ] {
        let mut wrong = args.clone();
        wrong[key] = value;
        let error = call(&mut part, "set", wrong).unwrap_err();
        let is_named = error.contains(key) || (key == "stepSize" && error.contains("planes"));
        assert!(is_named, "{key}: {error}");
        assert_eq!(config(&part), before);
    }
}

#[test]
fn a_file_keeps_the_sections_and_a_file_without_them_does_not_change() {
    let (mut part, args) = part_with_pipe();
    let without = PartCodec::save_opd(&part.doc).unwrap();
    call(&mut part, "set", args).unwrap();
    let saved = PartCodec::save_opd(&part.doc).unwrap();
    let read = PartCodec::load_opd(&saved).unwrap();
    assert_eq!(read.dynamic_section(), part.doc.dynamic_section());
    part.doc.set_dynamic_section(None).unwrap();
    assert_eq!(PartCodec::save_opd(&part.doc).unwrap(), without);
}

/// Three planes at 2, 3, and 4 cm have their middle at 3 cm.
#[test]
fn the_middle_of_the_planes_stays_when_the_user_changes_the_count_or_the_step() {
    let (mut part, args) = part_with_pipe();
    call(&mut part, "set", args).unwrap();
    edit(&mut part, "planeCount", &typed("5"));
    assert_eq!(config(&part).origin.unwrap(), [1.0, 0.0, 0.0]);
    edit(&mut part, "stepSize", &typed("5 mm"));
    assert_eq!(config(&part).origin.unwrap(), [2.0, 0.0, 0.0]);
    edit(&mut part, "direction", &chosen("Z"));
    assert_eq!(config(&part).origin.unwrap(), [3.0, 0.0, -1.0]);
    let before = config(&part);
    let wrong = part
        .doc
        .edited_dynamic_section(before, "planeCount", &typed("x"));
    assert!(wrong.unwrap_err().to_string().contains("planeCount"));
}

#[test]
fn the_tool_starts_with_each_visible_body_and_a_face_replaces_them() {
    let (mut part, _) = part_with_pipe();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let first = evaluated
        .first_dynamic_section(&part.doc, &[], Default::default())
        .unwrap();
    assert_eq!(first.surfaces.as_ref().unwrap().len(), 1);
    let origin = first.origin.clone().unwrap();
    assert!((origin[0] - 5.0).abs() < 1e-5, "{origin:?}");
    let shown = evaluated.dynamic_section(&part.doc, &first).unwrap();
    assert!(!shown.sections.is_empty());
    let place = [7.0, 0.0, 2.0];
    let picked = part.doc.section_with_face(first, "4f4b", place).unwrap();
    assert_eq!(picked.origin.unwrap(), place);
    let surfaces = picked.surfaces.unwrap();
    assert!(surfaces.len() == 1 && surfaces[0].reference_key == "4f4b");
}

#[test]
fn the_clip_is_at_the_first_plane_with_its_offset_and_its_side() {
    let (mut part, mut args) = part_with_pipe();
    args["visualClip"] = json!(true);
    args["clipFlip"] = json!(true);
    args["clipOffset"] = json!("-5 mm");
    call(&mut part, "set", args).unwrap();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let shown = evaluated
        .dynamic_section(&part.doc, &config(&part))
        .unwrap();
    assert_eq!(shown.clip, Some([[1.5, 0.0, 0.0], [-1.0, 0.0, 0.0]]));
}

#[test]
fn the_planes_follow_a_plane_of_the_part() {
    let (mut part, mut args) = part_with_pipe();
    for key in ["origin", "normal"] {
        args[key] = Value::Null;
    }
    args["planeRef"] = json!("YZ");
    args["planeCount"] = json!(2);
    call(&mut part, "set", args).unwrap();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let shown = evaluated
        .dynamic_section(&part.doc, &config(&part))
        .unwrap();
    let at_one = shown.sections.iter().filter(|it| it.plane == 1);
    let places: Vec<f64> = at_one
        .flat_map(|it| &it.path)
        .map(|at| at[0].abs())
        .collect();
    assert!(!places.is_empty() && places.iter().all(|x| (x - 1.0).abs() < 1e-6));
}

#[test]
fn the_origin_fields_move_the_first_plane_and_a_picked_plane_replaces_them() {
    let (mut part, args) = part_with_pipe();
    call(&mut part, "set", args).unwrap();
    edit(&mut part, "originX", &typed("4 cm"));
    edit(&mut part, "originZ", &typed("-5 mm"));
    assert_eq!(config(&part).origin.unwrap(), [4.0, 0.0, -0.5]);
    assert!(shown_panel(&part).contains("\"40 mm\""));
    edit(&mut part, "plane", &selected(["origin/plane/yz"]));
    let on_plane = config(&part);
    assert_eq!(on_plane.plane_ref, "origin/plane/yz");
    assert_eq!((on_plane.origin, on_plane.normal), (None, None));
    assert!(!shown_panel(&part).contains("originX"));
    edit(&mut part, "stepSize", &typed("1 mm"));
    assert_eq!(config(&part).origin, None, "the planes follow the plane");
    let reply = call(&mut part, "get", json!({})).unwrap();
    assert!(!reply["curves"].as_array().unwrap().is_empty());
    edit(&mut part, "direction", &chosen("X"));
    assert_eq!(config(&part).plane_ref, "");
    let refused = part
        .doc
        .edited_dynamic_section(config(&part), "originY", &typed("x mm"));
    assert!(refused.unwrap_err().to_string().contains("originY"));
}

fn shown_panel(part: &Fixture) -> String {
    let panel = part
        .doc
        .dynamic_section_panel("Inspect.DynamicSection", None);
    format!("{:?}", panel.unwrap().sections)
}

/// A mesh of a roof: two rectangles of 4 by 3 cm that meet at a height of 3 cm.
#[test]
fn a_mesh_gives_a_section_with_its_corners() {
    let mut part = fixture();
    let corners = [
        [0, 0, 0],
        [0, 4, 0],
        [4, 4, 3],
        [4, 0, 3],
        [8, 0, 0],
        [8, 4, 0],
    ];
    let facets = [[0, 1, 2], [0, 2, 3], [3, 2, 5], [3, 5, 4]].map(|facet| {
        let vertex = |[x, y, z]: [i32; 3]| format!("vertex {x} {y} {z}\n");
        let own = facet.map(|corner: usize| vertex(corners[corner])).concat();
        format!("facet normal 0 0 1\nouter loop\n{own}endloop\nendfacet\n")
    });
    let stl = format!("solid roof\n{}endsolid roof\n", facets.concat());
    let roof = part.add("mesh", json!({ "path": stl, "solid": false }));
    let args = json!({ "surfaces": [{ "featureId": roof["id"] }], "origin": [0, 1, 0],
        "normal": [0, 1, 0], "planeCount": 2, "stepSize": "1 cm" });
    let reply = call(&mut part, "set", args.clone()).unwrap();
    let curves = reply["curves"].as_array().unwrap();
    assert_eq!(curves.len(), 2, "{reply}");
    // Each side of the roof is 5 cm long: 4 cm along X and 3 cm along Z.
    let is_roof = |it: &Value| (it["length"].as_f64().unwrap() - 10.0).abs() < 1e-9;
    assert!(curves.iter().all(is_roof), "{reply}");
    let made = part.add("contourSections", args);
    let sections = made["outputs"]["surfaceReport"]["sections"].as_array();
    let keys = |it: &Value| it["curveKeys"].as_array().map_or(0, Vec::len);
    let keys: Vec<usize> = sections.unwrap().iter().map(keys).collect();
    assert_eq!(keys, [1, 1]);
}

#[test]
fn a_contour_keeps_the_sections() {
    let (mut part, args) = part_with_pipe();
    call(&mut part, "set", args).unwrap();
    assert_eq!(part.doc.persistent_section_args(), None);
    edit(&mut part, "persistentSections", &PanelValue::Toggle(true));
    let add = part.doc.persistent_section_args().unwrap();
    let made = part.add(add["kind"].as_str().unwrap(), add["args"].clone());
    let sections = made["outputs"]["surfaceReport"]["sections"].as_array();
    assert_eq!(sections.unwrap().len(), 3);
}

#[test]
fn the_panels_show_the_settings() {
    let (mut part, args) = part_with_pipe();
    call(&mut part, "set", args).unwrap();
    let shown = shown_panel(&part);
    assert!(shown.contains("\"3\"") && shown.contains("1 cm"), "{shown}");
    let panel = |part: &Fixture, command: &str| {
        let panel = part.doc.dynamic_section_panel(command, None).unwrap();
        let sections = panel.sections.iter().map(|section| section.id.clone());
        (sections.collect::<Vec<_>>(), panel)
    };
    let (order, sections) = panel(&part, "Inspect.DynamicSection");
    assert_eq!(order, ["sections", "clip"]);
    let waiting = ["clipFlip", "clipOffset", "persistentClip"].map(str::to_owned);
    assert_eq!(sections.disabled_fields, waiting.into());
    edit(&mut part, "visualClip", &PanelValue::Toggle(true));
    let (order, clip) = panel(&part, "Inspect.VisualClip");
    assert_eq!(order, ["clip", "sections"]);
    assert!(clip.disabled_fields.is_empty() && !clip.actions.can_cancel);
}

#[test]
fn the_first_body_gets_the_settings_that_waited_for_it() {
    let (mut part, _) = part_with_pipe();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let empty = DynamicSectionConfig::default();
    let edited = |before, field: &str, value: PanelValue| {
        part.doc
            .edited_dynamic_section(before, field, &value)
            .unwrap()
    };
    let draft = edited(empty, "direction", chosen("Y"));
    let draft = edited(draft, "stepSize", typed("7 mm"));
    let first = evaluated.first_dynamic_section(&part.doc, &[], draft);
    let first = first.unwrap();
    assert_eq!(first.normal.as_deref(), Some([0.0, 1.0, 0.0].as_slice()));
    assert_eq!(first.step_size, "7 mm");
    assert!((first.origin.unwrap()[0] - 5.0).abs() < 1e-5);
}

/// The kernel gives a curve of degree 8 here, and a curve of the application has 7 at most.
#[test]
fn a_section_of_a_free_surface_has_a_curvature() {
    let mut part = fixture();
    let row = |y: f64, z: f64| json!([[0, y, z], [3, y, z + 2.0], [6, y, z + 2.0], [9, y, z]]);
    let rows = [row(0.0, 0.0), row(3.0, 1.0), row(6.0, 1.0), row(9.0, 0.0)];
    let panel = part.add("networkSurface", json!({ "uCurves": rows }));
    let args = json!({ "surfaces": [{ "featureId": panel["id"] }], "origin": [4, 0, 0],
        "normal": [1, 0, 0], "curvatureSamples": 7 });
    let reply = call(&mut part, "set", args).unwrap();
    let curve = &reply["curves"][0];
    assert!(curve["maxCurvature"].as_f64().unwrap() > 0.01, "{reply}");
    assert_eq!(curve["quillCount"], 7);
}
