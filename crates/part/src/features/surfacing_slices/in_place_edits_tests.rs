// SPDX-License-Identifier: GPL-2.0-only
//! An edit of one surface of a body keeps the other surfaces of that body (#4405).
use super::{
    attach::KIND_ATTACH,
    detach::KIND_DETACH,
    surface_repair::{KIND_EDIT_MESH, KIND_UNTRIM},
};
use crate::{
    eval::PartEvaluationService,
    feature::{
        FeatureEvaluationStatus, FeatureId,
        non_parametric_base::{
            BrepBodyModel, NonParametricBaseDefinition, NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
        surfacing_feature::SurfacingFeatureDefinition,
    },
    features::{
        PartFeatureKind as Kind,
        test_args_fixture::{Fixture, fixture, identity_in, selected, typed},
    },
    kernel::{NamedSolid, body_queries::hex_key},
    surfacing::{
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::{TrimKeepRegion, trim_surface_with_uv_loop},
    },
};
use serde_json::{Value, json};

/// The first X of each surface. All of them have a width of 6 cm and a gap to the next one.
const STARTS: [f64; 3] = [0.0, 6.5, 13.0];
const EDITED: usize = 1;

/// One face of the part: its body, its key, and the range in X of its edges.
#[derive(Clone, Debug, PartialEq)]
struct Face {
    made_by: FeatureId,
    body: String,
    key: String,
    /// In micrometres, so that two equal places compare as equal.
    range: [i64; 2],
}

fn patch(start: f64) -> NurbsSurfacePatch {
    let at = |step: usize| step as f64 * 2.0;
    let row = |u: usize| (0..4).map(|v| [start + at(u), at(v), 0.0]).collect();
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, (0..4).map(row).collect(), None).unwrap()
}

fn three_surfaces() -> BrepBodyModel {
    let mut body = patch(STARTS[0]).to_brep_body_model();
    for start in &STARTS[1..] {
        body.faces.extend(patch(*start).to_brep_body_model().faces);
    }
    body.lumps[0].shells[0].faces = vec![0, 1, 2];
    body
}

/// A part with one body that has three surfaces, and its faces from left to right.
fn part_with_three_surfaces() -> (Fixture, Vec<Face>) {
    part_with(three_surfaces())
}

fn part_with(body: BrepBodyModel) -> (Fixture, Vec<Face>) {
    let mut part = fixture();
    let surfaces = NonParametricBaseOutputType::Surface;
    let base = NonParametricBaseDefinition::new(body, surfaces).unwrap();
    let base = PartFeatureDefinition::NonParametricBase(Box::new(base));
    part.doc.append_feature("Imported", base).unwrap();
    let made = faces(&mut part);
    assert_eq!(made.len(), 3, "{made:?}");
    (part, made)
}

fn faces(part: &mut Fixture) -> Vec<Face> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let mut found = Vec::new();
    for ((made_by, _), solid) in evaluated.evaluation().ordered_body_slots() {
        let body = hex_key(solid.body_reference_key(scope, guid).unwrap());
        for key in solid.face_reference_keys(scope, guid).unwrap() {
            let key = hex_key(&key);
            let range = range_in_x(solid, (scope, guid), &key);
            let body = body.clone();
            found.push(Face {
                made_by,
                body,
                key,
                range,
            });
        }
    }
    found.sort_by_key(|face| face.range);
    found
}

fn range_in_x(
    solid: &NamedSolid,
    (scope, guid): (
        &crate::history::DocumentEditHistory,
        crate::identity::DocumentGuid,
    ),
    face: &str,
) -> [i64; 2] {
    let surface = solid.body_face_geometry(scope, guid, face, true).unwrap();
    let poles = surface.surface.bspline.expect("a NURBS face").poles;
    let micrometres = |x: f64| (x * 1e4).round() as i64;
    let places = poles.iter().map(|pole| micrometres(pole.x));
    [places.clone().min().unwrap(), places.max().unwrap()]
}

fn failures(part: &mut Fixture) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let health = evaluated.evaluation().health().iter();
    let failed = health.filter(|record| !format!("{:?}", record.status).contains("Healthy"));
    let failed = failed.filter(|record| record.status != FeatureEvaluationStatus::Suppressed);
    failed.map(|record| format!("{record:?}")).collect()
}

/// The surfaces that no edit selected are the same faces of the same body.
fn assert_kept(part: &mut Fixture, before: &[Face], edited: &[usize], label: &str) {
    assert_eq!(failures(part), "", "{label}");
    let after = faces(part);
    for (index, face) in before.iter().enumerate() {
        let is_kept = after.contains(face);
        let expected = !edited.contains(&index);
        assert_eq!(
            is_kept, expected,
            "{label}: surface {index} {face:?} in {after:?}"
        );
    }
}

