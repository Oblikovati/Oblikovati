// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{GuiAuthoringContext, GuiBrowserSketch, GuiModelBrowser};
fn part() -> GuiCommandState {
    GuiCommandState {
        document: Some(7),
        authoring: GuiAuthoringContext::Part,
        extrude_available: true,
        browser: Some(GuiModelBrowser {
            sketches: vec![GuiBrowserSketch {
                id: DocumentSketchId(4),
                inspection: Ok(Default::default()),
                name: "Sketch".into(),
                visible: true,
                consumed_by: None,
                line_style: Default::default(),
                dimensions_shown: false,
            }],
            ..Default::default()
        }),
        ..Default::default()
    }
}
#[test]
fn stale_extrusion_closes_before_docking_without_consuming_a_new_request() {
    let mut dialog = ExtrudeDialog::default();
    dialog.set_document(Some(7));
    let mut state = part();
    state.document = Some(8);
    dialog.sync_before_docking(&state);
    assert!(dialog.document.is_none());
    dialog.requested = true;
    dialog.sync_before_docking(&state);
    assert!(dialog.requested);
}
#[test]
fn draft_is_bound_to_the_open_document() {
    let mut state = part();
    let mut dialog = ExtrudeDialog {
        requested: true,
        ..Default::default()
    };
    dialog.synchronize(&state);
    assert_eq!(dialog.document, Some(7));
    assert_eq!(dialog.sketch, Some(DocumentSketchId(4)));
    dialog.distance = "size".into();
    state.document = Some(8);
    dialog.synchronize(&state);
    assert_eq!(dialog.document, None);
    assert_eq!(start_action(&state), GuiShellAction::OpenExtrude);
    state.browser.as_mut().unwrap().sketches.clear();
    assert_eq!(
        start_action(&state),
        GuiShellAction::ChooseSketchPlaneForExtrude
    );
}
#[test]
fn extrusion_requires_capability_current_sketch_and_nonempty_distance() {
    let mut state = part();
    let action = GuiShellAction::Extrude {
        document: 7,
        sketch: DocumentSketchId(4),
        profile: 0,
        distance: "size".into(),
        second_distance: None,
        direction: GuiExtrudeDirection::Positive,
    };
    assert!(action.dispatchable(&state));
    state.extrude_available = false;
    assert!(!action.dispatchable(&state));
    state.extrude_available = true;
    state.transaction_open = true;
    assert!(!action.dispatchable(&state));
    state.transaction_open = false;
    state.document = Some(8);
    assert!(!action.dispatchable(&state));
}
#[test]
fn edit_seed_keeps_its_source_and_new_extrusion_clears_edit_mode() {
    let mut state = part();
    let feature = oblikovati_foundation::DatumFeatureId(9);
    state.browser.as_mut().unwrap().extrusion_edits.insert(
        feature,
        crate::GuiExtrudeEditSeed {
            sketch: DocumentSketchId(4),
            profile_count: 1,
            distance: "size".into(),
            second_distance: None,
            direction: GuiExtrudeDirection::Symmetric,
            taper: None,
        },
    );
    let mut dialog = ExtrudeDialog::default();
    dialog.open_edit(&state, feature);
    assert_eq!(dialog.edit_feature, Some(feature));
    assert_eq!(dialog.distance, "size");
    assert_eq!(dialog.direction, GuiExtrudeDirection::Symmetric);
    dialog.requested = true;
    dialog.synchronize(&state);
    assert_eq!(dialog.edit_feature, None);
    assert_eq!(dialog.distance, "10.00 mm");
    assert_eq!(dialog.direction, GuiExtrudeDirection::Positive);
}

