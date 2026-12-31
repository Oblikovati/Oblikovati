// SPDX-License-Identifier: GPL-2.0-only
//! Each GUI action changes the live workspace, or the status line names it (#4308).

use super::*;
use oblikovati_api::wire::*;
use oblikovati_foundation::{DatumFeatureId, DocumentSketchId};
use oblikovati_gui::{
    GuiAuthoringContext, GuiBrowserChoice, GuiDocumentTemplate, GuiModelBrowser, GuiShellAction,
    GuiSketchLineStyle, GuiTemplateKind, GuiTemplateUnits, GuiWindowArrangement,
};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime() -> Runtime {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap()
}

fn runtime_with_part() -> Runtime {
    let mut rt = runtime();
    rt.handle_shell_action(&GuiShellAction::NewPart);
    rt
}

fn active(rt: &Runtime) -> u64 {
    rt.workspace().active_document_id().unwrap().raw()
}

fn choose(rt: &mut Runtime, choice: GuiBrowserChoice) {
    let document = active(rt);
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
}

fn browser(rt: &mut Runtime) -> GuiModelBrowser {
    rt.refresh_document_projection();
    rt.build_frame_commands().browser.unwrap()
}

fn sketch_with_rectangle(rt: &mut Runtime, side_mm: f64) -> i64 {
    let side = side_mm / 10.0;
    let created = call_wire(rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let sketch = created["sketchIndex"].as_i64().unwrap();
    let corners = [[0.0, 0.0], [side, 0.0], [side, side], [0.0, side]];
    for index in 0..4 {
        let line = json!({
            "sketchIndex": sketch, "kind": "line",
            "points": [corners[index], corners[(index + 1) % 4]]
        });
        call_wire(rt, METHOD_SKETCH_ADD_ENTITY, line);
    }
    sketch
}

fn add_block(rt: &mut Runtime) {
    let sketch = sketch_with_rectangle(rt, 20.0);
    let extrude = json!({
        "kind": "extrude", "args": {"sketchIndex": sketch, "distance": "10 mm"}
    });
    call_wire(rt, METHOD_FEATURES_ADD, extrude);
}

#[test]
fn new_documents_have_their_kind_units_and_an_unused_name() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    rt.handle_shell_action(&GuiShellAction::NewPart);
    for (kind, units) in [
        (GuiTemplateKind::Assembly, GuiTemplateUnits::Metric),
        (GuiTemplateKind::Drawing, GuiTemplateUnits::Metric),
        (GuiTemplateKind::Presentation, GuiTemplateUnits::Metric),
        (GuiTemplateKind::Part, GuiTemplateUnits::Inch),
    ] {
        let template = GuiDocumentTemplate { kind, units };
        rt.handle_shell_action(&GuiShellAction::CreateDocument(template));
    }
    let open = call_wire(&mut rt, METHOD_DOCUMENTS_LIST, json!({}));
    let rows = open["documents"].as_array().unwrap();
    let names: Vec<&str> = rows.iter().map(|d| d["name"].as_str().unwrap()).collect();
    let expected = [
        "Part1",
        "Part2",
        "Assembly1",
        "Drawing1",
        "Presentation1",
        "Part3",
    ];
    assert_eq!(names, expected);
    let units = call_wire(&mut rt, METHOD_DOCUMENTS_GET_UNITS, json!({}));
    assert_eq!(units["lengthUnit"], "in", "{units}");
}

#[test]
fn the_name_of_a_closed_document_is_not_used_again() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let template = GuiDocumentTemplate {
        kind: GuiTemplateKind::Part,
        units: GuiTemplateUnits::Metric,
    };
    for name in ["Part1", "Part2"] {
        rt.handle_shell_action(&GuiShellAction::CreateDocument(template));
        let front = rt.workspace.active_document().expect("a new part");
        assert_eq!(front.display_name(), name);
        let id = front.id();
        rt.workspace
            .close_document(id, true)
            .expect("close the part");
    }
}

#[test]
fn undo_and_redo_buttons_change_the_history() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    sketch_with_rectangle(&mut rt, 10.0);
    let lines = |rt: &mut Runtime| {
        let reply = call_wire(rt, METHOD_TRANSACTION_HISTORY, json!({}));
        reply["position"].as_i64().unwrap()
    };
    let before = lines(&mut rt);
    rt.handle_shell_action(&GuiShellAction::Undo);
    assert_eq!(lines(&mut rt), before - 1);
    rt.handle_shell_action(&GuiShellAction::Redo);
    assert_eq!(lines(&mut rt), before);
    let document = active(&rt);
    let jump = GuiShellAction::JumpHistoryTo {
        document,
        position: 0,
    };
    rt.handle_shell_action(&jump);
    assert_eq!(lines(&mut rt), 0);
}

