// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for `views.*`, `view.*`, `display.*`, and `document.*DisplaySettings`.

use super::part_workspace;
use oblikovati_api::{client::Client, types::*, wire::*};
use oblikovati_workspace::WorkspaceHost;

#[test]
fn views_camera_display_and_document_settings_round_trip() {
    let (mut files, mut guids, doc_id) = part_workspace("views_display.opt");
    let host = WorkspaceHost::new(&mut files, &mut guids, "test");
    let client = Client::new(host);

    let initial = client
        .views()
        .list(&ListViewsArgs { document: 0 })
        .expect("views.list");
    assert_eq!(initial.views.unwrap_or_default().len(), 1);
    let added = client
        .views()
        .add(&AddViewArgs {
            document: 0,
            name: "Detail".into(),
            copy_active_camera: true,
        })
        .expect("views.add");
    assert_eq!(added.index, 1);
    assert_eq!(added.name, "Detail");
    let renamed = client
        .views()
        .rename(&RenameViewArgs {
            document: 0,
            index: 1,
            name: "Section".into(),
        })
        .expect("views.rename");
    assert_eq!(renamed.name, "Section");
    let activated = client
        .views()
        .activate(&ActivateViewArgs {
            document: 0,
            index: 0,
        })
        .expect("views.activate");
    assert_eq!(activated.active_index, 0);
    let asked = |layout| SetLayoutArgs {
        document: 0,
        layout,
    };
    let refused = client.views().set_layout(&asked(LAYOUT_TWO_V)).unwrap_err();
    assert!(refused.0.contains("single view"), "{refused}");
    let one = client.views().set_layout(&asked(LAYOUT_SINGLE));
    assert_eq!(one.expect("views.setLayout").layout, LAYOUT_SINGLE);
    let refused = client.view().set_display_mode(&SetDisplayModeArgs {
        mode: WATERCOLOR_RENDERING,
    });
    let refused = refused.unwrap_err();
    assert!(refused.0.contains("Watercolor"), "{refused}");

    let cam = client
        .view()
        .set_camera(&SetCameraArgs {
            document: 0,
            eye: Point {
                x: 0.0,
                y: 0.0,
                z: 25.0,
            },
            target: Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            up: Vector {
                x: 0.0,
                y: 1.0,
                z: 0.0,
            },
            fov: 0.8,
            projection: PERSPECTIVE_PROJECTION,
        })
        .expect("view.setCamera");
    assert_eq!(cam.projection, PERSPECTIVE_PROJECTION);
    assert!((client.view().camera().expect("view.getCamera").eye.z - 25.0).abs() < 1e-9);

    let captured = client
        .views()
        .capture_named(&CaptureNamedViewArgs {
            document: 0,
            name: "Hero".into(),
        })
        .expect("views.captureNamed");
    assert_eq!(captured.name, "Hero");
    assert_eq!(
        client
            .views()
            .list_named(&ListViewsArgs { document: 0 })
            .expect("views.listNamed")
            .views
            .unwrap_or_default()
            .len(),
        1
    );
    let top_cam = client
        .view()
        .set_orientation(&SetOrientationArgs {
            document: 0,
            orientation: TOP_VIEW_ORIENTATION,
            fit: true,
        })
        .expect("view.setOrientation");
    assert!(top_cam.eye.y > 0.0);
    let restored = client
        .views()
        .restore_named(&NamedViewRefArgs {
            document: 0,
            name: "Hero".into(),
        })
        .expect("views.restoreNamed");
    assert!((restored.eye.z - 25.0).abs() < 1e-9);
    assert!(
        client
            .views()
            .delete_named(&NamedViewRefArgs {
                document: 0,
                name: "Hero".into(),
            })
            .expect("views.deleteNamed")
            .ok
    );

    let after_close = client
        .views()
        .close(&CloseViewArgs {
            document: 0,
            index: 1,
        })
        .expect("views.close");
    assert_eq!(after_close.views.unwrap_or_default().len(), 1);
    assert!(
        client
            .views()
            .close(&CloseViewArgs {
                document: 0,
                index: 0,
            })
            .is_err()
    );

    let mode = client
        .view()
        .set_display_mode(&SetDisplayModeArgs {
            mode: WIREFRAME_RENDERING,
        })
        .expect("view.setDisplayMode");
    assert_eq!(mode.mode, WIREFRAME_RENDERING);
    assert_eq!(
        client
            .view()
            .display_mode()
            .expect("view.getDisplayMode")
            .mode,
        WIREFRAME_RENDERING
    );
    let modes = client
        .view()
        .list_display_modes()
        .expect("view.listDisplayModes");
    assert!(
        modes
            .modes
            .unwrap_or_default()
            .iter()
            .any(|m| m.mode == WIREFRAME_RENDERING && m.active)
    );

    let mut opts = client.display().options().expect("display.getOptions");
    opts.new_window_projection = PERSPECTIVE_PROJECTION;
    let saved_opts = client
        .display()
        .set_options(&opts)
        .expect("display.setOptions");
    assert_eq!(saved_opts.new_window_projection, PERSPECTIVE_PROJECTION);

    let mut doc_settings = client
        .display()
        .settings(&GetDisplaySettingsArgs {
            document: doc_id.to_string(),
        })
        .expect("document.getDisplaySettings");
    doc_settings.display_mode_source = OVERRIDE_DISPLAY_MODE_SOURCE;
    doc_settings.new_window_display_mode = WIREFRAME_RENDERING;
    let updated_doc_settings = client
        .display()
        .set_settings(&SetDisplaySettingsArgs {
            document: doc_id.to_string(),
            settings: doc_settings,
        })
        .expect("document.setDisplaySettings");
    assert_eq!(
        updated_doc_settings.new_window_display_mode,
        WIREFRAME_RENDERING
    );
    assert_eq!(
        updated_doc_settings.new_window_projection,
        PERSPECTIVE_PROJECTION
    );
}