#[test]
fn multibody_boolean_preview_requires_explicit_target_body() {
    use crate::declarative::view_models::feature::PrismBoolean;
    use crate::{GuiBrowserBody, GuiExtrudePreview};
    use oblikovati_foundation::DatumFeatureId as FeatureId;
    let mut state = part();
    state.document_generation = Some(3);
    let make_preview = |target_body: Option<&str>| {
        GuiShellAction::PreviewExtrude(Some(GuiExtrudePreview {
            generation: Some(3),
            document: 7,
            sketch: DocumentSketchId(4),
            profile: 0,
            additional_profiles: Vec::new(),
            distance: "10 mm".into(),
            second_distance: None,
            direction: GuiExtrudeDirection::Positive,
            operation: Some(PrismBoolean::Cut),
            target_body: target_body.map(str::to_owned),
            reference_extent: None,
            flip_side_to_cut: false,
            taper: None,
        }))
    };

    // 0 bodies: boolean disabled.
    assert!(!make_preview(None).dispatchable(&state));

    // 1 body: implicit target allowed, matching key allowed, wrong key rejected.
    state.browser.as_mut().unwrap().bodies.push(GuiBrowserBody {
        feature: FeatureId(1),
        name: "Solid1".into(),
        key: "aa01".into(),
        index: 0,
        faces: 6,
        visible: true,
        appearance: String::new(),
        physical: None,
    });
    assert!(make_preview(None).dispatchable(&state));
    assert!(make_preview(Some("aa01")).dispatchable(&state));
    assert!(!make_preview(Some("bb02")).dispatchable(&state));

    // 2 bodies: explicit target body required and must match one of the bodies.
    state.browser.as_mut().unwrap().bodies.push(GuiBrowserBody {
        feature: FeatureId(2),
        name: "Solid2".into(),
        key: "bb02".into(),
        index: 1,
        faces: 6,
        visible: true,
        appearance: String::new(),
        physical: None,
    });
    assert!(!make_preview(None).dispatchable(&state));
    assert!(make_preview(Some("aa01")).dispatchable(&state));
    assert!(make_preview(Some("bb02")).dispatchable(&state));
    assert!(!make_preview(Some("cc03")).dispatchable(&state));
}

#[test]
fn extrude_defaults_to_join_when_solid_body_exists() {
    use crate::GuiBrowserBody;
    use crate::declarative::view_models::feature::PrismBoolean;
    use oblikovati_foundation::DatumFeatureId as FeatureId;

    let mut state = part();
    let mut dialog = ExtrudeDialog {
        requested: true,
        ..Default::default()
    };
    dialog.synchronize(&state);
    assert_eq!(dialog.operation, None);
    assert_eq!(dialog.target_body, None);

    state.browser.as_mut().unwrap().bodies.push(GuiBrowserBody {
        feature: FeatureId(1),
        name: "Solid1".into(),
        key: "aa01".into(),
        index: 0,
        faces: 6,
        visible: true,
        appearance: String::new(),
        physical: None,
    });
    let mut dialog_with_body = ExtrudeDialog {
        requested: true,
        ..Default::default()
    };
    dialog_with_body.synchronize(&state);
    assert_eq!(dialog_with_body.operation, Some(PrismBoolean::Join));
    assert_eq!(dialog_with_body.target_body, None);

    state.browser.as_mut().unwrap().bodies.push(GuiBrowserBody {
        feature: FeatureId(2),
        name: "Solid2".into(),
        key: "bb02".into(),
        index: 1,
        faces: 6,
        visible: true,
        appearance: String::new(),
        physical: None,
    });
    let mut dialog_multibody = ExtrudeDialog {
        requested: true,
        ..Default::default()
    };
    dialog_multibody.synchronize(&state);
    assert_eq!(dialog_multibody.operation, Some(PrismBoolean::Join));
    assert_eq!(dialog_multibody.target_body.as_deref(), Some("aa01"));
}

#[test]
fn symmetric_extrude_retains_taper_in_dialog_and_preview() {
    let mut state = part();
    state.document_generation = Some(4);
    let feature = oblikovati_foundation::DatumFeatureId(11);
    state.browser.as_mut().unwrap().extrusion_edits.insert(
        feature,
        crate::GuiExtrudeEditSeed {
            sketch: DocumentSketchId(4),
            profile_count: 1,
            distance: "19.4 mm".into(),
            second_distance: None,
            direction: GuiExtrudeDirection::Symmetric,
            taper: Some("4 deg".into()),
        },
    );
    let mut dialog = ExtrudeDialog::default();
    dialog.open_edit(&state, feature);
    assert_eq!(dialog.direction, GuiExtrudeDirection::Symmetric);
    assert!(dialog.taper.is_some());

    let preview = GuiShellAction::PreviewExtrude(Some(crate::GuiExtrudePreview {
        generation: Some(4),
        document: 7,
        sketch: DocumentSketchId(4),
        profile: 0,
        additional_profiles: Vec::new(),
        distance: "19.4 mm".into(),
        second_distance: None,
        direction: GuiExtrudeDirection::Symmetric,
        operation: None,
        target_body: None,
        reference_extent: None,
        flip_side_to_cut: false,
        taper: Some("4 deg".into()),
    }));
    assert!(preview.dispatchable(&state));
}

