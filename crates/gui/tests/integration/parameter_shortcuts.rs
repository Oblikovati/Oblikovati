// SPDX-License-Identifier: GPL-2.0-only
use crate::{drawn_text, quick_access_icons};
use oblikovati_api::wire::{ParameterDetail, ParameterInfo};
use oblikovati_gui::{
    GuiAuthoringContext, GuiCommandState, GuiFrameEngine, GuiFrameOutput, GuiFrameRequest,
    GuiInputEvent, GuiKey, GuiModifiers, GuiParameterAction, GuiParameterInitialValue,
    GuiParameterRow, GuiParameterSnapshot, GuiParameterTextField, GuiPointerButton, GuiShellAction,
};

#[test]
#[allow(unsafe_code)]
fn parameter_journey_uses_the_configured_widget_shortcuts() {
    for mac_osx in [false, true] {
        let engine = GuiFrameEngine::new().unwrap();
        // SAFETY: `GuiFrameEngine::new()` owns the live ImGui context on this thread;
        // configuring `ConfigMacOSXBehaviors` mirrors platform shortcut setup before frames run.
        unsafe {
            let io = imgui::sys::igGetIO()
                .as_mut()
                .expect("expected live GUI IO");
            io.ConfigMacOSXBehaviors = mac_osx;
        }
        exercise_parameter_journey(engine, mac_osx);
    }
}

fn creation_controls() -> ([f32; 2], [f32; 2], [f32; 2]) {
    let frame = drawn_text::rendered_frame();
    let add_button = frame
        .runs
        .iter()
        .filter(|run| run.text.trim() == "Add")
        .max_by(|a, b| a.center()[0].total_cmp(&b.center()[0]))
        .expect("expected the Add submit button in the parameter creation row");
    let row_y = add_button.center()[1];
    let kind_run = frame
        .runs
        .iter()
        .filter(|run| run.text.trim() == "Numeric" && (run.center()[1] - row_y).abs() < 12.)
        .min_by(|a, b| a.center()[0].total_cmp(&b.center()[0]))
        .expect("expected the Numeric kind selector on the parameter creation row");
    let name_x = kind_run.minimum[0] + 120. + 40.;
    let equation_x = name_x + 148.;
    ([name_x, row_y], [equation_x, row_y], add_button.center())
}

fn parameter_request() -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [1024, 768],
        events: Vec::new(),
        status: None,
        commands: GuiCommandState {
            theme: None,
            color_scheme: None,
            document: Some(1),
            authoring: GuiAuthoringContext::Part,
            document_type: Some(oblikovati_api::types::DOCUMENT_PART),
            ..Default::default()
        },
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
    }
}

fn deliver(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    events: Vec<GuiInputEvent>,
) -> GuiFrameOutput {
    request.events = events;
    let mut output = engine.frame(request).unwrap();
    let mut actions = std::mem::take(&mut output.actions);
    let mut parameter_actions = std::mem::take(&mut output.parameter_actions);
    let mut attempts = 0;
    while output.activity.queued_input {
        assert!(attempts < 8, "expected finite parameter input to drain");
        request.events.clear();
        output = engine.frame(request).unwrap();
        actions.append(&mut output.actions);
        parameter_actions.append(&mut output.parameter_actions);
        attempts += 1;
    }
    output.actions = actions;
    output.parameter_actions = parameter_actions;
    output
}

fn click(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    position: [f32; 2],
) -> Vec<GuiShellAction> {
    deliver(engine, request, vec![GuiInputEvent::PointerMoved(position)]);
    deliver(
        engine,
        request,
        vec![GuiInputEvent::PointerButton {
            button: GuiPointerButton::Left,
            pressed: true,
        }],
    );
    deliver(
        engine,
        request,
        vec![GuiInputEvent::PointerButton {
            button: GuiPointerButton::Left,
            pressed: false,
        }],
    )
    .actions
}

fn type_at(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    position: [f32; 2],
    text: &str,
) {
    assert!(click(engine, request, position).is_empty());
    let output = deliver(engine, request, vec![GuiInputEvent::Text(text.into())]);
    assert!(output.capture.text && output.actions.is_empty());
}

