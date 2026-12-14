// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::wire::{AssignAppearanceArgs, BodyTopology};
use std::collections::BTreeSet;

fn cube_topology(owner: &mut TestOwner, size: f64) -> BodyTopology {
    let response = Client::new(owner.document_host())
        .model()
        .reference_keys()
        .unwrap();
    let [body] = response.bodies.unwrap().try_into().unwrap();
    let body: BodyTopology = body;
    let groups = [
        body.faces.as_ref().unwrap(),
        body.edges.as_ref().unwrap(),
        body.vertices.as_ref().unwrap(),
    ];
    assert_eq!(groups.map(Vec::len), [6, 12, 8]);
    let mut keys = BTreeSet::new();
    for (index, group) in groups.into_iter().enumerate() {
        for entity in group {
            assert!(keys.insert(entity.key.clone()));
            assert_eq!(entity.kind, if index == 0 { "plane" } else { "" });
            let point = entity.point.as_ref().unwrap();
            assert_eq!(point.len(), 3);
            assert!(
                point
                    .iter()
                    .all(|value| *value >= -1e-8 && *value <= size + 1e-8)
            );
            let boundaries = point
                .iter()
                .filter(|value| value.abs() < 1e-8 || (**value - size).abs() < 1e-8)
                .count();
            assert_eq!(
                boundaries,
                index + 1,
                "unexpected representative point {point:?}"
            );
        }
    }
    body
}
fn keys(body: &BodyTopology) -> BTreeSet<String> {
    body.faces
        .iter()
        .chain(&body.edges)
        .chain(&body.vertices)
        .flatten()
        .map(|entity| entity.key.clone())
        .collect()
}
#[test]
fn typed_topology_keys_survive_edit_undo_redo_and_reopen() {
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let document = open_sketch(&mut owner);
    Client::new(owner.document_host())
        .features()
        .add_feature(&request())
        .unwrap();
    let initial = cube_topology(&mut owner, 1.);
    let expected = keys(&initial);
    set_size(&mut owner, "20 mm");
    assert_eq!(keys(&cube_topology(&mut owner, 2.)), expected);
    Client::new(owner.document_host())
        .transactions()
        .undo()
        .unwrap();
    assert_eq!(keys(&cube_topology(&mut owner, 1.)), expected);
    Client::new(owner.document_host())
        .transactions()
        .redo()
        .unwrap();
    assert_eq!(keys(&cube_topology(&mut owner, 2.)), expected);
    let face = &initial.faces.as_ref().unwrap()[0].key;
    Client::new(owner.document_host())
        .appearances()
        .assign(&AssignAppearanceArgs {
            scope: "face".into(),
            key: face.clone(),
            appearance_id: "default".into(),
        })
        .unwrap();
    let path = document_fixture_path!("/memory/topology-cube.opd");
    Client::new(owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document,
            new_full_document_name: path.into(),
        })
        .unwrap();
    Client::new(owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: document,
            force: true,
        })
        .unwrap();
    Client::new(owner.document_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(keys(&cube_topology(&mut owner, 2.)), expected);
    Client::new(owner.document_host())
        .appearances()
        .assign(&AssignAppearanceArgs {
            scope: "face".into(),
            key: face.clone(),
            appearance_id: "default".into(),
        })
        .unwrap();
}

