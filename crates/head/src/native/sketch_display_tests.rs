// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::HeadWork;
use oblikovati_api::{client::Client, wire::AddSketchEntityArgs};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
};
#[test]
fn native_display_failure_names_the_sketch_and_entity_and_clears_with_source() {
    let mut window = NativeHeadWindow::open().unwrap();
    window.submit_sketch_scene(failure_update()).unwrap();
    verify_failure_feedback(&mut window);
    window
        .submit_sketch_scene(crate::HeadSketchSceneUpdate {
            source: None,
            sketches: vec![],
            plane_declines: vec![],
            block_declines: vec![],
        })
        .unwrap();
    assert_eq!(window.view.native_title().unwrap(), "Oblikovati");
    assert!(window.sketch_display_declines().unwrap().is_empty());
    window.finish().unwrap();
}

fn failure_update() -> crate::HeadSketchSceneUpdate {
    let mut geometry = Sketch2D::default();
    geometry.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    geometry
        .add_line(SketchEntityId(2), [SketchEntityId(1); 2])
        .unwrap();
    let packet = oblikovati_viewport::ViewportSketchDisplay {
        text_declines: Vec::new(),
        working_scale: 1.,
        sketch: DocumentSketchId(4),
        plane: SketchPlane::xy(),
        geometry,
        blocks: vec![],
        curvature: Vec::new(),
        line_color: None,
        entity_states: Default::default(),
        wrapped_cylinder: None,
    };
    crate::HeadSketchSceneUpdate {
        source: Some((1, 2)),
        sketches: vec![packet],
        plane_declines: vec![(DocumentSketchId(9), "missing plane 99".into())],
        block_declines: vec![(
            DocumentSketchId(4),
            "block instance 99 has missing definition Rib".into(),
        )],
    }
}

fn verify_failure_feedback(window: &mut NativeHeadWindow) {
    assert_eq!(window.sketch_scene_status().unwrap().source, Some((1, 2)));
    assert_eq!(window.sketch_display_declines().unwrap().len(), 1);
    window.present().unwrap();
    let title = window.view.native_title().unwrap();
    assert!(
        title.contains("3 sketch display failures")
            && title.contains("sketch 4, entity 2")
            && title.contains("missing plane 99")
            && title.contains("block instance 99"),
        "{title}"
    );
}

#[test]
fn typed_spline_and_offset_creation_reaches_native_window_pixels() {
    let directory = tempfile::tempdir().unwrap();
    let mut window = NativeHeadWindow::open().unwrap();
    let mut owner = native_owner(window.wake.clone()).unwrap();
    super::scene_tests::open_native_part(&mut owner, &directory.path().join("spline.opd"));
    let baseline = super::scene_tests::publish_native_scene(&mut owner, &mut window);
    let fit = add_fit_spline(&mut owner);
    add_offset_spline(&mut owner, fit);
    let changed = super::scene_tests::publish_native_scene(&mut owner, &mut window);
    assert!(window.sketch_display_declines().unwrap().is_empty());
    assert_ne!(changed.rgba, baseline.rgba);
    owner.finish().unwrap();
    window.finish().unwrap();
}

#[test]
fn block_definition_reaches_the_native_window_as_placed_geometry() {
    use oblikovati_api::wire::AddSketchBlockArgs;
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("block.opd");
    let mut window = NativeHeadWindow::open().unwrap();
    let mut owner = native_owner(window.wake.clone()).unwrap();
    let document = super::scene_tests::open_native_part(&mut owner, &path);
    let before = super::scene_tests::publish_native_scene(&mut owner, &mut window);
    owner
        .document_commands(document)
        .run("Capture definition", |snapshot, _| -> Result<(), String> {
            let sketch = DocumentSketchId(1);
            let line = snapshot
                .sketches
                .get(sketch)
                .map_err(|e| e.to_string())?
                .geometry()
                .lines()[0]
                .id;
            snapshot
                .sketches
                .capture_block_definition("Rib", sketch, &[line])
                .map_err(|e| e.to_string())?;
            Ok(())
        })
        .unwrap();
    Client::new(owner.document_host())
        .sketch()
        .add_block_instance(&AddSketchBlockArgs {
            definition: "Rib".into(),
            position: Some(vec![-2., -3.]),
            ..Default::default()
        })
        .unwrap();
    let after = super::scene_tests::publish_native_scene(&mut owner, &mut window);
    let scene = window.sketch_scene_status().unwrap();
    assert_eq!(scene.sketches[0].blocks.len(), 1);
    assert!(scene.block_declines.is_empty());
    assert!(window.sketch_display_declines().unwrap().is_empty());
    assert!(
        before.rgba != after.rgba,
        "expected placed block pixels outside the solid"
    );
    verify_block_history(
        &mut owner,
        &mut window,
        document,
        &path,
        &before.rgba,
        &after.rgba,
    );
    owner.finish().unwrap();
    window.finish().unwrap();
}

