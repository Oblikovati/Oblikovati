// SPDX-License-Identifier: GPL-2.0-only
//! Desktop owner end-to-end tests for wrapped cylindrical sketch authoring, drag, Boss (#4187), and Flipped Pocket (#4189).
use super::*;
use oblikovati_gui::{GuiExtrudeDirection, GuiExtrudePreview};
use oblikovati_martensite::{
    PrismResolution, PrismResolutionPolicy, inspect_named_cylinder_face_with_policy,
};
use oblikovati_model::{
    document_sketch::SketchPlacement, feature::work_plane::WorkPlaneOrigin,
    history::DocumentSketchCreation, sketch::Sketch2D,
};

fn wrapped_test_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-5,
        sew: 1e-4,
        angular: 1e-4,
        display_chordal: 1e-2,
        display_angular: 0.25,
        maximum_tolerance: 1e-3,
    })
}

#[test]
fn desktop_wrapped_cylinder_sketch_drag_boss_pocket_undo_redo_and_save_reopen() {
    let (desktop, _) = owner();
    let mut desktop = desktop
        .with_extrusion_policy(wrapped_test_policy())
        .unwrap();

    // 1. Create a part document with a named cylindrical body (R=10, H=20).
    desktop.create_part_document().unwrap();
    let doc = desktop.documents().workspace().active_document().unwrap();
    let base_sketch = desktop
        .files
        .commands(doc)
        .unwrap()
        .create_sketch(&DocumentSketchCreation {
            name: "BaseCircle".into(),
            placement: SketchPlacement::OriginPlane(WorkPlaneOrigin::XY),
            orientation: None,
            project_origin: false,
        })
        .unwrap();
    desktop
        .files
        .commands(doc)
        .unwrap()
        .run("Draw Circle", |snapshot, ids| {
            let center = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let circle = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let mut g = Sketch2D::default();
            g.add_point(center, [0.0, 0.0]).map_err(|e| e.to_string())?;
            g.add_circle(circle, center, 10.0)
                .map_err(|e| e.to_string())?;
            snapshot
                .sketches
                .replace_geometry(base_sketch, g)
                .map_err(|e| e.to_string())?;
            let solved = snapshot
                .sketches
                .solve_one(
                    base_sketch,
                    &snapshot.parameters,
                    Default::default(),
                    || false,
                )
                .map_err(|e| e.to_string())?;
            snapshot.sketches = solved.candidate;
            Ok::<_, String>(())
        })
        .unwrap();

    Client::new(desktop.document_host())
        .features()
        .add_feature(&oblikovati_api::wire::featureargs::Extrude {
            sketch_index: 0,
            profile_index: 0,
            distance: "200".into(),
            ..Default::default()
        })
        .unwrap();

    // Refresh part scene and locate the named cylindrical lateral face.
    let _ = desktop.take_scene().unwrap();
    let (cyl_face_hex, cyl_info, base_volume) = {
        let session = desktop.documents().workspace().session(doc).unwrap();
        let guid = desktop
            .documents()
            .workspace()
            .identity(doc)
            .unwrap()
            .internal_name;
        let eval = session
            .owned_part_slot(Some(wrapped_test_policy()))
            .expect("owned part slot")
            .current(session)
            .unwrap();
        let body = eval.ordered_bodies().next().expect("cylinder body");
        let base_vol =
            oblikovati_martensite::named_solid_part_properties(session.history(), guid, [body])
                .unwrap()
                .unwrap()
                .geometry
                .volume;
        let mut found = None;
        for key in body.face_reference_keys(session.history(), guid).unwrap() {
            if let Some(info) = inspect_named_cylinder_face_with_policy(
                body,
                session.history(),
                guid,
                &key,
                0.0,
                wrapped_test_policy(),
            )
            .unwrap()
            {
                found = Some((
                    oblikovati_model::feature::work_plane::WorkPlaneFaceReference::new(key)
                        .unwrap(),
                    info,
                ));
                break;
            }
        }
        let (face_ref, info) = found.expect("named cylindrical lateral face");
        (face_ref, info, base_vol)
    };

    // 2. Start a wrapped cylindrical sketch on the named lateral face.
    let wrapped_sketch = desktop
        .start_wrapped_cylinder_sketch_on_face(doc, cyl_face_hex, 0.0)
        .unwrap();
    let placed = desktop
        .documents()
        .workspace()
        .session(doc)
        .unwrap()
        .snapshot()
        .sketches
        .get(wrapped_sketch)
        .unwrap();
    assert!(placed.is_wrapped_cylinder());

    // Author a seam-crossing rectangle [-1.5, 1.5] x [5.0, 9.0] in developed coordinates.
    let corner0 = desktop
        .files
        .commands(doc)
        .unwrap()
        .run("Draw Wrapped Rect", |snapshot, ids| {
            let p0 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let p1 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let p2 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let p3 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let l0 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let l1 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let l2 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let l3 = ids.allocate_sketch_entity().map_err(|e| e.to_string())?;
            let mut g = Sketch2D::default();
            g.add_point(p0, [-1.5, 5.0]).map_err(|e| e.to_string())?;
            g.add_point(p1, [1.5, 5.0]).map_err(|e| e.to_string())?;
            g.add_point(p2, [1.5, 9.0]).map_err(|e| e.to_string())?;
            g.add_point(p3, [-1.5, 9.0]).map_err(|e| e.to_string())?;
            g.add_line(l0, [p0, p1]).map_err(|e| e.to_string())?;
            g.add_line(l1, [p1, p2]).map_err(|e| e.to_string())?;
            g.add_line(l2, [p2, p3]).map_err(|e| e.to_string())?;
            g.add_line(l3, [p3, p0]).map_err(|e| e.to_string())?;
            snapshot
                .sketches
                .replace_geometry(wrapped_sketch, g)
                .map_err(|e| e.to_string())?;
            let solved = snapshot
                .sketches
                .solve_one(
                    wrapped_sketch,
                    &snapshot.parameters,
                    Default::default(),
                    || false,
                )
                .map_err(|e| e.to_string())?;
            snapshot.sketches = solved.candidate;
            Ok::<_, String>(p0)
        })
        .unwrap();

    // 3. Drag corner0 across the seam via ray-to-cylinder developed drag, then undo.
    let (pt_drag, n_drag) = cyl_info.evaluate_developed(-0.5, 5.0);
    let drag_ray = [
        [
            pt_drag[0] + n_drag[0] * 5.0,
            pt_drag[1] + n_drag[1] * 5.0,
            pt_drag[2],
        ],
        [-n_drag[0], -n_drag[1], 0.0],
    ];
    let dragged = desktop
        .drag_wrapped_sketch_point_on_ray(doc, wrapped_sketch, corner0, drag_ray, Some(-1.5))
        .unwrap();
    assert!((dragged[0] - (-0.5)).abs() < 1e-5 && (dragged[1] - 5.0).abs() < 1e-5);
    desktop.files.commands(doc).unwrap().undo().unwrap();
    let undone_pos = desktop
        .documents()
        .workspace()
        .session(doc)
        .unwrap()
        .snapshot()
        .sketches
        .get(wrapped_sketch)
        .unwrap()
        .geometry()
        .point(corner0)
        .unwrap()
        .position;
    assert!((undone_pos[0] - (-1.5)).abs() < 1e-6);

    // Verify viewport sketch display carries wrapped_cylinder support.
    let sketch_update = desktop
        .take_sketch_scene()
        .unwrap()
        .expect("sketch scene update");
    let wrapped_display = sketch_update
        .sketches
        .iter()
        .find(|item| item.sketch == wrapped_sketch)
        .expect("wrapped sketch display packet");
    assert!(wrapped_display.wrapped_cylinder.is_some());

    // 4. Preview & commit outward Boss (#4187).
    let boss_preview = GuiExtrudePreview {
        generation: None,
        document: doc,
        sketch: wrapped_sketch,
        profile: 0,
        additional_profiles: Vec::new(),
        distance: "20".into(),
        direction: GuiExtrudeDirection::Positive,
        second_distance: None,
        taper: None,
        operation: None,
        target_body: None,
        reference_extent: None,
        flip_side_to_cut: false,
    };
    assert!(desktop.set_extrusion_preview(&boss_preview).unwrap());
    let scene_with_boss_preview = desktop.take_scene().unwrap().unwrap();
    assert!(!scene_with_boss_preview.scene.triangles.is_empty());

    Client::new(desktop.document_host())
        .features()
        .add_feature(&oblikovati_api::wire::featureargs::Extrude {
            sketch_index: 1,
            profile_index: 0,
            distance: "20".into(),
            ..Default::default()
        })
        .unwrap();
    let _ = desktop.take_scene().unwrap();
    let boss_volume = current_part_volume(&desktop, doc);
    let expected_boss_delta = 12.0 * (12.0_f64.powi(2) - 10.0_f64.powi(2)) / (2.0 * 10.0);
    assert!(
        ((boss_volume - base_volume) - expected_boss_delta).abs() < 0.05,
        "desktop boss volume delta {} vs {}",
        boss_volume - base_volume,
        expected_boss_delta
    );

    // 5. Undo Boss -> Preview & commit Flipped inward Pocket (#4189).
    desktop.files.commands(doc).unwrap().undo().unwrap();
    let _ = desktop.take_scene().unwrap();
    assert!((current_part_volume(&desktop, doc) - base_volume).abs() < 1e-2);

    let pocket_preview = GuiExtrudePreview {
        generation: None,
        document: doc,
        sketch: wrapped_sketch,
        profile: 0,
        additional_profiles: Vec::new(),
        distance: "15".into(),
        direction: GuiExtrudeDirection::Negative,
        second_distance: None,
        taper: None,
        operation: None,
        target_body: None,
        reference_extent: None,
        flip_side_to_cut: false,
    };
    assert!(desktop.set_extrusion_preview(&pocket_preview).unwrap());

    // Invalid cut (depth 120mm = 12cm > radius 10cm) must be refused before publishing.
    let gen_before_bad = desktop
        .documents()
        .workspace()
        .session(doc)
        .unwrap()
        .generation();
    assert!(
        Client::new(desktop.document_host())
            .features()
            .add_feature(&oblikovati_api::wire::featureargs::Extrude {
                sketch_index: 1,
                profile_index: 0,
                distance: "120".into(),
                direction: "negative".into(),
                ..Default::default()
            })
            .is_err()
    );
    assert_eq!(
        desktop
            .documents()
            .workspace()
            .session(doc)
            .unwrap()
            .generation(),
        gen_before_bad,
        "refused invalid cut must not advance document generation"
    );

    // Valid Flipped Pocket commits cleanly.
    Client::new(desktop.document_host())
        .features()
        .add_feature(&oblikovati_api::wire::featureargs::Extrude {
            sketch_index: 1,
            profile_index: 0,
            distance: "15".into(),
            direction: "negative".into(),
            ..Default::default()
        })
        .unwrap();
    let _ = desktop.take_scene().unwrap();
    let pocket_volume = current_part_volume(&desktop, doc);
    let expected_pocket_delta = -12.0 * (10.0_f64.powi(2) - 8.5_f64.powi(2)) / (2.0 * 10.0);
    assert!(
        ((pocket_volume - base_volume) - expected_pocket_delta).abs() < 0.05,
        "desktop pocket volume delta {} vs {}",
        pocket_volume - base_volume,
        expected_pocket_delta
    );

    // 6. Save and reopen -> verify replay produces identical pocket volume.
    let path = std::env::temp_dir().join("wrapped_cylinder_test.opd");
    desktop
        .files
        .save_as(doc, &path, &desktop.version, &mut desktop.guids)
        .unwrap();
    let reopened = Client::new(desktop.document_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .unwrap()
        .id;
    let _ = desktop.take_scene().unwrap();
    let reopened_volume = current_part_volume(&desktop, reopened);
    assert!(
        (reopened_volume - pocket_volume).abs() < 1e-2,
        "reopened pocket volume {reopened_volume} vs {pocket_volume}"
    );
}

fn current_part_volume(desktop: &TestOwner, doc: u64) -> f64 {
    let session = desktop.documents().workspace().session(doc).unwrap();
    let guid = desktop
        .documents()
        .workspace()
        .identity(doc)
        .unwrap()
        .internal_name;
    let eval = session
        .owned_part_slot(Some(wrapped_test_policy()))
        .expect("owned part slot")
        .current(session)
        .unwrap();
    let body = eval.ordered_bodies().next().expect("active solid body");
    oblikovati_martensite::named_solid_part_properties(session.history(), guid, [body])
        .unwrap()
        .unwrap()
        .geometry
        .volume
}
