// SPDX-License-Identifier: GPL-2.0-only
//! Coil, Emboss, Rib, and Unwrap from the API, from their panels, and through an edit (#4308).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, OFF, ON, chosen, fixture, selected, typed},
};
use crate::{
    codec::PartCodec,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition},
};
use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods};
use martensite_tkg3d::adaptor3d::Adaptor3dSurface;
use martensite_tkmath::geom_abs::SurfaceType;
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use serde_json::{Value, json};
use std::f64::consts::PI;

const TOP: f64 = 2.0;

/// The box from (1, 0, 0) to (2, 1, 2) cm, with one more sketch in the plane `z`.
fn box_with_sketch(sketch: Sketch2D, plane: SketchPlane) -> (Fixture, u64) {
    let mut part = fixture();
    part.add_box();
    let id = part.doc.add_sketch("Sketch2", plane, sketch).unwrap();
    (part, id.0)
}

/// The points have the numbers from `first`, and the lines from `first + 20`.
fn outline(first: u64, corners: &[[f64; 2]], closed: bool) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, corner) in (first..).zip(corners) {
        sketch.add_point(SketchEntityId(id), *corner).unwrap();
    }
    let count = corners.len() as u64;
    let lines = if closed { count } else { count - 1 };
    for start in 0..lines {
        let ends = [start, (start + 1) % count].map(|end| SketchEntityId(first + end));
        sketch
            .add_line(SketchEntityId(first + 20 + start), ends)
            .unwrap();
    }
    sketch
}

fn plane(origin: [f64; 3], x_axis: [f64; 3], y_axis: [f64; 3]) -> SketchPlane {
    SketchPlane::new(origin, x_axis, y_axis, SketchPlaneOptions::default()).unwrap()
}

/// A square of 0.5 x 0.5 cm on the top of the box.
fn emboss_part() -> (Fixture, u64) {
    let square = [[1.25, 0.25], [1.75, 0.25], [1.75, 0.75], [1.25, 0.75]];
    let top = plane([0.0, 0.0, TOP], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    box_with_sketch(outline(100, &square, true), top)
}

fn edit(part: &mut Fixture, change: Value) -> Result<Value, String> {
    let id = part.doc.features().features().last().unwrap().id();
    let mut request = json!({ "id": id.0 });
    for (key, value) in change.as_object().unwrap() {
        request[key] = value.clone();
    }
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    let request = request.to_string();
    let reply = PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_EDIT, &request);
    let reply = reply.map_err(|cause| cause.to_string())?;
    let reply: Value = serde_json::from_str(&reply).unwrap();
    Ok(reply["feature"].clone())
}

/// A detail names its problem in `health`; a healthy feature has no such field.
fn assert_healthy(detail: &Value) {
    assert_eq!(detail.get("health"), None, "{detail}");
}

#[test]
fn an_emboss_raises_or_engraves_its_profile() {
    let cases = [
        (json!({}), 2.025),
        (json!({ "engrave": true }), 1.975),
        (json!({ "type": "engraveFromFace", "engrave": true }), 1.975),
        (json!({ "type": "engraveFromFace" }), 1.975),
    ];
    for (extra, volume) in cases {
        let (mut part, sketch) = emboss_part();
        let mut args =
            json!({ "sketchIndex": part.position(sketch), "profileIndex": 0, "depth": "1 mm" });
        for (key, value) in extra.as_object().unwrap() {
            args[key] = value.clone();
        }
        assert_eq!(part.add("emboss", args)["name"], "Emboss1");
        part.assert_volume(volume);
    }
}

#[test]
fn an_emboss_names_the_arguments_that_it_cannot_do() {
    let (mut part, sketch) = emboss_part();
    let base = json!({ "sketchIndex": part.position(sketch), "profileIndex": 0, "depth": "1 mm" });
    let cases = [
        ("profileIndices", json!([0, 1])),
        ("textEntity", json!(100)),
        ("wrapToFace", json!("00ff")),
        ("depth", json!("0 mm")),
        ("taper", json!("90 deg")),
        ("type", json!("fromSpace")),
        ("flipDirection", json!("yes")),
    ];
    for (key, value) in cases {
        part.assert_refused("emboss", &base, key, value);
    }
    let mut both = base;
    both["type"] = json!("fromPlane");
    part.assert_refused("emboss", &both, "engrave", json!(true));
    part.assert_volume(2.0);
}