fn verify_block_history(
    owner: &mut NativeDesktopOwner,
    window: &mut NativeHeadWindow,
    document: u64,
    path: &std::path::Path,
    before: &[u8],
    after: &[u8],
) {
    use oblikovati_api::wire::{CloseDocumentArgs, OpenDocumentArgs, SaveDocumentArgs};
    Client::new(owner.document_host())
        .transactions()
        .undo()
        .unwrap();
    assert!(super::scene_tests::publish_native_scene(owner, window).rgba == before);
    Client::new(owner.document_host())
        .transactions()
        .redo()
        .unwrap();
    assert!(super::scene_tests::publish_native_scene(owner, window).rgba == after);
    let client = Client::new(owner.document_host());
    client
        .documents()
        .save(&SaveDocumentArgs { document })
        .unwrap();
    client
        .documents()
        .close(&CloseDocumentArgs {
            id: document,
            ..Default::default()
        })
        .unwrap();
    client
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_str().unwrap().into(),
            ..Default::default()
        })
        .unwrap();
    assert!(super::scene_tests::publish_native_scene(owner, window).rgba == after);
}

fn add_fit_spline(owner: &mut NativeDesktopOwner) -> u64 {
    let points = [[0., 0.], [0.2, 1.], [2., 1.5], [3., -0.5], [1., -2.]];
    Client::new(owner.document_host())
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            kind: "spline".into(),
            points: Some(points.iter().map(|point| Some(point.to_vec())).collect()),
            construction: true,
            ..Default::default()
        })
        .unwrap()
        .entity_id
}

fn add_offset_spline(owner: &mut NativeDesktopOwner, parent: u64) {
    Client::new(owner.document_host())
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            kind: "offsetSpline".into(),
            entity_refs: Some(vec![parent]),
            radius: "-5 mm".into(),
            construction: true,
            ..Default::default()
        })
        .unwrap();
}

fn small_line_sketch_update(source: (u64, u64)) -> crate::HeadSketchSceneUpdate {
    let mut geometry = Sketch2D::default();
    geometry.add_point(SketchEntityId(1), [0., 0.]).unwrap();
    geometry.add_point(SketchEntityId(2), [2., 0.]).unwrap();
    geometry
        .add_line(SketchEntityId(3), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    let packet = oblikovati_viewport::ViewportSketchDisplay {
        text_declines: Vec::new(),
        working_scale: 1.,
        sketch: DocumentSketchId(1),
        plane: SketchPlane::xy(),
        geometry,
        blocks: vec![],
        curvature: Vec::new(),
        line_color: None,
        entity_states: Default::default(),
        wrapped_cylinder: None,
    };
    crate::HeadSketchSceneUpdate {
        source: Some(source),
        sketches: vec![packet],
        plane_declines: vec![],
        block_declines: vec![],
    }
}

fn model_scene_at_z(z: f32) -> crate::HeadSceneUpdate {
    crate::HeadSceneUpdate {
        scene: oblikovati_viewport::ViewportScene {
            background: [0.1, 0.1, 0.1],
            triangles: vec![oblikovati_viewport::ViewportTriangle {
                face_index: None,
                positions: [[0., 0., z], [2., 0., z], [0., 2., z]],
                normals: None,
                color: [0.8, 0.8, 0.8, 1.],
            }],
        },
        status: crate::HeadSceneStatus {
            source: None,
            cached_assembly: false,
            visible_bodies: 1,
            health: vec![],
            presentation_declines: vec![],
            scene_errors: vec![],
        },
    }
}

#[test]
fn sketch_depth_bounds_do_not_retain_stale_solid_or_datum_bounds() {
    let mut window = NativeHeadWindow::open().unwrap();
    window.submit_model_scene(model_scene_at_z(-150.)).unwrap();
    let far_plane = oblikovati_viewport::ViewportDatumPlane {
        corners: [
            [-5., -5., -160.],
            [5., -5., -160.],
            [5., 5., -160.],
            [-5., 5., -160.],
        ],
        fill: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 0.4,
        },
        border: oblikovati_model::theme::Rgba {
            r: 1.,
            g: 0.5,
            b: 0.,
            a: 1.,
        },
    };
    window
        .set_datum_planes(&crate::HeadDatumPlaneUpdate {
            planes: vec![far_plane],
            axes: vec![],
            declines: vec![],
        })
        .unwrap();
    window
        .submit_sketch_scene(small_line_sketch_update((1, 1)))
        .unwrap();
    let sketch_bounds = window
        .view
        .visible_sketch_bounds()
        .unwrap()
        .expect("displayed sketch must report pure sketch bounds");
    assert!(
        sketch_bounds[0][2] >= -1e-6 && sketch_bounds[1][2] <= 1e-6,
        "sketch bounds must exclude solid/datum Z extent, got {sketch_bounds:?}"
    );
    // Shrink the solid back to z=0 and clear datums; reset camera to default depth range.
    window.submit_model_scene(model_scene_at_z(0.)).unwrap();
    window
        .set_datum_planes(&crate::HeadDatumPlaneUpdate {
            planes: vec![],
            axes: vec![],
            declines: vec![],
        })
        .unwrap();
    let default_camera = oblikovati_viewport::ViewportCamera::default();
    window.view.set_camera(default_camera).unwrap();
    window.refresh_current_scene_depth().unwrap();
    assert_eq!(
        window.view.camera_state().unwrap().far,
        default_camera.far,
        "stale solid/datum bounds must not remain in sketch depth bounds"
    );
    window.finish().unwrap();
}