fn replace_equation(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest, mac_osx: bool) {
    let frame = drawn_text::rendered_frame();
    let equation = frame
        .runs
        .iter()
        .filter(|run| run.text.split_whitespace().collect::<String>() == "10mm")
        .min_by(|a, b| a.center()[0].total_cmp(&b.center()[0]))
        .expect("expected an authored equation before the nominal and model values")
        .center();
    click(engine, request, equation);
    deliver(
        engine,
        request,
        vec![
            // #3795: select-all follows the configured widget platform, including Command on macOS.
            GuiInputEvent::Modifiers(GuiModifiers {
                control: !mac_osx,
                super_key: mac_osx,
                ..Default::default()
            }),
            GuiInputEvent::Key {
                key: GuiKey::A,
                pressed: true,
            },
        ],
    );
    deliver(
        engine,
        request,
        vec![
            GuiInputEvent::Key {
                key: GuiKey::A,
                pressed: false,
            },
            GuiInputEvent::Modifiers(Default::default()),
        ],
    );
    deliver(engine, request, vec![GuiInputEvent::Text("20 mm".into())]);
}

fn click_parameter(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    position: [f32; 2],
) -> Vec<GuiParameterAction> {
    let mut actions =
        deliver(engine, request, vec![GuiInputEvent::PointerMoved(position)]).parameter_actions;
    actions.extend(
        deliver(
            engine,
            request,
            vec![GuiInputEvent::PointerButton {
                button: GuiPointerButton::Left,
                pressed: true,
            }],
        )
        .parameter_actions,
    );
    actions.extend(
        deliver(
            engine,
            request,
            vec![GuiInputEvent::PointerButton {
                button: GuiPointerButton::Left,
                pressed: false,
            }],
        )
        .parameter_actions,
    );
    actions
}

fn parameter_snapshot(document: u64, rows: Vec<GuiParameterRow>) -> GuiParameterSnapshot {
    GuiParameterSnapshot {
        document_name: "Part1".into(),
        update: Default::default(),
        document,
        rows,
        linked_tables: Vec::new(),
        link_sources: Vec::new(),
        groups: Vec::new(),
    }
}

fn authored_size() -> GuiParameterRow {
    GuiParameterRow {
        parameter: 11,
        tolerance_text: String::new(),
        model_value_text: String::new(),
        has_groups: false,
        is_length: true,
        feature_consumers: Vec::new(),
        engineering: None,
        detail: ParameterDetail {
            parameter_info: ParameterInfo {
                name: "size".into(),
                kind: "user".into(),
                expression: "10 mm".into(),
                value: "10 mm".into(),
                ..Default::default()
            },
            ..Default::default()
        },
    }
}

fn exercise_parameter_journey(mut engine: GuiFrameEngine, mac_osx: bool) {
    let mut request = parameter_request();
    deliver(&mut engine, &mut request, Vec::new());
    deliver(&mut engine, &mut request, Vec::new());
    open_parameters(&mut engine, &mut request);
    engine
        .set_parameter_snapshot(Some(parameter_snapshot(1, Vec::new())))
        .unwrap();
    deliver(&mut engine, &mut request, Vec::new());
    let (name_field, equation_field, add_button) = creation_controls();
    type_at(&mut engine, &mut request, name_field, "size");
    type_at(&mut engine, &mut request, equation_field, "10 mm");
    let created = click_parameter(&mut engine, &mut request, add_button);
    let [GuiParameterAction::Add(creation)] = created.as_slice() else {
        panic!("expected one creation, got {created:?}")
    };
    assert_eq!(creation.document, 1);
    assert_eq!(creation.name, "size");
    assert_eq!(
        creation.value,
        GuiParameterInitialValue::Numeric("10 mm".into())
    );
    engine.acknowledge_parameter_action(&created[0], Ok(()));
    engine
        .set_parameter_snapshot(Some(parameter_snapshot(1, vec![authored_size()])))
        .unwrap();
    deliver(&mut engine, &mut request, Vec::new());
    replace_equation(&mut engine, &mut request, mac_osx);
    let edited = click_parameter(&mut engine, &mut request, [700., 350.]);
    let [GuiParameterAction::Text(edit)] = edited.as_slice() else {
        panic!("expected one equation edit, got {edited:?}");
    };
    assert_eq!(edit.target.document, 1);
    assert_eq!(edit.target.parameter, 11);
    assert_eq!(edit.target.field, GuiParameterTextField::Equation);
    assert_eq!(edit.value, "20 mm");
    request.commands.document = Some(2);
    deliver(&mut engine, &mut request, Vec::new());
    open_parameters(&mut engine, &mut request);
    assert!(click(&mut engine, &mut request, add_button).is_empty());
}

fn open_parameters(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest) {
    deliver(engine, request, Vec::new());
    let point = quick_access_icons::standard_icon_center("Parameters")
        .expect("expected the Parameters shortcut icon");
    let actions = click(engine, request, point);
    assert!(actions.is_empty(), "unexpected actions: {actions:?}");
}