/// A plane that divides the surface in the middle.
fn add_plane(part: &mut Fixture) -> String {
    let base = ("base_plane", selected(["origin/plane/yz"]));
    let made = part.panel(Kind::WorkPlaneOffset, &[base, ("distance", typed("10 cm"))]);
    format!("plane/{}", identity_in(&made))
}

/// Each in-place edit of the surface in the middle.
fn edits(part: &mut Fixture, faces: &[Face]) -> Vec<(&'static str, Value)> {
    let (plane, edge) = (add_plane(part), part.edge([12.5, 3.0, 0.0]));
    let key = &faces[EDITED].key;
    let moved = json!([{ "u": 1, "v": 1, "delta": [0.0, 0.0, 0.5] }]);
    vec![
        (
            "alignSurface",
            json!({ "masterFaceKey": faces[0].key, "slaveFaceKey": key,
                    "masterEdgeKey": "uMax", "slaveEdgeKey": "uMin", "continuity": "g1" }),
        ),
        (
            "rebuildSurface",
            json!({ "targetFaceKey": key, "degreeU": 4, "degreeV": 3,
                    "spansU": 1, "spansV": 1 }),
        ),
        (
            "fairSurface",
            json!({ "targetFaceKey": key, "smoothingFactor": "0.4", "iterations": 5 }),
        ),
        ("cvSculpt", json!({ "targetFaceKey": key, "deltas": moved })),
        (
            "deform",
            json!({ "targetBodyKey": key, "mode": "taper", "magnitude": "0.5",
                    "axis": [0.0, 1.0, 0.0] }),
        ),
        (
            "extend",
            json!({ "edgeRef": edge, "distance": "5 mm", "merge": true }),
        ),
        (KIND_DETACH, json!({ "surface": key })),
        (
            KIND_EDIT_MESH,
            json!({ "surface": key, "operation": "smooth" }),
        ),
        ("trim", json!({ "targetFaceKey": key, "toolRef": plane })),
    ]
}

#[test]
fn each_edit_of_one_surface_keeps_the_other_surfaces() {
    let (mut first, before) = part_with_three_surfaces();
    for (kind, args) in edits(&mut first, &before) {
        let mut part = first.clone_of();
        part.try_add(kind, args)
            .unwrap_or_else(|cause| panic!("{kind}: {cause}"));
        assert_kept(&mut part, &before, &[EDITED], kind);
        let edited = faces(&mut part);
        part.eval = PartEvaluationService::new();
        assert_eq!(faces(&mut part), edited, "{kind}: a complete recompute");
    }
}

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

fn sculpt(key: &str) -> Value {
    let moved = json!([{ "u": 1, "v": 1, "delta": [0.0, 0.0, 0.5] }]);
    json!({ "targetFaceKey": key, "deltas": moved })
}

/// A change of the first edit is a partial recompute, which must give what a complete one gives.
#[test]
fn edits_of_two_surfaces_stay_independent() {
    let (mut part, before) = part_with_three_surfaces();
    part.add("cvSculpt", sculpt(&before[0].key));
    let first = newest(&part);
    part.add("cvSculpt", sculpt(&before[2].key));
    assert_kept(&mut part, &before, &[0, 2], "two edits");
    assert_eq!(faces(&mut part).len(), 3);
    let edited = faces(&mut part);
    let definition = part.doc.features().get(first).unwrap().definition().clone();
    for suppressed in [true, false] {
        part.doc.set_suppressed(first, suppressed).unwrap();
        let expected: &[usize] = if suppressed { &[2] } else { &[0, 2] };
        assert_kept(&mut part, &before, expected, "the first edit changes");
        let partial = faces(&mut part);
        part.eval = PartEvaluationService::new();
        assert_eq!(faces(&mut part), partial, "suppressed {suppressed}");
    }
    assert_eq!(faces(&mut part), edited);
    part.doc.append_feature("Again", definition).unwrap();
    assert_kept(
        &mut part,
        &before,
        &[0, 2],
        "a source that names the first body",
    );
    assert_eq!(
        faces(&mut part).len(),
        3,
        "the second edit takes the place of the first"
    );
}

