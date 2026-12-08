// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn closing_the_document_clears_its_preview_from_the_scene() {
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let document = open_sketch(&mut owner);
    let preview = oblikovati_gui::GuiExtrudePreview {
        generation: None,
        document,
        sketch: crate::scene_fixture::SKETCH,
        profile: 0,
        additional_profiles: Vec::new(),
        distance: "width".into(),
        second_distance: None,
        operation: None,
        target_body: None,
        reference_extent: None,
        flip_side_to_cut: false,
        taper: None,
        direction: Default::default(),
    };
    owner.extrusion_preview_from_gui(Some(&preview)).unwrap();
    assert!(
        !owner
            .take_scene()
            .unwrap()
            .unwrap()
            .scene
            .triangles
            .is_empty()
    );
    Client::new(owner.document_host())
        .documents()
        .close(&CloseDocumentArgs {
            id: document,
            force: true,
        })
        .unwrap();
    assert!(
        owner
            .take_scene()
            .unwrap()
            .unwrap()
            .scene
            .triangles
            .is_empty()
    );
}

#[test]
fn extrude_hover_and_pick_resolve_other_visible_sketches() {
    use oblikovati_gui::GuiExtrudeProfilePick;
    use oblikovati_model::document_sketch::DocumentSketchId;
    use oblikovati_model::sketch::{Sketch2D, SketchEntityId, SketchPlane};
    let (owner, _) = owner();
    let mut owner = owner.with_extrusion_resolution(resolution()).unwrap();
    let mut snapshot = crate::scene_fixture::selected_prism_document();
    snapshot.work_geometry = Default::default();
    let mut rect2 = Sketch2D::default();
    let pts = [[4., 0.], [6., 0.], [6., 2.], [4., 2.]];
    let pt_ids: Vec<_> = pts
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let id = SketchEntityId(200 + i as u64);
            rect2.add_point(id, p).unwrap();
            id
        })
        .collect();
    for i in 0..4 {
        rect2
            .add_line(
                SketchEntityId(210 + i as u64),
                [pt_ids[i], pt_ids[(i + 1) % 4]],
            )
            .unwrap();
    }
    let sketch2 = DocumentSketchId(2);
    snapshot
        .sketches
        .add(sketch2, "Sketch2", SketchPlane::xy(), rect2)
        .unwrap();
    let bytes = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n")
        .unwrap()
        .with_parameters(&snapshot.parameters, Default::default())
        .unwrap()
        .with_sketches(&snapshot.sketches, 2, 220)
        .unwrap()
        .with_work_geometry(&snapshot.work_geometry, 0)
        .unwrap()
        .encode()
        .unwrap();
    let path = std::env::temp_dir().join("head-extrusion-two-sketches.opd");
    owner
        .documents()
        .files()
        .saved
        .borrow_mut()
        .insert(path.clone(), bytes);
    let document = Client::new(owner.document_host())
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_str().unwrap().into(),
            ..Default::default()
        })
        .unwrap()
        .id;
    let generation = owner
        .files
        .workspace()
        .session(document)
        .unwrap()
        .generation();
    let pick = GuiExtrudeProfilePick {
        request: 1,
        document,
        generation,
        sketch: crate::scene_fixture::SKETCH,
    };
    let ray_over_sketch2 = [[5., 1., 10.], [0., 0., -1.]];
    owner
        .hover_extrude_profile(pick, ray_over_sketch2, [500, 300], 0.05)
        .unwrap();
    let hover = owner
        .gui_extrude_profile_hover(document, generation)
        .expect("hover prehighlight on Sketch2");
    assert_eq!(hover.sketch, sketch2);
    assert_eq!(hover.regions, vec![0]);

    assert!(
        owner
            .select_extrude_profile(pick, ray_over_sketch2, 0.05, false)
            .unwrap()
    );
    let state = owner.gui_command_state().unwrap();
    let hit = state
        .extrude_profile_pick
        .expect("profile pick hit on Sketch2");
    assert_eq!(hit.pick.sketch, sketch2);
    assert_eq!(hit.regions, vec![0]);
}
