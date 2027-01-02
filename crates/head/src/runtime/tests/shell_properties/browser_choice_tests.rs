// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the Model Browser change the real states, views, components, and bodies (#4308).

use super::*;
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::{
    DeclarativeGuiEvent, GuiAnnotationScale, GuiBrowserChoice, GuiModelBrowser, GuiPartViewOption,
    GuiShellAction, GuiSketchTool, PartPanelKind, PropertyPanelEvent,
};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime_with_part() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Plate", "10 mm");
    rt
}

fn choose(rt: &mut Runtime, choice: GuiBrowserChoice) {
    let document = rt.workspace().active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
}

fn browser(rt: &mut Runtime) -> GuiModelBrowser {
    rt.refresh_document_projection();
    rt.build_frame_commands().browser.unwrap()
}

#[test]
fn a_model_state_can_be_copied_renamed_and_activated() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    choose(&mut rt, GuiBrowserChoice::CopyModelState(1));
    let states = browser(&mut rt).model_states.unwrap();
    let copy = states.list().iter().find(|row| !row.primary).unwrap().id;
    let name = "Short".to_owned();
    choose(
        &mut rt,
        GuiBrowserChoice::RenameModelState { id: copy, name },
    );
    choose(&mut rt, GuiBrowserChoice::ActivateModelState(copy));
    let states = browser(&mut rt).model_states.unwrap();
    assert_eq!(states.active().unwrap().name, "Short");
    choose(&mut rt, GuiBrowserChoice::ActivateModelState(9_999));
    assert!(
        rt.status_message().contains("9999"),
        "{}",
        rt.status_message()
    );
}

/// Write into the open panel as the window does it.
fn enter(rt: &mut Runtime, field: &str, value: PanelValue) {
    let field_id = field.to_owned();
    panel_event(rt, PropertyPanelEvent::FieldChanged { field_id, value });
}

fn panel_event(rt: &mut Runtime, event: PropertyPanelEvent) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
}

#[test]
fn the_window_makes_an_ipart_and_changes_its_member() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let volume = |rt: &mut Runtime| {
        let body = json!({ "bodyIndex": 0 });
        let reply = call_wire(rt, METHOD_BODY_PHYSICAL_PROPS, body);
        reply["volumeMm3"]
            .as_f64()
            .unwrap_or_else(|| panic!("{reply}"))
    };
    let before = volume(&mut rt);
    let height = json!({ "name": "height", "expression": "10 mm" });
    call_wire(&mut rt, METHOD_PARAMETERS_ADD, height);
    let higher = json!({ "sketchIndex": 0, "distance": "height", "operation": "join" });
    let higher = json!({ "kind": "extrude", "args": higher });
    call_wire(&mut rt, METHOD_FEATURES_ADD, higher);
    rt.handle_shell_action(&GuiShellAction::Command("Manage.CreateIPart"));
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::IPart));
    for close in [PropertyPanelEvent::Cancel, PropertyPanelEvent::Ok] {
        enter(&mut rt, "options", PanelValue::Toggle(true));
        panel_event(&mut rt, close);
        assert_eq!(rt.active_part_panel(), Some(PartPanelKind::IPart));
    }
    enter(&mut rt, "item", PanelValue::Choice("height".into()));
    enter(&mut rt, "add", PanelValue::Toggle(true));
    enter(&mut rt, "row/1", PanelValue::Choice("Insert Row".into()));
    enter(&mut rt, "cell/2/0", PanelValue::Text("30 mm".into()));
    panel_event(&mut rt, PropertyPanelEvent::Ok);
    let members = browser(&mut rt).ipart_members;
    assert_eq!(members.len(), 2, "{}", rt.status_message());
    choose(&mut rt, GuiBrowserChoice::ActivateIpartMember(members[1].0));
    let ratio = volume(&mut rt) / before;
    assert!(
        (ratio - 3.0).abs() < 1e-9,
        "{ratio} {}",
        rt.status_message()
    );
    let active = browser(&mut rt).ipart_members;
    assert_eq!([active[0].2, active[1].2], [false, true]);
    choose(&mut rt, GuiBrowserChoice::ActivateIpartMember(77));
    assert!(
        rt.status_message().contains("77"),
        "{}",
        rt.status_message()
    );
}

