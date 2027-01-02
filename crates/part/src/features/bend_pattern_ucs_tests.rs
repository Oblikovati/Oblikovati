// SPDX-License-Identifier: GPL-2.0-only
//! Bend Part, Sketch Driven Pattern, and UCS from the API and from their panels (#4424).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, ON, fixture, selected, typed},
    test_modify_fixture::{add_lines, block},
};
use crate::feature::{
    part::PartFeatureDefinition,
    sketch_driven_pattern::SketchDrivenPatternBasePoint,
    ucs::{UcsDefinition, UcsPoint},
};
use oblikovati_api::wire::METHOD_WORK_FEATURES_SET_VISIBLE;
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

/// A plate of 60 x 20 x 2 mm on the plane XY, and the number of a sketch with a line across it.
fn plate() -> (Fixture, u64) {
    let mut part = fixture();
    let sides = [
        [[0.0, 0.0], [6.0, 0.0]],
        [[6.0, 0.0], [6.0, 2.0]],
        [[6.0, 2.0], [0.0, 2.0]],
        [[0.0, 2.0], [0.0, 0.0]],
    ];
    let outline = add_outline(&mut part, 300, &sides.map(|[start, _]| start));
    part.add(
        "extrude",
        json!({ "sketchIndex": part.position(outline), "distance": "2 mm" }),
    );
    let line = add_lines(&mut part, 400, 0.0, &[[[3.0, -1.0], [3.0, 3.0]]]);
    (part, line)
}

/// A closed polygon; its points have the numbers from `first`.
fn add_outline(part: &mut Fixture, first: u64, corners: &[[f64; 2]]) -> u64 {
    let mut sketch = Sketch2D::default();
    let count = corners.len() as u64;
    for (id, corner) in (first..).zip(corners) {
        sketch.add_point(SketchEntityId(id), *corner).unwrap();
    }
    for start in 0..count {
        let ends = [start, (start + 1) % count].map(|end| SketchEntityId(first + end));
        let line = SketchEntityId(first + 50 + start);
        sketch.add_line(line, ends).unwrap();
    }
    let added = part.doc.add_sketch("Outline", SketchPlane::xy(), sketch);
    added.unwrap().0
}

