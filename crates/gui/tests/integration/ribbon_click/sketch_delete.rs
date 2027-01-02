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
/// A sketch with the label of the dimension d0, and the place of the label.
fn label_to_edit(engine: &mut GuiFrameEngine, tool_is_active: bool) -> (GuiFrameRequest, [f32; 2]) {
    let mut request = deletion_request(1.);
    request.commands.dimension_tool_active = tool_is_active;
    request.commands.sketch_at_ready = !tool_is_active;
    request.commands.dimension_labels = vec![GuiDimensionLabel {
        pixel: [700, 450],
        placed: false,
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
    (request, [(left + right) / 2., (top + bottom) / 2.])
}
/// The Dimension tool runs, and one click on the label opened the editor of its value.
fn open_value_editor(engine: &mut GuiFrameEngine) -> GuiFrameRequest {
    let (mut request, label) = label_to_edit(engine, true);
    click_ribbon(engine, &mut request, label);
    settle_ribbon(engine, &mut request);
    request
}
/// The input of a double-click on `label`, one entry for each frame.
fn double_click(label: [f32; 2]) -> Vec<Vec<GuiInputEvent>> {
    let button = |pressed| GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed,
    };
    let press = |repeated| vec![GuiInputEvent::RepeatedPress(repeated), button(true)];
    vec![
        vec![GuiInputEvent::PointerMoved(label)],
        press(false),
        vec![button(false)],
        press(true),
        vec![button(false)],
    ]
}
/// "12" and Enter, one entry for each frame.
fn typed_twelve() -> Vec<Vec<GuiInputEvent>> {
    let text = |letter: &str| vec![GuiInputEvent::Text(letter.into())];
    let enter = |pressed| {
        vec![GuiInputEvent::Key {
            key: GuiKey::Enter,
            pressed,
        }]
    };
    vec![text("1"), text("2"), enter(true), enter(false)]
}
/// Ctrl+A, one entry for each frame.
fn select_all() -> Vec<Vec<GuiInputEvent>> {
    let key = |pressed| {
        let modifiers = oblikovati_gui::GuiModifiers {
            control: pressed,
            ..Default::default()
        };
        let key = GuiInputEvent::Key {
            key: GuiKey::A,
            pressed,
        };
        vec![GuiInputEvent::Modifiers(modifiers), key]
    };
    vec![key(true), key(false)]
}
/// Join the input of `frames` that one slow frame receives together.
fn in_one_frame(frames: Vec<Vec<GuiInputEvent>>) -> Vec<Vec<GuiInputEvent>> {
    vec![frames.concat()]
}
/// A fast user types the value before the editor has the keys (#4430).
#[test]
fn a_value_typed_directly_after_the_double_click_is_accepted() {
    let replaced = [select_all(), typed_twelve()].concat();
    let ways = [
        typed_twelve(),
        in_one_frame(typed_twelve()),
        replaced.clone(),
        in_one_frame(replaced),
    ];
    let accepted = ways.map(|typed| {
        let mut engine = GuiFrameEngine::new().unwrap();
        let (mut request, label) = label_to_edit(&mut engine, false);
        let mut actions = Vec::new();
        let input = double_click(label).into_iter().chain(typed);
        for events in input.chain(vec![Vec::new(); 24]) {
            request.events = events;
            actions.extend(engine.frame(&request).unwrap().actions);
        }
        actions
    });
    let expected = GuiDimensionValue {
        sketch: 1,
        constraint: 2,
        expression: "12".into(),
    };
    for actions in accepted {
        assert_eq!(
            actions,
            [GuiShellAction::EditDimensionValue(expected.clone())]
        );
    }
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