#[test]
fn a_design_view_shows_the_model_from_its_side_or_from_its_saved_camera() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let front = {
        let views = browser(&mut rt).part_design_views.unwrap();
        views
            .list()
            .iter()
            .find(|view| view.name == "Front")
            .unwrap()
            .id
    };
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(front));
    let side = rt.current_camera;
    let toward = [0, 1, 2].map(|axis| side.eye[axis] - side.target[axis]);
    let across = toward.iter().filter(|step| step.abs() > 1e-9).count();
    assert_eq!(
        across, 1,
        "a standard side looks along one axis: {toward:?}"
    );
    choose(&mut rt, GuiBrowserChoice::CopyPartView(front));
    let views = browser(&mut rt).part_design_views.unwrap();
    let copy = views.list().iter().find(|view| !view.built_in).unwrap().id;
    let name = "Close".to_owned();
    choose(&mut rt, GuiBrowserChoice::RenamePartView { id: copy, name });
    let near = json!({"eye": [4.0, 5.0, 6.0], "target": [1.0, 0.0, 0.0], "up": [0.0, 1.0, 0.0], "fov": 0.5});
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, near);
    let saved = rt.current_camera;
    choose(&mut rt, GuiBrowserChoice::SavePartViewCamera(copy));
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(front));
    assert_ne!(rt.current_camera.eye, saved.eye);
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(copy));
    assert_eq!(rt.current_camera.eye, saved.eye, "{}", rt.status_message());
    assert!((rt.current_camera.scale - saved.scale).abs() < 1e-9 * saved.scale);
    let locked = true;
    choose(&mut rt, GuiBrowserChoice::LockPartView { id: copy, locked });
    let views = browser(&mut rt).part_design_views.unwrap();
    assert!(views.get(copy).unwrap().locked && views.get(copy).unwrap().name == "Close");
}

#[test]
fn the_options_of_a_design_view_are_stored_in_the_part() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    choose(&mut rt, GuiBrowserChoice::CopyPartView(1));
    let views = browser(&mut rt).part_design_views.unwrap();
    let id = views.list().iter().find(|view| !view.built_in).unwrap().id;
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(id));
    for option in [
        GuiPartViewOption::Published(false),
        GuiPartViewOption::AutosaveCamera(false),
        GuiPartViewOption::AnnotationScale(GuiAnnotationScale::Custom([3, 2])),
    ] {
        choose(&mut rt, GuiBrowserChoice::SetPartViewOption { id, option });
    }
    let stored = call_wire(&mut rt, METHOD_PART_DESIGN_VIEWS_LIST, json!({}));
    let views = stored["views"].as_array().unwrap();
    let view = views.iter().find(|view| view["id"] == json!(id)).unwrap();
    assert_eq!(view["published"], json!(false), "{}", rt.status_message());
    assert_eq!(view["autosaveCamera"], json!(false));
    let scale = &view["annotationScale"];
    assert_eq!([&scale["numerator"], &scale["denominator"]], [3, 2]);
}

#[test]
fn body_visibility_persists_per_unlocked_view_and_restores_on_locked_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let body_key = browser(&mut rt).bodies[0].key.clone();
    choose(&mut rt, GuiBrowserChoice::CopyPartView(1));
    let copy = browser(&mut rt)
        .part_design_views
        .unwrap()
        .list()
        .iter()
        .find(|v| !v.built_in)
        .unwrap()
        .id;

    // Unlocked view: hiding persists when switching away and back.
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(copy));
    choose(
        &mut rt,
        GuiBrowserChoice::BodyVisible {
            key: body_key.clone(),
            visible: false,
        },
    );
    assert!(!browser(&mut rt).bodies[0].visible);
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(1));
    assert!(browser(&mut rt).bodies[0].visible);
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(copy));
    assert!(!browser(&mut rt).bodies[0].visible);

    // Show body again, lock the view, hide temporarily, then restore.
    choose(
        &mut rt,
        GuiBrowserChoice::BodyVisible {
            key: body_key.clone(),
            visible: true,
        },
    );
    choose(
        &mut rt,
        GuiBrowserChoice::LockPartView {
            id: copy,
            locked: true,
        },
    );
    choose(
        &mut rt,
        GuiBrowserChoice::BodyVisible {
            key: body_key,
            visible: false,
        },
    );
    assert!(!browser(&mut rt).bodies[0].visible);
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(1));
    assert!(browser(&mut rt).bodies[0].visible);
    choose(&mut rt, GuiBrowserChoice::ActivatePartView(copy));
    assert!(browser(&mut rt).bodies[0].visible);
}