#[test]
fn sketch_tools_work_on_the_sketch_that_the_user_opened() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let first = sketch_with_rectangle(&mut rt, 10.0);
    let second = sketch_with_rectangle(&mut rt, 20.0);
    assert_eq!(rt.active_sketch_index(), Some(second));
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    let commands = rt.build_frame_commands();
    assert_eq!(commands.authoring, GuiAuthoringContext::Part);
    let edit = GuiShellAction::EditSketch {
        document: active(&rt),
        sketch: DocumentSketchId(rt.workspace.sketch_at_wire_index(first).unwrap()),
    };
    rt.handle_shell_action(&edit);
    assert_eq!(rt.active_sketch_index(), Some(first));
    let commands = rt.build_frame_commands();
    assert_eq!(commands.authoring, GuiAuthoringContext::Sketch);
}

/// The user goes from the panel of a feature to its sketch and back (feature-properties:156).
#[test]
fn the_source_breadcrumb_goes_to_the_sketch_and_back() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let sketch = sketch_with_rectangle(&mut rt, 10.0);
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    let args = json!({"sketchIndex": sketch, "profileIndex": 0, "distance": "5 mm"});
    let request = json!({"kind": "extrude", "args": args});
    let boss = call_wire(&mut rt, METHOD_FEATURES_ADD, request)["id"].as_u64();
    let boss = DatumFeatureId(boss.unwrap());
    // The feature rows come with the accepted scene, as in a frame of the window.
    rt.show_accepted_scene().unwrap();
    let _ = browser(&mut rt);
    rt.handle_shell_action(&GuiShellAction::OpenFeatureEdit(boss));
    let steps = rt.shell.property_panel().source().expect("steps").clone();
    assert_eq!(steps.feature.0, boss);
    rt.handle_property_panel_event(&PropertyPanelEvent::EditSource(steps.sketch.0));
    assert_eq!(rt.active_sketch_index(), Some(sketch));
    assert!(!rt.shell.property_panel().is_open());
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    rt.handle_shell_action(&GuiShellAction::OpenFeatureEdit(boss));
    assert_eq!(rt.shell.property_panel().source(), Some(&steps));
}

#[test]
fn an_action_on_a_document_in_the_background_is_refused() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let first = active(&rt);
    let sketch = sketch_with_rectangle(&mut rt, 10.0);
    let sketch = rt.workspace.sketch_at_wire_index(sketch).unwrap();
    rt.handle_shell_action(&GuiShellAction::NewPart);
    let edit = GuiShellAction::EditSketch {
        document: first,
        sketch: DocumentSketchId(sketch),
    };
    rt.handle_shell_action(&edit);
    let status = rt.status_message();
    assert!(status.contains("expected the active document"), "{status}");
}

#[test]
fn the_browser_hides_bodies_sketches_and_origin_planes() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    add_block(&mut rt);
    let body = browser(&mut rt).bodies.remove(0);
    assert!(body.visible);
    let hide = GuiBrowserChoice::BodyVisible {
        key: body.key,
        visible: false,
    };
    choose(&mut rt, hide);
    let shown = browser(&mut rt);
    assert!(!shown.bodies[0].visible, "{}", rt.status_message());

    let sketch = shown.sketches[0].id;
    let visible = !shown.sketches[0].visible;
    let toggle = GuiShellAction::SetSketchVisibility {
        document: active(&rt),
        sketch,
        visible,
    };
    rt.handle_shell_action(&toggle);
    assert_eq!(browser(&mut rt).sketches[0].visible, visible);

    let item = oblikovati_command_core::OriginItem::XyPlane;
    let show = GuiBrowserChoice::OriginVisible {
        item,
        visible: true,
    };
    choose(&mut rt, show);
    let planes = call_wire(&mut rt, METHOD_WORK_PLANES_LIST, json!({}));
    let planes = planes["planes"].as_array().unwrap();
    let plane = planes.iter().find(|p| p["ref"] == "origin/plane/xy");
    assert_eq!(
        plane.unwrap_or_else(|| panic!("{planes:?}"))["visible"],
        true
    );
}

#[test]
fn view_commands_toggle_the_sketches_and_the_command_window() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let refusal = rt.start_command("View.SketchVisibility").unwrap_err();
    assert!(refusal.contains("got none"), "{refusal}");
    add_block(&mut rt);
    let before = browser(&mut rt).sketches[0].visible;
    rt.start_command("View.SketchVisibility").unwrap();
    assert_eq!(browser(&mut rt).sketches[0].visible, !before);
    rt.start_command("Edit.Undo").unwrap();
    assert_eq!(browser(&mut rt).sketches[0].visible, before);

    let open = rt.shell.command_window().is_open();
    rt.start_command("View.CommandWindow").unwrap();
    assert_eq!(rt.shell.command_window().is_open(), !open);
    rt.start_command("Tools.CommandBar").unwrap();
    assert_eq!(rt.shell.command_window().is_open(), open);
}