#[test]
fn an_emboss_needs_exactly_one_body() {
    let mut part = fixture();
    let args = json!({ "sketchIndex": 0, "profileIndex": 0, "depth": "1 mm" });
    let error = part.try_add("emboss", args).unwrap_err();
    assert!(error.contains("exactly one solid body, got 0"), "{error}");
}

#[test]
fn the_emboss_panel_makes_and_edits_the_feature() {
    let (mut part, sketch) = emboss_part();
    let profile = selected([&format!("sketch:{sketch}/profile/0")]);
    part.panel(Kind::Emboss, &[("profile", profile)]);
    part.assert_volume(2.025);
    let edited = edit(
        &mut part,
        json!({ "args": { "type": "engraveFromFace", "depth": "2 mm" } }),
    );
    assert_healthy(&edited.unwrap());
    part.assert_volume(1.95);
    let scalar = json!({ "scalars": [{ "index": 0, "value": "0.4" }] });
    let detail = edit(&mut part, scalar).unwrap();
    assert_eq!(detail["scalars"][0]["value"], 0.4, "{detail}");
    part.assert_volume(1.9);
    let error = edit(
        &mut part,
        json!({ "scalars": [{ "index": 7, "value": "1" }] }),
    );
    assert!(error.unwrap_err().contains("scalar 7"));
    let error = edit(&mut part, json!({ "args": { "wrapToFace": "00ff" } }));
    assert!(error.unwrap_err().contains("wrapToFace"));
    part.assert_volume(1.9);
}