/// The highest middle point of an edge.
fn height(part: &mut Fixture) -> f64 {
    let edges = part.edges().into_iter();
    edges
        .map(|(_, middle)| middle[2])
        .fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn a_bend_turns_one_side_of_the_plate_up_or_down() {
    for (flip, is_up) in [(false, true), (true, false)] {
        let (mut part, line) = plate();
        let args = json!({
            "sketchIndex": part.position(line), "lineIndex": 0, "bendType": "radiusAndAngle",
            "radius": "5 mm", "angle": "90 deg", "flip": flip,
        });
        assert_eq!(part.add("bendPart", args)["name"], "BendPart1");
        assert_eq!(height(&mut part) > 1.0, is_up, "{}", height(&mut part));
    }
}

#[test]
fn a_bend_names_the_argument_that_is_wrong() {
    let (mut part, line) = plate();
    let base = json!({ "sketchIndex": part.position(line), "radius": "5 mm", "angle": "90 deg" });
    for (key, value) in [
        ("lineIndex", json!(9)),
        ("arcLength", json!("4 mm")),
        ("radius", json!("0 mm")),
        ("angle", Value::Null),
        ("bendType", json!("fold")),
        ("flip", json!("yes")),
    ] {
        part.assert_refused("bendPart", &base, key, value);
    }
}

#[test]
fn the_bend_panel_makes_and_edits_the_feature() {
    let (mut part, line) = plate();
    let line = selected([&format!("sketch:{line}/entity/450")]);
    let values = [
        ("line", line),
        ("radius", typed("5 mm")),
        ("angle", typed("45 deg")),
        ("flip", ON),
    ];
    part.panel(Kind::BendPart, &values);
    let detail = part.edit_last(json!({ "scalars": [{ "index": 1, "value": "60" }] }));
    let angle = detail.unwrap()["scalars"][1]["value"].as_f64().unwrap();
    assert!((angle - 60.0).abs() < 1e-9, "{angle}");
    let args = json!({ "args": {
        "bendType": "arcLengthAndAngle", "radius": null, "arcLength": "8 mm",
    } });
    part.edit_last(args).unwrap();
    part.assert_panel_shows_all_inputs();
}

/// The box with a pin of 2 x 2 x 5 mm on its top, and a sketch with single points.
fn pinned(points: &[[f64; 2]]) -> (Fixture, u64, u64) {
    let (mut part, _) = block();
    let corners = [[1.1, 0.1], [1.3, 0.1], [1.3, 0.3], [1.1, 0.3]];
    let pin = add_outline(&mut part, 300, &corners);
    let pin =
        json!({ "sketchIndex": part.position(pin), "distance": "25 mm", "operation": "join" });
    let source = part.add("extrude", pin)["id"].as_u64().unwrap();
    let mut sketch = Sketch2D::default();
    for (id, at) in (500..).zip(points) {
        sketch.add_point(SketchEntityId(id), *at).unwrap();
    }
    let added = part.doc.add_sketch("Points", SketchPlane::xy(), sketch);
    (part, source, added.unwrap().0)
}

const PIN: f64 = 0.02;

#[test]
fn a_sketch_pattern_copies_its_source_to_each_point() {
    let places = [[1.5, 0.5], [1.8, 0.8]];
    for (args, copies) in [
        (json!({ "points": [[1.5, 0.5, 0.0]] }), 1.0),
        (json!({ "points": [[1.5, 0.5, 0.0], [1.8, 0.8, 0.0]] }), 2.0),
        (json!({ "sketchIndex": true }), 2.0),
        (json!({ "sketchIndex": true, "pointEntities": [501] }), 1.0),
    ] {
        let (mut part, source, sketch) = pinned(&places);
        let mut args = args;
        if args.get("sketchIndex").is_some() {
            args["sketchIndex"] = json!(part.position(sketch));
        }
        args["sourceFeatures"] = json!([source]);
        part.add("patternSketchDriven", args);
        part.assert_volume(2.0 + PIN * (1.0 + copies));
    }
}

#[test]
fn a_sketch_pattern_names_the_points_that_it_cannot_use() {
    let (mut part, source, sketch) = pinned(&[[1.5, 0.5]]);
    let base = json!({ "sourceFeatures": [source] });
    part.assert_refused(
        "patternSketchDriven",
        &base,
        "points",
        json!([[9.0, 9.0, 0.0]]),
    );
    part.assert_refused("patternSketchDriven", &base, "points", json!([]));
    let mut base = base;
    base["sketchIndex"] = json!(part.position(sketch));
    part.assert_refused("patternSketchDriven", &base, "pointEntities", json!([300]));
    base["sketchIndex"] = json!(0);
    let error = part.try_add("patternSketchDriven", base).unwrap_err();
    assert!(error.contains("not a part of a curve"), "{error}");
}

#[test]
fn the_sketch_pattern_panel_makes_and_edits_the_feature() {
    let (mut part, source, sketch) = pinned(&[[1.5, 0.5], [1.8, 0.8]]);
    let values = [
        ("sources", selected([&format!("feature:{source}")])),
        ("points", selected([&format!("sketch:{sketch}")])),
    ];
    part.panel(Kind::SketchDrivenPattern, &values);
    part.assert_volume(2.0 + 3.0 * PIN);
    part.edit_last(json!({ "args": { "pointEntities": [500] } }))
        .unwrap();
    part.assert_volume(2.0 + 2.0 * PIN);
}

/// The center of the pin is [1.2, 0.2], and one of its corners is [1.1, 0.1].
#[test]
fn the_base_point_of_a_sketch_pattern_goes_to_each_sketch_point() {
    for (base, corner) in [(None, false), (Some("1.1,0.1,2.5"), true)] {
        let (mut part, source, sketch) = pinned(&[[1.5, 0.5]]);
        let values = [
            ("sources", selected([&format!("feature:{source}")])),
            ("points", selected([&format!("sketch:{sketch}")])),
            ("base_point", base.map_or(selected([]), |at| selected([at]))),
        ];
        part.panel(Kind::SketchDrivenPattern, &values);
        // The corner is at the top of the pin, thus the full copy is below the sketch plane.
        let (volume, end, normal) = match corner {
            true => (2.0 + 6.0 * PIN, [1.6, 0.6, -2.5], [0.0, 0.0, -1.0]),
            false => (2.0 + 2.0 * PIN, [1.5, 0.5, 2.5], [0.0, 0.0, 1.0]),
        };
        part.assert_volume(volume);
        part.face(end, normal);
        let uses_vertex = matches!(
            part.last(),
            PartFeatureDefinition::SketchDrivenPattern(pattern)
                if matches!(pattern.recipe().base_point, Some(SketchDrivenPatternBasePoint::Vertex(_)))
        );
        assert_eq!(uses_vertex, corner);
    }
    let (mut part, source, sketch) = pinned(&[[1.5, 0.5]]);
    let top = part.face([1.9, 0.9, 2.0], [0.0, 0.0, 1.0]);
    let values = [
        ("sources", selected([&format!("feature:{source}")])),
        ("points", selected([&format!("sketch:{sketch}")])),
        ("orientation", PanelValue::Choice("Reference Face".into())),
        ("reference_face", selected([&top])),
        ("compute_method", PanelValue::Choice("Adjust".into())),
    ];
    part.panel(Kind::SketchDrivenPattern, &values);
    part.assert_volume(2.0 + 2.0 * PIN);
    assert!(matches!(
        part.last(),
        PartFeatureDefinition::SketchDrivenPattern(p)
            if p.recipe().compute_method == crate::feature::sketch_driven_pattern::SketchDrivenPatternComputeMethod::Adjust
    ));
    let (mut part, source, sketch) = pinned(&[[1.5, 0.5]]);
    let base = json!({ "sourceFeatures": [source], "sketchIndex": part.position(sketch) });
    let short = json!([1.0, 2.0]);
    part.assert_refused("patternSketchDriven", &base, "basePoint", short);
}

fn ucs(part: &Fixture) -> &UcsDefinition {
    match part.last() {
        PartFeatureDefinition::Ucs(ucs) => ucs,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_ucs_has_the_directions_of_the_part_until_the_request_gives_others() {
    let mut part = fixture();
    assert_eq!(part.add("ucs", json!({}))["name"], "UCS1");
    assert_eq!(ucs(&part).z_dir(), [0.0, 0.0, 1.0]);
    let args =
        json!({ "origin": [1.0, 2.0, 3.0], "xDirection": [0, 2, 0], "yDirection": [0, 1, 5] });
    part.add("ucs", args);
    assert_eq!(ucs(&part).origin(), [1.0, 2.0, 3.0]);
    assert_eq!(ucs(&part).x_dir(), [0.0, 1.0, 0.0]);
    assert_eq!(ucs(&part).z_dir(), [1.0, 0.0, 0.0]);
    let base = json!({});
    part.assert_refused("ucs", &base, "origin", json!([1.0, 2.0]));
    let error = part
        .try_add("ucs", json!({ "yDirection": [1, 0, 0] }))
        .unwrap_err();
    assert!(error.contains("non-collinear"), "{error}");
}

#[test]
fn the_ucs_panel_makes_and_edits_the_frame() {
    let mut part = fixture();
    let values = [
        ("origin", selected(["1,1,1"])),
        ("x_point", selected(["1,3,1"])),
        ("y_point", selected(["1,1,2"])),
    ];
    part.panel(Kind::Ucs, &values);
    assert_eq!(ucs(&part).z_dir(), [1.0, 0.0, 0.0]);
    part.edit_last(json!({ "args": { "origin": [4.0, 0.0, 0.0] } }))
        .unwrap();
    assert_eq!(
        (ucs(&part).origin(), ucs(&part).x_dir()),
        ([4.0, 0.0, 0.0], [0.0, 1.0, 0.0])
    );
}

/// The frame shows its three planes, its three axes, and its center.
#[test]
fn a_ucs_is_drawn() {
    let mut part = fixture();
    part.add("ucs", json!({ "origin": [1.0, 2.0, 3.0] }));
    let shape = part.eval.evaluate(&mut part.doc).unwrap();
    let shown = shape.shown_datums(&part.doc);
    let count = |corners| {
        shown
            .iter()
            .filter(|(_, shape)| shape.len() == corners)
            .count()
    };
    assert_eq!([count(4), count(2), count(1)], [3, 3, 1], "{shown:?}");
    assert!(shown.iter().any(|(_, shape)| shape == &[[1.0, 2.0, 3.0]]));
}

/// Whether the view shows the frame that has the identity `id`.
fn frame_is_shown(part: &mut Fixture, id: u64) -> bool {
    let shape = part.eval.evaluate(&mut part.doc).unwrap();
    let start = format!("ucs/{id}/");
    let shown = shape.shown_datums(&part.doc);
    shown.iter().any(|(name, _)| name.starts_with(&start))
}

#[test]
fn the_visibility_request_hides_and_shows_a_ucs() {
    let mut part = fixture();
    let id = part.add("ucs", json!({}))["id"].as_u64().unwrap();
    assert!(frame_is_shown(&mut part, id));
    for (reference, visible) in [(format!("ucs/{id}"), false), ("UCS1".into(), true)] {
        let request = json!({ "ref": reference, "visible": visible });
        part.request(METHOD_WORK_FEATURES_SET_VISIBLE, &request)
            .unwrap();
        assert_eq!(frame_is_shown(&mut part, id), visible, "{reference}");
    }
    let wrong = json!({ "ref": format!("plane/{id}"), "visible": false });
    let error = part.request(METHOD_WORK_FEATURES_SET_VISIBLE, &wrong);
    assert!(error.unwrap_err().contains("work-plane"));
}

/// The recipe of an old file can hide the frame with its own flag.
#[test]
fn a_ucs_that_its_recipe_hides_can_be_shown() {
    let mut part = fixture();
    let hidden = UcsDefinition::new([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], None, false);
    let hidden = PartFeatureDefinition::Ucs(Box::new(hidden.unwrap()));
    let id = part.doc.append_feature("Frame", hidden).unwrap();
    assert!(!frame_is_shown(&mut part, id.0));
    part.doc.set_datum_visible(id, true).unwrap();
    assert!(frame_is_shown(&mut part, id.0));
}

/// Each field takes its item of the frame, and the feature then follows the frame (#4432).
#[test]
fn a_click_on_a_ucs_gives_the_item_that_the_field_takes() {
    let mut part = fixture();
    let id = part.add("ucs", json!({ "origin": [1.0, 2.0, 3.0] }))["id"].clone();
    let shape = part.eval.evaluate(&mut part.doc).unwrap();
    let pick = |kind, at: [f64; 2]| {
        let line = [[at[0], at[1], 10.0], [0.0, 0.0, -1.0]];
        let all = [([0.0, f64::INFINITY], false)];
        let picked = shape.pick_item(&part.doc, kind, line, &all, [0.05, 0.0]);
        picked.unwrap()
    };
    let item = |name: &str| Some(format!("ucs/{id}/{name}"));
    assert_eq!(pick(SelectorKind::Vertex, [1.0, 2.0]), item("point/center"));
    assert_eq!(pick(SelectorKind::Axis, [2.0, 2.0]), item("axis/x"));
    assert_eq!(pick(SelectorKind::WorkPlane, [1.5, 2.5]), item("plane/xy"));
}

/// The frame kept its old place when the box became higher.
#[test]
fn a_ucs_follows_the_vertices_and_the_work_point_that_define_it() {
    let mut part = fixture();
    part.add_box();
    part.panel(Kind::WorkPointCoordinates, &[("x", typed("9 cm"))]);
    let point = format!("point/{}", part.doc.features().features()[1].id().0);
    let values = [
        ("origin", selected(["2,1,2"])),
        ("x_point", selected([point.as_str()])),
        ("y_point", selected(["2,0,2"])),
    ];
    part.panel(Kind::Ucs, &values);
    let id = part.doc.features().features()[2].id();
    let frame = |part: &mut Fixture| {
        let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
        evaluated.evaluation().datum_evaluation().ucs(id).unwrap()
    };
    assert_eq!(frame(&mut part).origin, [2.0, 1.0, 2.0]);
    let higher = [("distance".to_owned(), typed("30 mm"))].into();
    let solid = part.doc.features().features()[0].id();
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, solid, &higher).unwrap();
    let moved = frame(&mut part);
    assert_eq!(moved.origin, [2.0, 1.0, 3.0]);
    assert!(moved.y_dir[1] < 0.0, "Y stays on its side: {moved:?}");
    assert!(moved.x_dir[2] < 0.0, "X goes down to the point: {moved:?}");
    let saved = serde_json::to_string(&ucs(&part).recipe()).unwrap();
    let opened = UcsDefinition::from_recipe(serde_json::from_str(&saved).unwrap()).unwrap();
    assert!(opened.same_recipe(ucs(&part)));
    let place = json!({ "args": { "origin": [4.0, 0.0, 0.0] } });
    part.edit_last(place).unwrap();
    assert_eq!(frame(&mut part).origin, [4.0, 0.0, 0.0]);
}

/// The panel changed a number of the API into a link when a vertex was at the same place.
#[test]
fn a_ucs_of_numbers_on_a_vertex_stays_a_ucs_of_numbers_in_the_panel() {
    let mut part = fixture();
    part.add_box();
    part.add("ucs", json!({ "origin": [2.0, 1.0, 2.0] }));
    part.assert_panel_shows_all_inputs();
    let id = part.doc.features().features()[1].id();
    let values = [("x_point".to_owned(), selected(["1,1,2"]))].into();
    PartFeatureSlice::edit_from_panel(&mut part.doc, &mut part.eval, id, &values).unwrap();
    let points = ucs(&part).points().expect("a link to the vertex").clone();
    assert_eq!(points.origin, Some(UcsPoint::At([2.0, 1.0, 2.0])));
    assert!(matches!(points.on_x, Some(UcsPoint::On(_))), "{points:?}");
    part.assert_panel_shows_all_inputs();
}
