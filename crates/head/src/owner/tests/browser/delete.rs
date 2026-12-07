// SPDX-License-Identifier: GPL-2.0-only
//! Owner-level tests for 2D/3D sketch deletion, feature deletion, multi-selection, and undo (#4226).
use super::*;
use oblikovati_gui::{GuiBrowserChoice, GuiOriginPlaneKind, GuiSpatialSketchAction};

fn create_unused_2d_sketch(owner: &mut TestOwner, document: u64) -> DocumentSketchId {
    owner
        .start_sketch_on_plane_from_gui(GuiOriginPlaneKind::Xy)
        .unwrap();
    owner.edit_sketch_from_gui(false).unwrap();
    owner
        .gui_browser_snapshot(document)
        .unwrap()
        .sketches
        .last()
        .unwrap()
        .id
}

fn create_unused_3d_sketch(owner: &mut TestOwner, document: u64) -> DocumentSketchId {
    owner
        .spatial_sketch_from_gui(GuiSpatialSketchAction::Start)
        .unwrap();
    owner
        .spatial_sketch_from_gui(GuiSpatialSketchAction::Finish)
        .unwrap();
    owner
        .gui_browser_snapshot(document)
        .unwrap()
        .sketches
        .last()
        .unwrap()
        .id
}

#[test]
fn delete_2d_and_3d_sketches_is_undoable() {
    let (mut owner, _) = owner();
    assert!(owner.create_part_document().unwrap());
    let document = owner.documents().workspace().active_document().unwrap();
    let sketch_2d = create_unused_2d_sketch(&mut owner, document);
    let sketch_3d = create_unused_3d_sketch(&mut owner, document);
    assert_eq!(
        owner.gui_browser_snapshot(document).unwrap().sketches.len(),
        2
    );

    // Delete 2D sketch, then undo to restore it.
    assert!(
        owner
            .browser_choice_from_gui(
                document,
                &GuiBrowserChoice::DeleteItems {
                    sketches: vec![sketch_2d],
                    features: Vec::new(),
                },
            )
            .unwrap()
    );
    let ids: Vec<_> = owner
        .gui_browser_snapshot(document)
        .unwrap()
        .sketches
        .into_iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(ids, [sketch_3d]);
    owner.files.commands(document).unwrap().undo().unwrap();
    assert_eq!(
        owner.gui_browser_snapshot(document).unwrap().sketches.len(),
        2
    );

    // Delete 3D spatial sketch, then undo to restore it.
    assert!(
        owner
            .browser_choice_from_gui(
                document,
                &GuiBrowserChoice::DeleteItems {
                    sketches: vec![sketch_3d],
                    features: Vec::new(),
                },
            )
            .unwrap()
    );
    let ids: Vec<_> = owner
        .gui_browser_snapshot(document)
        .unwrap()
        .sketches
        .into_iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(ids, [sketch_2d]);
    owner.files.commands(document).unwrap().undo().unwrap();
    assert_eq!(
        owner.gui_browser_snapshot(document).unwrap().sketches.len(),
        2
    );
}

#[test]
fn delete_consumed_sketch_alone_fails_but_feature_plus_sketch_succeeds_and_undoes() {
    let (mut owner, _) = owner();
    let document = super::super::part_scene::open_prism(&mut owner, false);
    let browser = owner.gui_browser_snapshot(document).unwrap();
    let consumed_sketch = browser.sketches[0].id;
    let extrusion = browser.features[0].id;
    let extra_sketch = create_unused_2d_sketch(&mut owner, document);

    // Deleting a consumed sketch without its consuming feature must be refused.
    assert!(
        owner
            .browser_choice_from_gui(
                document,
                &GuiBrowserChoice::DeleteItems {
                    sketches: vec![consumed_sketch],
                    features: Vec::new(),
                },
            )
            .is_err()
    );
    assert_eq!(
        owner.gui_browser_snapshot(document).unwrap().sketches.len(),
        2
    );

    // Multi-select feature + both sketches via toggle, then delete all in one undoable step.
    assert!(
        owner
            .select_browser_feature_from_gui(document, extrusion)
            .unwrap()
    );
    assert!(
        owner
            .select_browser_sketch_from_gui(document, consumed_sketch, true)
            .unwrap()
    );
    assert!(
        owner
            .select_browser_sketch_from_gui(document, extra_sketch, true)
            .unwrap()
    );
    let snapshot = owner.gui_browser_snapshot(document).unwrap();
    assert_eq!(snapshot.selected_features, [extrusion]);
    assert_eq!(snapshot.selected_sketches, [consumed_sketch, extra_sketch]);

    assert!(
        owner
            .browser_choice_from_gui(
                document,
                &GuiBrowserChoice::DeleteItems {
                    sketches: snapshot.selected_sketches,
                    features: snapshot.selected_features,
                },
            )
            .unwrap()
    );
    let after = owner.gui_browser_snapshot(document).unwrap();
    assert!(after.features.is_empty());
    assert!(after.sketches.is_empty());

    // One undo restores everything.
    owner.files.commands(document).unwrap().undo().unwrap();
    let restored = owner.gui_browser_snapshot(document).unwrap();
    assert_eq!(restored.features.len(), 1);
    assert_eq!(restored.sketches.len(), 2);
}