/// An L-shaped body, and a sketch with a line from one leg to the other one.
fn rib_part() -> (Fixture, u64) {
    let mut part = Fixture {
        doc: fixture().doc,
        eval: PartEvaluationService::new(),
    };
    let corner = [
        [0.0, 0.0],
        [4.0, 0.0],
        [4.0, 1.0],
        [1.0, 1.0],
        [1.0, 4.0],
        [0.0, 4.0],
    ];
    let side = plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let body = part
        .doc
        .add_sketch("Body", side, outline(100, &corner, true))
        .unwrap();
    part.add(
        "extrude",
        json!({ "sketchIndex": part.position(body.0), "distance": "20 mm" }),
    );
    let middle = plane([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
    let line = outline(200, &[[3.0, 1.0], [1.0, 3.0]], false);
    let line = part.doc.add_sketch("Web", middle, line).unwrap();
    (part, line.0)
}

/// The triangle between the line and the corner: 2 x 2 / 2 cm2, and a wall of 0.2 cm.
const WEB: f64 = 0.4;

#[test]
fn a_rib_fills_the_corner_below_its_line() {
    let (mut part, sketch) = rib_part();
    let body = part.volume();
    let line = selected([&format!("sketch:{sketch}/entity/220")]);
    part.panel(Kind::Rib, &[("profile", line), ("extend_profile", OFF)]);
    part.assert_volume(body + WEB);
    let edited = edit(&mut part, json!({ "args": { "thickness": "4 mm" } })).unwrap();
    assert_healthy(&edited);
    part.assert_volume(body + 2.0 * WEB);
    assert_eq!(edited["scalars"].as_array().unwrap().len(), 1, "{edited}");
}

#[test]
fn a_rib_to_the_body_needs_the_body_behind_its_full_line() {
    let (mut part, sketch) = rib_part();
    let line = selected([&format!("sketch:{sketch}/entity/220")]);
    // The other direction goes away from the corner, into free space.
    let away = [("profile", line), ("extend_profile", OFF), ("flip", ON)];
    part.assert_panel_refused(
        Kind::Rib,
        &away,
        "expected the body behind the full profile",
    );
}

#[test]
fn a_rib_refuses_what_it_cannot_make() {
    let (mut part, sketch) = rib_part();
    let base = json!({
        "sketchIndex": part.position(sketch), "profileIndex": 0, "thickness": "2 mm",
        "direction": "parallelToSketchPlane",
    });
    let cases = [
        ("thickness", json!("0 mm")),
        ("operation", json!("cut")),
        ("thickenSide", json!("left")),
        ("thicknessPlane", json!("middle")),
        ("direction", json!("up")),
        ("profileIndex", json!(5)),
        ("draft", json!("95 deg")),
    ];
    for (key, value) in cases {
        part.assert_refused("rib", &base, key, value);
    }
    let mut depth = base.clone();
    depth["depth"] = json!("5 mm");
    part.assert_refused("rib", &depth, "toNext", json!(true));
    // The kernel has no draft: the feature is not healthy, and the reason is in the reply.
    let mut draft = base;
    draft["draft"] = json!("3 deg");
    let reply = part.try_add("rib", draft).unwrap();
    assert_eq!(reply["healthy"], false);
    assert!(
        reply["reason"].as_str().unwrap().contains("draft 3"),
        "{reply}"
    );
}

#[test]
fn the_rib_panel_needs_a_line_that_is_not_construction() {
    let mut part = fixture();
    part.add_box();
    let sketch = part.doc.sketches().sketches()[0].id().0;
    for item in ["entity/9", "profile/0"] {
        let item = selected([&format!("sketch:{sketch}/{item}")]);
        part.assert_panel_refused(Kind::Rib, &[("profile", item)], "one line");
    }
}

#[test]
fn the_coil_panel_uses_only_the_sizes_of_its_method() {
    let mut part = fixture();
    let sketch = part.doc.sketches().sketches()[0].id().0;
    let axis = ("axis", selected([&format!("sketch:{sketch}/entity/9")]));
    let turn = [axis.clone(), ("revolutions", typed("1"))];
    part.panel(Kind::Coil, &turn);
    // The profile of 1 cm2 has its center 1.5 cm from the axis (Pappus).
    let volume = part.volume();
    assert!((volume - 3.0 * PI).abs() < 0.02 * PI, "{volume}");
    let edited = edit(&mut part, json!({ "args": { "revolutions": "2" } })).unwrap();
    assert_healthy(&edited);
    let volume = part.volume();
    assert!((volume - 6.0 * PI).abs() < 0.04 * PI, "{volume}");
    let height = json!({ "args": { "pitch": null, "height": "3 cm" } });
    assert_eq!(
        edit(&mut part, height).unwrap()["scalars"][1]["label"],
        "Height"
    );
    let error = edit(&mut part, json!({ "args": { "pitch": "15 mm" } })).unwrap_err();
    assert!(error.contains("exactly two"), "{error}");
    part.assert_panel_refused(Kind::Coil, &[], "axis");
}

#[test]
fn the_coil_panel_shows_each_input_of_a_coil() {
    let mut part = fixture();
    part.add(
        "coil",
        json!({
            "sketchIndex": 0, "profileIndex": 0, "axisRef": "entity/9", "pitch": "20 mm",
            "revolutions": "2", "taper": "2 deg", "handedness": "right", "flipDirection": true,
            "startFlatAngle": "45 deg", "endTransitionAngle": "30 deg",
        }),
    );
    part.assert_panel_shows_all_inputs();
    let mut spiral = fixture();
    spiral.add(
        "coil",
        json!({
            "sketchIndex": 0, "profileIndex": 0, "axisRef": "entity/9", "type": "spiral",
            "pitch": "20 mm", "revolutions": "2",
        }),
    );
    spiral.assert_panel_shows_all_inputs();
}

/// The areas and the smallest and largest corner of the surface bodies.
fn flat_area(part: &mut Fixture) -> f64 {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let bodies = evaluated.evaluation().ordered_bodies();
    let surfaces = bodies.filter(|body| body.is_surface());
    surfaces
        .map(|body| body.surface_area_mm2(scope, guid).unwrap() / 100.0)
        .sum()
}

#[test]
fn an_unwrap_of_a_plane_and_of_a_cylinder_keeps_the_area() {
    let mut part = fixture();
    part.add_box();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let args = json!({ "faceRef": side.trim_start_matches("face:") });
    part.add("unwrap", args);
    assert!(
        (flat_area(&mut part) - 2.0).abs() < 1e-9,
        "{}",
        flat_area(&mut part)
    );

    for (angle, full) in [("360 deg", 1.0), ("90 deg", 0.25)] {
        let mut part = fixture();
        part.add(
            "revolve",
            json!({
                "sketchIndex": 0, "profileIndex": 0, "axisRef": "entity/9", "angle": angle,
            }),
        );
        let face = cylinder_face(&mut part, 2.0);
        part.panel(
            Kind::Unwrap,
            &[
                ("face", selected([&face])),
                ("alignment", chosen("XZ")),
                ("auto_face_chain", OFF),
            ],
        );
        let area = flat_area(&mut part);
        assert!((area - 4.0 * PI * full).abs() < 1e-6, "{angle}: {area}");
        let feature = part.last().clone();
        let edited = edit(&mut part, json!({ "args": { "alignment": "yz" } })).unwrap();
        assert_healthy(&edited);
        assert_ne!(*part.last(), feature);
    }
}

/// The key of the face that has all of its area at this distance from the Y axis.
fn cylinder_face(part: &mut Fixture, radius: f64) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let body = evaluated.evaluation().ordered_bodies().next().unwrap();
    let keys = body.face_reference_keys(scope, guid).unwrap();
    let is_there = |key: &&Vec<u8>| {
        let face = body.native_face(scope, guid, key).unwrap();
        let face = BRepAdaptorSurface::with_face(&topods::face(face).unwrap(), false).unwrap();
        face.get_type().unwrap() == SurfaceType::Cylinder
            && face.cylinder().unwrap().radius() == radius
    };
    let key = keys.iter().find(is_there).unwrap();
    format!("face:{}", crate::kernel::body_queries::hex_key(key))
}

#[test]
fn an_unwrap_refuses_a_face_that_it_cannot_unfold() {
    let mut part = fixture();
    part.add(
        "revolve",
        json!({ "sketchIndex": 0, "profileIndex": 0, "axisRef": "entity/9" }),
    );
    // The end of the ring is planar, but its outline is two circles.
    let ring = part.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]);
    part.assert_panel_refused(
        Kind::Unwrap,
        &[("face", selected([&ring])), ("auto_face_chain", OFF)],
        "2 boundary loops",
    );
    let key = ring.trim_start_matches("face:").to_owned();
    let base = json!({ "faceRef": key });
    part.assert_refused("unwrap", &base, "alignment", json!("diagonal"));
    part.assert_refused("unwrap", &json!({}), "faceRef", json!("00ff"));
}

