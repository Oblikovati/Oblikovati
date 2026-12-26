// SPDX-License-Identifier: GPL-2.0-only
use super::*;
fn deletion_request(scale: f32) -> GuiFrameRequest {
    let mut request = ribbon_request();
    request.extent = [1200 * scale as u32, 800 * scale as u32];
    request.framebuffer_scale = [scale; 2];
    enter_part(&mut request);
    request.commands.authoring = GuiAuthoringContext::Sketch;
    request.commands.sketch_delete_available = true;
    request
}
#[test]
fn sketch_delete_ribbon_uses_owner_capability_and_transaction_guards_at_both_scales() {
    for scale in [1., 2.] {
        let mut engine = GuiFrameEngine::new().unwrap();
        let mut request = deletion_request(scale);
        request.extent[0] = 2400 * scale as u32;
        expect_caption(
            &mut engine,
            &mut request,
            "Delete",
            false,
            GuiShellAction::DeleteSketchSelection,
        );
        let delete = ribbon_caption(&mut engine, &mut request, "Delete", false);
        request.commands.sketch_delete_available = false;
        assert!(click_ribbon(&mut engine, &mut request, delete).is_empty());
        request.commands.sketch_delete_available = true;
        request.commands.transaction_open = true;
        assert!(click_ribbon(&mut engine, &mut request, delete).is_empty());
    }
}
#[test]
fn sketch_delete_keyboard_dispatches_once_and_is_inert_without_capability() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = deletion_request(1.);
    settle_ribbon(&mut engine, &mut request);
    assert_eq!(
        dimension_editor_key(&mut engine, &mut request, GuiKey::Delete),
        [GuiShellAction::DeleteSketchSelection]
    );
    request.commands.sketch_delete_available = false;
    assert!(dimension_editor_key(&mut engine, &mut request, GuiKey::Delete).is_empty());
    request.commands.sketch_delete_available = true;
    request.commands.authoring = GuiAuthoringContext::Part;
    assert!(dimension_editor_key(&mut engine, &mut request, GuiKey::Delete).is_empty());
}
/// The Dimension tool runs, and one click on the label opened the editor of its value.
fn open_value_editor(engine: &mut GuiFrameEngine) -> GuiFrameRequest {
    let mut request = deletion_request(1.);
    request.commands.dimension_tool_active = true;
    request.commands.dimension_labels = vec![GuiDimensionLabel {
        pixel: [700, 450],
        line: None,
        bend: Vec::new(),
        witnesses: None,
        unit: None,
        text: "10".into(),
        basic_box: false,
        role: GuiDimensionLabelRole::Driving,
        edit: Some(GuiDimensionEdit {
            sketch: 1,
            constraint: 2,
            name: "d0".into(),
            expression: "10 mm".into(),
            driven: false,
        }),
    }];
    settle_ribbon(engine, &mut request);
    let [left, top, right, bottom] = engine.frame(&request).unwrap().sketch_marks[0].bounds;
    let label = [(left + right) / 2., (top + bottom) / 2.];
    click_ribbon(engine, &mut request, label);
    settle_ribbon(engine, &mut request);
    request
}
#[test]
fn sketch_delete_keyboard_does_not_steal_active_text_entry() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = open_value_editor(&mut engine);
    assert!(dimension_editor_key(&mut engine, &mut request, GuiKey::Delete).is_empty());
}
#[test]
fn one_click_on_a_label_edits_its_value_while_the_dimension_tool_runs() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = open_value_editor(&mut engine);
    assert_eq!(
        dimension_editor_key(&mut engine, &mut request, GuiKey::Enter),
        [GuiShellAction::EditDimensionValue(GuiDimensionValue {
            sketch: 1,
            constraint: 2,
            expression: "10 mm".into(),
        })]
    );
}

#[test]
fn sketch_delete_held_key_does_not_repeat_even_if_capability_stays_available() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = deletion_request(1.);
    settle_ribbon(&mut engine, &mut request);
    request.events = vec![GuiInputEvent::Key {
        key: GuiKey::Delete,
        pressed: true,
    }];
    assert_eq!(
        engine.frame(&request).unwrap().actions,
        [GuiShellAction::DeleteSketchSelection]
    );
    request.events.clear();
    for _ in 0..60 {
        assert!(engine.frame(&request).unwrap().actions.is_empty());
    }
}
