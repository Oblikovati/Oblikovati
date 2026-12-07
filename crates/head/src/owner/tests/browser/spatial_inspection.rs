// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn spatial_browser_inspection_is_current_across_commits_and_transient_edits() {
    use oblikovati_gui::GuiSpatialSketchAction::{Finish, Start};
    let (mut owner, _) = owner();
    let document = super::super::part_scene::open_prism(&mut owner, false);
    assert!(owner.spatial_sketch_command(Start).unwrap());
    let initial = owner.gui_frame_browser(document).unwrap().sketches;
    assert!(!initial.is_empty());
    assert_eq!(owner.gui_frame_browser(document).unwrap().sketches, initial);
    assert!(
        owner
            .create_features
            .spatial_sketch
            .planar_inspection_cache
            .borrow()
            .is_some()
    );

    let sketch = initial[0].id;
    owner
        .document_commands(document)
        .begin("Transient planar change")
        .unwrap();
    owner
        .document_commands(document)
        .run("Rename", |snapshot, _| {
            snapshot.sketches.rename(sketch, "Transient profile")
        })
        .unwrap();
    let transient = owner.gui_frame_browser(document).unwrap().sketches;
    assert_eq!(
        transient,
        owner.gui_browser_snapshot(document).unwrap().sketches
    );
    assert_eq!(
        transient[0].inspection.as_ref().unwrap().name,
        "Transient profile"
    );
    assert!(
        owner
            .create_features
            .spatial_sketch
            .planar_inspection_cache
            .borrow()
            .is_none()
    );

    owner.document_commands(document).abort().unwrap();
    assert_eq!(owner.gui_frame_browser(document).unwrap().sketches, initial);
    owner
        .document_commands(document)
        .run("Rename and hide", |snapshot, _| {
            snapshot.sketches.rename(sketch, "Committed profile")?;
            snapshot.sketches.set_visible(sketch, false)
        })
        .unwrap();
    let committed = owner.gui_frame_browser(document).unwrap().sketches;
    assert_eq!(
        committed,
        owner.gui_browser_snapshot(document).unwrap().sketches
    );
    assert_eq!(
        committed[0].inspection.as_ref().unwrap().name,
        "Committed profile"
    );
    assert!(!committed[0].visible);
    assert!(
        owner
            .create_features
            .spatial_sketch
            .planar_inspection_cache
            .borrow()
            .is_some()
    );

    assert!(owner.spatial_sketch_command(Finish).unwrap());
    owner.begin_sketch_edit(document, sketch).unwrap();
    let editing = owner.gui_frame_browser(document).unwrap().sketches;
    assert_eq!(
        editing,
        owner.gui_browser_snapshot(document).unwrap().sketches
    );
    assert!(editing[0].inspection.as_ref().unwrap().editing);
    assert!(
        owner
            .create_features
            .spatial_sketch
            .planar_inspection_cache
            .borrow()
            .is_none()
    );
}

#[test]
fn returning_to_the_same_revision_does_not_reuse_the_old_spatial_focus() {
    use oblikovati_api::wire::ActivateDocumentArgs;
    use oblikovati_gui::GuiSpatialSketchAction::Start;

    let (mut owner, awake) = owner();
    let document = super::super::part_scene::open_prism(&mut owner, false);
    assert!(owner.spatial_sketch_command(Start).unwrap());
    assert!(
        !owner
            .gui_frame_browser(document)
            .unwrap()
            .sketches
            .is_empty()
    );
    assert!(
        owner
            .create_features
            .spatial_sketch
            .planar_inspection_cache
            .borrow()
            .is_some()
    );

    let other = create(&mut owner, &awake);
    assert_ne!(other, document);
    Client::new(owner.document_host())
        .documents()
        .activate(&ActivateDocumentArgs { id: document })
        .unwrap();
    assert!(
        !owner.documents().workspace().retains_focus(
            owner
                .create_features
                .spatial_sketch
                .planar_inspection_cache
                .borrow()
                .as_ref()
                .unwrap()
                .focus()
        )
    );
    let current = owner.gui_frame_browser(document).unwrap().sketches;
    assert_eq!(
        current,
        owner.gui_browser_snapshot(document).unwrap().sketches
    );
    assert!(
        owner.documents().workspace().retains_focus(
            owner
                .create_features
                .spatial_sketch
                .planar_inspection_cache
                .borrow()
                .as_ref()
                .unwrap()
                .focus()
        )
    );
}