#[test]
fn a_deletion_in_the_browser_is_one_undo_step() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    add_block(&mut rt);
    let before = browser(&mut rt);
    let delete = GuiBrowserChoice::DeleteItems {
        sketches: vec![before.sketches[0].id],
        features: vec![before.bodies[0].feature],
    };
    choose(&mut rt, delete);
    let after = browser(&mut rt);
    assert!(after.sketches.is_empty() && after.bodies.is_empty());
    rt.handle_shell_action(&GuiShellAction::Undo);
    let restored = browser(&mut rt);
    assert_eq!(restored.sketches.len(), 1, "{}", rt.status_message());
    assert_eq!(restored.bodies.len(), 1);
}

#[test]
fn a_refused_deletion_changes_nothing() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    add_block(&mut rt);
    let sketches = vec![browser(&mut rt).sketches[0].id];
    let features = vec![DatumFeatureId(999)];
    let delete = GuiBrowserChoice::DeleteItems { sketches, features };
    choose(&mut rt, delete);
    assert!(
        rt.status_message().contains("999"),
        "{}",
        rt.status_message()
    );
    let kept = browser(&mut rt);
    assert_eq!((kept.sketches.len(), kept.bodies.len()), (1, 1));
}

#[test]
fn the_line_style_of_a_sketch_is_one_undo_step() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    sketch_with_rectangle(&mut rt, 10.0);
    let before = browser(&mut rt).sketches.remove(0);
    let style = GuiSketchLineStyle {
        color: Some([255, 128, 0]),
        line_type: None,
        weight: Some(0.5),
        scale: None,
    };
    let set = GuiShellAction::SetSketchLineStyle {
        document: active(&rt),
        sketch: before.id,
        style: style.clone(),
    };
    rt.handle_shell_action(&set);
    assert_eq!(browser(&mut rt).sketches[0].line_style, style);
    rt.handle_shell_action(&GuiShellAction::Undo);
    let restored = browser(&mut rt);
    assert_eq!(restored.sketches[0].line_style, before.line_style);
}

#[test]
fn ribbon_buttons_open_the_panel_of_their_tool() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    for (action, title) in [
        (GuiShellAction::OpenExtrude, "Extrude"),
        (GuiShellAction::OpenFillet, "Fillet"),
        (GuiShellAction::OpenChamfer, "Chamfer"),
        (GuiShellAction::OpenShellFeature, "Shell"),
        (GuiShellAction::Command("Create.Coil"), "Coil"),
        (GuiShellAction::Command("Work.Point"), "Point"),
    ] {
        rt.handle_shell_action(&action);
        let panel = rt.shell().property_panel().active_spec();
        let shown = panel.map(|spec| spec.title.clone()).unwrap_or_default();
        assert!(shown.contains(title), "{action:?}: {shown:?}");
    }
}

#[test]
fn an_action_without_an_implementation_is_named() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    // The window does this action itself, thus the host has no implementation.
    rt.handle_shell_action(&GuiShellAction::ArrangeWindows(
        GuiWindowArrangement::Cascade,
    ));
    let status = rt.status_message();
    assert!(
        status.starts_with("ArrangeWindows") && status.contains("not available"),
        "{status}"
    );
    let before = rt.status_message().to_owned();
    rt.handle_shell_action(&GuiShellAction::ShowHome);
    assert_eq!(rt.status_message(), before);
}

#[test]
fn a_theme_choice_changes_the_window_the_api_and_the_sketch_colors() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    rt.refresh_theme();
    let dark = rt.sketch_palette().unwrap().clone();
    rt.handle_shell_action(&GuiShellAction::SetTheme("Light".into()));
    rt.refresh_theme();
    assert_ne!(rt.sketch_palette(), Some(&dark));
    assert!(rt.build_frame_commands().theme.is_some());
    let active = call_wire(&mut rt, METHOD_THEME_ACTIVE, json!({}));
    assert_eq!(
        (&active["name"], &active["kind"]),
        (&json!("Light"), &json!("light"))
    );
    let colors = active["colors"].as_object().unwrap();
    assert!(colors.len() > 20, "only {} theme colors", colors.len());
}

#[test]
fn a_custom_theme_can_be_made_edited_and_deleted() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime();
    let name = String::from("Workshop");
    let base = String::from("Dark");
    let copy = name.clone();
    rt.handle_shell_action(&GuiShellAction::DuplicateTheme { base, name: copy });
    let token = oblikovati_api::types::TOKEN_CHROME_TEXT;
    let (r, g, b, a) = (1.0, 0.0, 0.0, 1.0);
    let value = oblikovati_api::types::Rgba { r, g, b, a };
    let edit = |name: &str| GuiShellAction::EditThemeColor {
        name: name.into(),
        token: token.clone(),
        value: value.clone(),
    };
    rt.handle_shell_action(&edit("Workshop"));
    let themes = &rt.workspace().preferences().themes;
    assert_eq!(themes.active().color(&token), value);
    rt.handle_shell_action(&edit("Dark"));
    assert!(rt.status_message().contains("expected the active theme"));
    rt.handle_shell_action(&GuiShellAction::DeleteTheme { name });
    let themes = &rt.workspace().preferences().themes;
    assert_eq!(themes.active().name(), "Dark");
}