#[test]
fn an_unwrap_stays_the_same_in_a_file() {
    let mut part = fixture();
    part.add_box();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let args = json!({ "faceRef": side.trim_start_matches("face:"), "alignment": "flip" });
    part.add("unwrap", args);
    let saved = PartCodec::save_opd(&part.doc).unwrap();
    let mut loaded = Fixture {
        doc: PartCodec::load_opd(&saved).unwrap(),
        eval: PartEvaluationService::new(),
    };
    assert_eq!(loaded.last(), part.last());
    assert_eq!(flat_area(&mut loaded), flat_area(&mut part));
}

#[test]
fn an_unwrap_of_an_old_file_names_the_option_that_it_cannot_do() {
    let mut part = fixture();
    part.add_box();
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    part.add(
        "unwrap",
        json!({ "faceRef": side.trim_start_matches("face:") }),
    );
    let id = part.doc.features().features().last().unwrap().id();
    let PartFeatureDefinition::Unwrap(unwrap) = part.last().clone() else {
        panic!("{:?}", part.last());
    };
    let mut recipe = unwrap.recipe();
    recipe.seam_edges = vec![vec![1]];
    let unwrap = crate::feature::unwrap::UnwrapDefinition::from_recipe(&recipe).unwrap();
    let unwrap = PartFeatureDefinition::Unwrap(Box::new(unwrap));
    part.doc.replace_feature(id, unwrap).unwrap();
    let reason = health(&mut part, id);
    assert!(reason.contains("seam edges"), "{reason}");
    let error = edit(&mut part, json!({ "args": { "alignment": "yz" } })).unwrap_err();
    assert!(
        error.contains("a feature whose inputs are all in its panel"),
        "{error}"
    );
}

fn health(part: &mut Fixture, id: FeatureId) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    evaluated.feature_health_summary(id)
}

#[test]
fn a_flip_and_a_taper_come_back_from_the_panel() {
    let (mut part, sketch) = emboss_part();
    let profile = selected([&format!("sketch:{sketch}/profile/0")]);
    let values = [
        ("profile", profile),
        ("mode", chosen("EngraveFromFace")),
        ("taper", typed("5 deg")),
        ("depth", typed("3 mm")),
    ];
    part.panel(Kind::Emboss, &values);
    let into_the_air = [values[0].clone(), values[1].clone(), ("flip", ON)];
    let refused = part.try_panel(Kind::Emboss, &into_the_air);
    assert!(refused.is_err(), "a cut outside of the body: {refused:?}");
}
