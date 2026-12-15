// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for sketch context-menu Delete and Model Browser Delete key (#4226).
use super::*;
use oblikovati_foundation::DatumFeatureId as FeatureId;

fn delete_menu_position(engine: &GuiFrameEngine) -> [f32; 2] {
    bounds_center(
        engine
            .workspace
            .test_browser_view()
            .test_delete_bounds
            .expect("expected the drawn Delete context-menu item"),
    )
}

fn press_delete(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest) -> Vec<GuiShellAction> {
    let mut actions = Vec::new();
    for pressed in [true, false] {
        request.events = vec![GuiInputEvent::Key {
            key: GuiKey::Delete,
            pressed,
        }];
        actions.extend(engine.frame(request).unwrap().actions);
    }
    request.events.clear();
    actions
}

#[test]
fn sketch_context_menu_delete_works_for_2d_and_3d_sketches() {
    for (id, plane) in [(7, "XY"), (8, "3D")] {
        let mut engine = GuiFrameEngine::new().unwrap();
        let mut request = browser_request();
        request.commands.browser.as_mut().unwrap().sketches = vec![GuiBrowserSketch {
            id: DocumentSketchId(id),
            name: if plane == "3D" {
                "3D Sketch1".into()
            } else {
                "Sketch1".into()
            },
            visible: true,
            consumed_by: None,
            line_style: Default::default(),
            dimensions_shown: true,
            inspection: Ok(oblikovati_api::wire::SketchInfo {
                plane: plane.into(),
                healthy: true,
                ..Default::default()
            }),
        }];
        settle_browser_layout(&mut engine, &request);
        let row_pos = sketch_position(&engine, id);
        pointer_gesture(&mut engine, &mut request, row_pos, GuiPointerButton::Right);
        let pos = delete_menu_position(&engine);
        assert_eq!(
            pointer_gesture(&mut engine, &mut request, pos, GuiPointerButton::Left),
            [GuiShellAction::BrowserChoice {
                document: 12,
                choice: GuiBrowserChoice::DeleteItems {
                    sketches: vec![DocumentSketchId(id)],
                    features: Vec::new(),
                },
            }]
        );
    }
}

#[test]
fn sketch_context_menu_delete_is_disabled_when_consumed_or_editing() {
    for (consumed_by, authoring) in [
        (Some(FeatureId(3)), GuiAuthoringContext::Part),
        (None, GuiAuthoringContext::Sketch),
    ] {
        let mut engine = GuiFrameEngine::new().unwrap();
        let mut request = browser_request();
        request.commands.authoring = authoring;
        let browser = request.commands.browser.as_mut().unwrap();
        browser.sketches[0].consumed_by = consumed_by;
        if let Some(id) = consumed_by {
            browser.features.push(GuiBrowserFeature {
                id,
                name: "Extrusion1".into(),
                suppressed: false,
                extended: None,
                kind: "Extrusion",
                perf_summary: None,
            });
        }
        settle_browser_layout(&mut engine, &request);
        let row_pos = sketch_position(&engine, 7);
        pointer_gesture(&mut engine, &mut request, row_pos, GuiPointerButton::Right);
        let pos = delete_menu_position(&engine);
        assert!(
            pointer_gesture(&mut engine, &mut request, pos, GuiPointerButton::Left).is_empty(),
            "expected Delete to be disabled for consumed_by={consumed_by:?}, authoring={authoring:?}"
        );
    }
}

#[test]
fn delete_key_deletes_selected_sketch_feature_and_multi_selection() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = browser_request();
    {
        let browser = request.commands.browser.as_mut().unwrap();
        browser.sketches.push(GuiBrowserSketch {
            id: DocumentSketchId(8),
            name: "Sketch2".into(),
            visible: true,
            consumed_by: None,
            line_style: Default::default(),
            dimensions_shown: true,
            inspection: Ok(oblikovati_api::wire::SketchInfo {
                healthy: true,
                ..Default::default()
            }),
        });
        for (id, name) in [(5, "Extrusion1"), (6, "Extrusion2")] {
            browser.features.push(GuiBrowserFeature {
                id: FeatureId(id),
                name: name.into(),
                suppressed: false,
                extended: None,
                kind: "Extrusion",
                perf_summary: None,
            });
        }
    }
    settle_browser_layout(&mut engine, &request);

    // Single selected sketch.
    request.commands.browser.as_mut().unwrap().selected_sketches = vec![DocumentSketchId(7)];
    assert_eq!(
        press_delete(&mut engine, &mut request),
        [GuiShellAction::BrowserChoice {
            document: 12,
            choice: GuiBrowserChoice::DeleteItems {
                sketches: vec![DocumentSketchId(7)],
                features: Vec::new(),
            },
        }]
    );

    // Single selected feature.
    let browser = request.commands.browser.as_mut().unwrap();
    browser.selected_sketches.clear();
    browser.selected_feature = Some(FeatureId(5));
    browser.selected_features = vec![FeatureId(5)];
    assert_eq!(
        press_delete(&mut engine, &mut request),
        [GuiShellAction::BrowserChoice {
            document: 12,
            choice: GuiBrowserChoice::DeleteItems {
                sketches: Vec::new(),
                features: vec![FeatureId(5)],
            },
        }]
    );

    // Multiple selected sketches and features together.
    let browser = request.commands.browser.as_mut().unwrap();
    browser.selected_sketches = vec![DocumentSketchId(7), DocumentSketchId(8)];
    browser.selected_feature = None;
    browser.selected_features = vec![FeatureId(5), FeatureId(6)];
    assert_eq!(
        press_delete(&mut engine, &mut request),
        [GuiShellAction::BrowserChoice {
            document: 12,
            choice: GuiBrowserChoice::DeleteItems {
                sketches: vec![DocumentSketchId(7), DocumentSketchId(8)],
                features: vec![FeatureId(5), FeatureId(6)],
            },
        }]
    );
}

#[test]
fn delete_key_ignores_origin_selection_sketch_edit_and_text_input() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = browser_request();
    settle_browser_layout(&mut engine, &request);

    // Origin row selected (no sketches or features selected).
    assert!(press_delete(&mut engine, &mut request).is_empty());

    // Actively editing a 2D sketch: must not emit browser DeleteItems.
    request.commands.authoring = GuiAuthoringContext::Sketch;
    request.commands.browser.as_mut().unwrap().selected_sketches = vec![DocumentSketchId(7)];
    assert!(press_delete(&mut engine, &mut request).is_empty());

    // Actively editing a 3D sketch: must not emit browser DeleteItems.
    request.commands.authoring = GuiAuthoringContext::Part;
    request.commands.active_spatial_sketch = Some(DocumentSketchId(7));
    assert!(press_delete(&mut engine, &mut request).is_empty());

    // Context menu popup open: must not emit browser DeleteItems.
    request.commands.active_spatial_sketch = None;
    let row_pos = sketch_position(&engine, 7);
    pointer_gesture(&mut engine, &mut request, row_pos, GuiPointerButton::Right);
    assert!(press_delete(&mut engine, &mut request).is_empty());
}