#[test]
fn a_component_can_be_hidden_disabled_freed_and_suppressed() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let part = rt.workspace().active_document_id().unwrap().raw();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "assembly", "name": "Frame"}),
    );
    let place = json!({"document": part, "name": "Plate:1"});
    call_wire(&mut rt, METHOD_ASSEMBLY_PLACE, place);
    let first = browser(&mut rt).occurrences[0].clone();
    let path = || first.path.clone();
    for choice in [
        GuiBrowserChoice::SetOccurrenceVisible {
            path: path(),
            visible: first.hidden,
        },
        GuiBrowserChoice::SetOccurrenceEnabled {
            path: path(),
            enabled: first.disabled,
        },
        GuiBrowserChoice::SetOccurrenceGrounded {
            path: path(),
            grounded: !first.grounded,
        },
        GuiBrowserChoice::SetOccurrenceSuppressed {
            path: path(),
            suppressed: !first.suppressed,
        },
    ] {
        choose(&mut rt, choice);
    }
    rt.handle_shell_action(&GuiShellAction::AnswerSuppression(true));
    let last = browser(&mut rt).occurrences[0].clone();
    let status = rt.status_message();
    assert_eq!(
        [last.hidden, last.disabled, last.grounded, last.suppressed],
        [
            !first.hidden,
            !first.disabled,
            !first.grounded,
            !first.suppressed
        ],
        "{status}"
    );
    let nested = vec![path()[0], path()[0]];
    choose(
        &mut rt,
        GuiBrowserChoice::SetOccurrenceVisible {
            path: nested,
            visible: true,
        },
    );
    assert!(rt.status_message().contains("open its own assembly"));
}

#[test]
fn a_body_and_a_work_plane_can_be_hidden_and_a_solid_is_not_a_work_feature() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_part();
    let key = browser(&mut rt).bodies[0].key.clone();
    choose(
        &mut rt,
        GuiBrowserChoice::BodyVisible {
            key,
            visible: false,
        },
    );
    assert!(!browser(&mut rt).bodies[0].visible);
    choose(
        &mut rt,
        GuiBrowserChoice::BodyVisible {
            key: "none".into(),
            visible: true,
        },
    );
    assert!(rt.status_message().contains("expected a body of this part"));
    let solid = browser(&mut rt).features[0].id;
    choose(
        &mut rt,
        GuiBrowserChoice::DatumVisible {
            feature: solid,
            visible: false,
        },
    );
    assert!(rt.status_message().contains("expected a work plane"));
    choose(
        &mut rt,
        GuiBrowserChoice::DatumVisible {
            feature: DatumFeatureId(9_999),
            visible: false,
        },
    );
    assert!(rt.status_message().contains("9999"));
}

/// Each tool of the ribbon starts a command that the application knows.
#[test]
fn each_sketch_tool_opens_a_panel_or_is_refused_by_name() {
    use GuiSketchTool as Tool;
    let _lease = crate::test_context::acquire();
    let mut rt = super::super::sketch_tool_input_tests::open_sketch();
    for tool in [
        Tool::Line,
        Tool::MidpointLine,
        Tool::Rectangle,
        Tool::CenterRectangle,
        Tool::ThreePointRectangle,
        Tool::ThreePointCenterRectangle,
        Tool::Circle,
        Tool::ThreePointCircle,
        Tool::TangentCircle,
        Tool::Point,
        Tool::ThreePointArc,
        Tool::CenterPointArc,
        Tool::TangentArc,
        Tool::Ellipse,
        Tool::Polygon,
        Tool::EquationCurve,
        Tool::Fillet,
        Tool::Chamfer,
        Tool::Text,
        Tool::SplineInterpolation,
        Tool::SplineControlVertex,
        Tool::BridgeCurve,
        Tool::SlotCenterToCenter,
        Tool::SlotOverall,
        Tool::SlotCenterPoint,
        Tool::SlotArc,
        Tool::SlotCenterPointArc,
    ] {
        rt.status_message.clear();
        rt.handle_shell_action(&GuiShellAction::PlaceSketchTool(tool));
        let status = rt.status_message().to_owned();
        assert!(!status.is_empty(), "{tool:?} gives no message");
        assert!(!status.contains("unknown command"), "{tool:?}: {status}");
    }
}