#[test]
fn boss_crossing_cylinder_seam_publishes_expected_volume_and_replays_both_split_edges() {
    use oblikovati_model::{
        document_sketch::DocumentSketchId,
        feature::{FeatureId, work_plane::WorkPlaneOrigin},
        identity::{DerivedReferenceName, ReferenceEnvelope, SemanticReferenceName},
        sketch::{Sketch2D, SketchEntityId},
    };
    fn has_ordinal_fallback(key: &[u8]) -> bool {
        if let Ok(semantic) = SemanticReferenceName::decode(key) {
            return format!("{semantic:?}").contains("\"ordinal\"");
        }
        if let Ok(derived) = DerivedReferenceName::decode(key) {
            return derived.parents().iter().any(|p| has_ordinal_fallback(p));
        }
        false
    }

    let mut snapshot = crate::scene_fixture::selected_prism_document();
    snapshot.work_geometry = Default::default();
    snapshot.sketches = Default::default();
    let mut circle_sketch = Sketch2D::default();
    circle_sketch
        .add_point(SketchEntityId(1), [0.0, 0.0])
        .unwrap();
    circle_sketch
        .add_circle(SketchEntityId(2), SketchEntityId(1), 2.0)
        .unwrap();
    snapshot
        .sketches
        .add_on_origin_plane(
            DocumentSketchId(1),
            "CylinderSketch",
            WorkPlaneOrigin::XY,
            circle_sketch,
        )
        .unwrap();
    let mut boss_sketch = Sketch2D::default();
    for (id, pt) in [
        (11, [-0.5, 1.5]),
        (12, [0.5, 1.5]),
        (13, [0.5, 2.5]),
        (14, [-0.5, 2.5]),
    ] {
        boss_sketch.add_point(SketchEntityId(id), pt).unwrap();
    }
    for (id, a, b) in [(15, 11, 12), (16, 12, 13), (17, 13, 14), (18, 14, 11)] {
        boss_sketch
            .add_line(SketchEntityId(id), [SketchEntityId(a), SketchEntityId(b)])
            .unwrap();
    }
    snapshot
        .sketches
        .add_on_origin_plane(
            DocumentSketchId(2),
            "BossSketch",
            WorkPlaneOrigin::YZ,
            boss_sketch,
        )
        .unwrap();
    crate::scene_fixture::solve_selected_sketches(&mut snapshot);
    let bytes = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n")
        .unwrap()
        .with_parameters(&snapshot.parameters, Default::default())
        .unwrap()
        .with_sketches(&snapshot.sketches, 2, 100)
        .unwrap()
        .with_work_geometry(&snapshot.work_geometry, 0)
        .unwrap()
        .encode()
        .unwrap();

    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let input_path = document_fixture_path!("/memory/seam-boss-input.opd");
    owner
        .documents()
        .files()
        .saved
        .borrow_mut()
        .insert(std::path::PathBuf::from(input_path), bytes);
    let document = Client::new(owner.document_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: input_path.into(),
            ..Default::default()
        })
        .unwrap()
        .id;

    let mut cyl_req = request();
    cyl_req.sketch_index = 0;
    cyl_req.distance = "40 mm".into();
    Client::new(owner.document_host())
        .features()
        .add_feature(&cyl_req)
        .unwrap();

    let mut boss_req = request();
    boss_req.sketch_index = 1;
    boss_req.distance = "30 mm".into();
    boss_req.operation = "join".into();
    Client::new(owner.document_host())
        .features()
        .add_feature(&boss_req)
        .unwrap();
    owner.take_scene().unwrap().unwrap();

    let cyl_vol = std::f64::consts::PI * 4.0 * 4.0;
    let overlap_area = 0.5 * (3.75_f64).sqrt() + 4.0 * (0.25_f64).asin();
    let expected_mm3 = (cyl_vol + (3.0 - overlap_area)) * 1000.0;
    let mass = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!(
        (mass.volume_mm3 - expected_mm3).abs() < 0.1,
        "expected {expected_mm3:.4} mm^3, got {:.4} mm^3",
        mass.volume_mm3
    );

    let split_children = {
        let workspace = owner.documents().workspace();
        let session = workspace.session(document).unwrap();
        let guid = workspace.identity(document).unwrap().internal_name;
        let evaluated = owner.part_scenes.current(session).unwrap();
        let oblikovati_martensite::NamedSolid::Derived(joined) =
            evaluated.body(FeatureId(2)).unwrap()
        else {
            panic!("expected derived solid for seam-crossing boss");
        };
        let split = joined
            .split_keys()
            .iter()
            .find(|(parent, children)| {
                ReferenceEnvelope::decode(parent)
                    .map(|env| env.kind == 2)
                    .unwrap_or(false)
                    && children.len() == 2
            })
            .expect("expected cylinder seam edge split into 2 edges");
        for child in split.1 {
            assert!(joined.contains(session.history(), guid, child, 2).unwrap());
            assert!(
                !has_ordinal_fallback(child),
                "split edge must derive from exact topology"
            );
        }
        split.1.clone()
    };

    // Save, close, and reopen to verify full replay resolves both split edges.
    let saved_path = document_fixture_path!("/memory/seam-boss-saved.opd");
    Client::new(owner.document_host())
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document,
            new_full_document_name: saved_path.into(),
        })
        .unwrap();
    Client::new(owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: document,
            force: true,
        })
        .unwrap();
    let reopened = Client::new(owner.document_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: saved_path.into(),
            ..Default::default()
        })
        .unwrap()
        .id;
    let reopened_mass = Client::new(owner.document_host())
        .analysis()
        .mass_properties(&Default::default())
        .unwrap();
    assert!((reopened_mass.volume_mm3 - expected_mm3).abs() < 0.1);
    let workspace = owner.documents().workspace();
    let session = workspace.session(reopened).unwrap();
    let guid = workspace.identity(reopened).unwrap().internal_name;
    let evaluated = owner.part_scenes.current(session).unwrap();
    let oblikovati_martensite::NamedSolid::Derived(joined) = evaluated.body(FeatureId(2)).unwrap()
    else {
        panic!("expected derived solid on replay");
    };
    for child in &split_children {
        assert!(joined.contains(session.history(), guid, child, 2).unwrap());
    }
}