#[test]
fn viewport_profile_pick_selects_and_toggles_single_and_multi_region_sketches() {
    use crate::declarative::view_models::feature::PrismBoolean;
    let mut state = part();
    state.document_generation = Some(5);
    let mut dialog = ExtrudeDialog {
        requested: true,
        ..Default::default()
    };
    dialog.synchronize(&state);
    let target = dialog
        .profile_pick_target(&state)
        .expect("initial single-region profile pick target");
    assert_eq!(target.sketch, DocumentSketchId(4));

    // Toggle off the only selected region -> awaits fresh viewport pick.
    state.extrude_profile_pick = Some(crate::GuiExtrudeProfileHit {
        pick: target,
        regions: vec![0],
        toggle: true,
    });
    dialog.observe_profile_pick(&state);
    assert_eq!(dialog.sketch, None);
    assert_eq!(dialog.profile_pick_sketch, Some(DocumentSketchId(4)));

    // Reselect single region from viewport.
    let reselect = dialog
        .profile_pick_target(&state)
        .expect("awaiting profile pick target");
    assert_ne!(reselect.request, target.request);
    state.extrude_profile_pick = Some(crate::GuiExtrudeProfileHit {
        pick: reselect,
        regions: vec![0],
        toggle: false,
    });
    dialog.observe_profile_pick(&state);
    assert_eq!(dialog.sketch, Some(DocumentSketchId(4)));
    assert_eq!(dialog.profile, 0);
    assert!(dialog.additional_profiles.is_empty());

    // Multi-region: add region 1, then toggle region 0 to promote region 1.
    let add_second = dialog
        .profile_pick_target(&state)
        .expect("multi-region add target");
    state.extrude_profile_pick = Some(crate::GuiExtrudeProfileHit {
        pick: add_second,
        regions: vec![1],
        toggle: false,
    });
    dialog.observe_profile_pick(&state);
    assert_eq!(dialog.profile, 0);
    assert_eq!(dialog.additional_profiles, vec![1]);

    let toggle_first = dialog
        .profile_pick_target(&state)
        .expect("toggle first region target");
    state.extrude_profile_pick = Some(crate::GuiExtrudeProfileHit {
        pick: toggle_first,
        regions: vec![0],
        toggle: true,
    });
    dialog.observe_profile_pick(&state);
    assert_eq!(dialog.profile, 1);
    assert!(dialog.additional_profiles.is_empty());

    // Boolean operations (Join/Cut) also accept viewport profile picks when not awaiting a face.
    dialog.operation = Some(PrismBoolean::Cut);
    assert!(dialog.profile_pick_target(&state).is_some());
}

#[test]
fn fresh_draft_prefers_visible_unconsumed_sketch_and_switches_sketch_on_viewport_pick() {
    let mut state = part();
    state.document_generation = Some(9);
    let browser = state.browser.as_mut().unwrap();
    browser.sketches[0].visible = false;
    browser.sketches[0].consumed_by = Some(oblikovati_foundation::DatumFeatureId(1));
    browser.sketches.push(GuiBrowserSketch {
        id: DocumentSketchId(5),
        inspection: Ok(Default::default()),
        name: "Sketch2".into(),
        visible: true,
        consumed_by: None,
        line_style: Default::default(),
        dimensions_shown: false,
    });
    browser.sketches.push(GuiBrowserSketch {
        id: DocumentSketchId(6),
        inspection: Ok(Default::default()),
        name: "Sketch3".into(),
        visible: true,
        consumed_by: None,
        line_style: Default::default(),
        dimensions_shown: false,
    });
    let mut dialog = ExtrudeDialog {
        requested: true,
        ..Default::default()
    };
    dialog.synchronize(&state);
    assert_eq!(dialog.sketch, Some(DocumentSketchId(6)));
    let target = dialog
        .profile_pick_target(&state)
        .expect("visible sketch pick target");
    assert_eq!(target.sketch, DocumentSketchId(6));

    // Clicking a profile in another visible sketch switches the draft to that sketch.
    state.extrude_profile_pick = Some(crate::GuiExtrudeProfileHit {
        pick: crate::GuiExtrudeProfilePick {
            sketch: DocumentSketchId(5),
            ..target
        },
        regions: vec![2],
        toggle: false,
    });
    dialog.observe_profile_pick(&state);
    assert_eq!(dialog.sketch, Some(DocumentSketchId(5)));
    assert_eq!(dialog.profile, 2);
    assert!(dialog.additional_profiles.is_empty());
}