#[test]
fn an_untrim_changes_only_its_surface() {
    let (mut part, before) = part_with_three_surfaces();
    let plane = add_plane(&mut part);
    let trim = json!({ "targetFaceKey": before[EDITED].key, "toolRef": plane });
    part.add("trim", trim);
    let trimmed = faces(&mut part)[EDITED].key.clone();
    part.add(KIND_UNTRIM, json!({ "surface": trimmed, "stages": "all" }));
    assert_kept(&mut part, &before, &[EDITED], "untrim");
    assert_eq!(faces(&mut part).len(), 3);
}

#[test]
fn an_attach_of_two_surfaces_keeps_the_third_one() {
    let (mut part, before) = part_with_three_surfaces();
    let (first, second) = (&before[0].key, &before[1].key);
    let args = json!({ "surface": first, "secondSurface": second, "position": "1 cm" });
    part.add(KIND_ATTACH, args);
    assert_kept(&mut part, &before, &[0, 1], "attach");
    assert_eq!(faces(&mut part).len(), 2);
}

/// A tool that reads a surface beside the edited one must not get the edited shape.
#[test]
fn a_reader_of_another_surface_does_not_follow_the_edit() {
    let (mut part, before) = part_with_three_surfaces();
    let args = json!({ "surfaceKeys": [before[2].key], "distance": "1 mm" });
    part.add("surfaceOffset", args);
    let offset = part.last().clone();
    let expected = before[2].range;
    let mut part = part_with_three_surfaces().0;
    part.add("cvSculpt", sculpt(&before[EDITED].key));
    part.doc.append_feature("Offset", offset).unwrap();
    assert_kept(&mut part, &before, &[EDITED], "offset");
    let made = newest(&part);
    let found = faces(&mut part);
    let found = found.iter().find(|face| face.made_by == made).unwrap();
    assert_eq!(found.range, expected);
}

#[test]
fn a_surface_that_is_not_in_the_body_is_a_failure_and_nothing_goes_away() {
    let (mut part, before) = part_with_three_surfaces();
    part.add("cvSculpt", sculpt(&before[EDITED].key));
    let PartFeatureDefinition::Surfacing(made) = part.last() else {
        panic!("{:?}", part.last());
    };
    let recipe = serde_json::to_string(&made.recipe()).unwrap();
    let absent = before[EDITED]
        .key
        .replace("66616365010002", "66616365010009");
    assert_ne!(absent, before[EDITED].key);
    let recipe = recipe.replace(&before[EDITED].key, &absent);
    let recipe = serde_json::from_str(&recipe).unwrap();
    let changed = SurfacingFeatureDefinition::from_recipe(&recipe).unwrap();
    let id = newest(&part);
    let changed = PartFeatureDefinition::Surfacing(Box::new(changed));
    part.doc.replace_feature(id, changed).unwrap();
    let failed = failures(&mut part);
    assert!(failed.contains("expected one of the 3 faces"), "{failed}");
    assert_eq!(faces(&mut part), before);
}

/// The trims of an imported surface are in the body of all surfaces.
#[test]
fn a_trim_and_an_untrim_of_an_imported_trimmed_surface_keep_the_others() {
    let mut body = three_surfaces();
    let inside = [[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]];
    for (face, start) in body.faces.iter_mut().zip(STARTS) {
        let keep = TrimKeepRegion::KeepInside;
        let mut trimmed = trim_surface_with_uv_loop(&patch(start), &inside, keep).unwrap();
        *face = trimmed.faces.remove(0);
    }
    let (mut part, before) = part_with(body);
    let plane = add_plane(&mut part);
    let trim = json!({ "targetFaceKey": before[EDITED].key, "toolRef": plane });
    let untrim = json!({ "surface": before[EDITED].key, "stages": "all" });
    for (kind, args) in [("trim", trim), (KIND_UNTRIM, untrim)] {
        let mut part = part.clone_of();
        part.add(kind, args);
        assert_kept(&mut part, &before, &[EDITED], kind);
        assert_eq!(faces(&mut part).len(), 3, "{kind}");
    }
}

/// Without a merge the extension is a new body, and the surface and its body do not change.
#[test]
fn an_extension_without_a_merge_is_a_separate_surface() {
    for mode in ["linear", "extrapolate", "circular", "alongEdge"] {
        let (mut part, before) = part_with_three_surfaces();
        let edge = part.edge([12.5, 3.0, 0.0]);
        let args = json!({ "edgeRef": edge, "distance": "5 mm", "extendMode": mode });
        part.add("extend", args);
        assert_kept(&mut part, &before, &[], mode);
        assert_eq!(faces(&mut part).len(), before.len() + 1, "{mode}");
        assert_eq!(part.body_count(), 2, "{mode}");
    }
}