fn add_overlap_rect_sketch(owner: &mut TestOwner, document: u64) {
    owner
        .files
        .commands(document)
        .unwrap()
        .run("Replace overlapping rectangles", |snapshot, ids| {
            let mut geom = oblikovati_model::sketch::Sketch2D::default();
            let rects = [(0.0, 0.0, 4.0, 4.0), (2.0, 2.0, 6.0, 6.0)];
            for (x0, y0, x1, y1) in rects {
                let coords = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
                let mut corners = Vec::with_capacity(4);
                for pos in coords {
                    let id = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                    geom.add_point(id, pos).map_err(|e| e.to_string())?;
                    corners.push(id);
                }
                for i in 0..4 {
                    let line = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
                    geom.add_line(line, [corners[i], corners[(i + 1) % 4]])
                        .map_err(|e| e.to_string())?;
                }
            }
            snapshot
                .sketches
                .replace_geometry(crate::scene_fixture::SKETCH, geom)
                .map_err(|e| e.to_string())
        })
        .unwrap();
}

#[test]
fn overlapping_rectangles_3_profile_extrude_viewport_face_selection_4364() {
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let document = open_sketch(&mut owner);
    add_overlap_rect_sketch(&mut owner, document);
    let generation = owner
        .documents()
        .workspace()
        .session(document)
        .unwrap()
        .generation();
    let draft = oblikovati_gui::GuiExtrudePreview {
        generation: Some(generation),
        document,
        sketch: crate::scene_fixture::SKETCH,
        profile: 0,
        additional_profiles: vec![1, 2],
        distance: "10 mm".into(),
        second_distance: None,
        operation: None,
        target_body: None,
        reference_extent: None,
        flip_side_to_cut: false,
        taper: None,
        direction: Default::default(),
    };
    assert!(owner.extrusion_preview_from_gui(Some(&draft)).unwrap());
    assert!(owner.commit_extrusion_draft(&draft, None, false).unwrap());
    let scene = owner.take_scene().unwrap().unwrap();
    assert_eq!(scene.status.visible_bodies, 3);
    assert!(scene.status.scene_errors.is_empty());

    let bodies = Client::new(owner.document_host())
        .model()
        .reference_keys()
        .unwrap()
        .bodies
        .unwrap();
    assert_eq!(bodies.len(), 3, "expected 3 solid bodies from 3 profiles");

    // Click interior points on the top face (z = 1.0 cm) of EVERY resulting solid body:
    // lower-left L (1, 1), overlap square (3, 3), and upper-right L (5, 5).
    let mut picked_face_keys = BTreeSet::new();
    for (body_idx, [x, y]) in [[1.0, 1.0], [3.0, 3.0], [5.0, 5.0]].into_iter().enumerate() {
        let ray = [[x, y, 10.0], [0.0, 0.0, -1.0]];
        assert!(
            owner.click_model(document, ray).unwrap(),
            "body {body_idx}: expected viewport face click to succeed"
        );
        let chosen = owner
            .chosen_model_face(document)
            .unwrap_or_else(|| panic!("body {body_idx}: expected a chosen model face"));
        assert!(
            picked_face_keys.insert(chosen.key.clone()),
            "body {body_idx}: expected a distinct top face reference key"
        );
        let state = owner.gui_command_state().unwrap_or_else(|err| {
            panic!("body {body_idx}: gui_command_state failed after top-face click: {err}")
        });
        assert!(state.model_face_chosen, "body {body_idx}: face chosen");
        assert!(
            state.look_at_available,
            "body {body_idx}: look-at available"
        );
        assert!(
            owner.look_at_plane().unwrap().is_some(),
            "body {body_idx}: look_at_plane must resolve"
        );
        assert!(
            owner.orientation_pivot().unwrap().is_some(),
            "body {body_idx}: orientation_pivot must resolve"
        );
        let refreshed = owner.take_scene().unwrap().unwrap();
        assert!(
            refreshed.status.scene_errors.is_empty(),
            "body {body_idx}: unexpected scene errors {:?}",
            refreshed.status.scene_errors
        );
    }
    assert_eq!(picked_face_keys.len(), 3);
}
