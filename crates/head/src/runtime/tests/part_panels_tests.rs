// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Part feature and datum panels on `DesktopRuntime` (#4305).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DeclarativeGuiEvent, PartPanelKind, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_opens_part_panels_and_exposes_kind_on_gui_engine() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    assert!(rt.active_part_panel().is_none());
    assert!(rt.shell.active_part_panel().is_none());
    verify_extrude_panel_and_a11y(&mut rt);
    rt.open_part_panel(PartPanelKind::WorkPlane, ToolLaunchMode::Create);
    assert_eq!(rt.shell.active_part_panel(), Some(PartPanelKind::WorkPlane));
    assert_eq!(rt.cancel_part_panel(), Some(PartPanelKind::WorkPlane));
    assert!(rt.active_part_panel().is_none());
    assert!(rt.shell.active_part_panel().is_none());
}

fn verify_extrude_panel_and_a11y(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    rt.start_command("Part.Extrude").unwrap();
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Extrude));
    assert_eq!(rt.shell.active_part_panel(), Some(PartPanelKind::Extrude));
    assert_eq!(
        rt.active_part_prompt(),
        Some(PartPanelKind::Extrude.viewport_prompt())
    );
    let tree = rt.accessibility_tree([1280, 800]);
    assert!(tree.nodes.iter().any(|(_, n)| n.label() == Some("Extrude")));
}

/// A panel without a tool could only refuse its OK button (#4424).
#[test]
fn each_part_panel_has_a_tool_that_refuses_an_empty_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let editors = [
        PartPanelKind::IPart,
        PartPanelKind::ExportObjects,
        PartPanelKind::ShapeGenerator,
        PartPanelKind::AlignForm,
    ];
    for kind in editors {
        rt.start_command(kind.command_id()).unwrap();
        assert_eq!(rt.active_part_panel(), None, "{kind:?} shows an open part");
        let message = &rt.status_message;
        assert!(message.contains("expected an active part"), "{message}");
    }
    for &kind in PartPanelKind::ALL {
        if editors.contains(&kind) {
            continue;
        }
        rt.start_command(kind.command_id()).unwrap();
        assert_eq!(rt.shell.active_part_panel(), Some(kind));
        let tool = rt.workspace().repl().active_tool();
        assert_eq!(
            tool.map(|tool| tool.command_id()),
            Some(kind.slice_command_id())
        );
        for event in [PropertyPanelEvent::Apply, PropertyPanelEvent::Ok] {
            rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
            assert_ne!(rt.status_message, kind.viewport_prompt(), "{kind:?}");
            assert_eq!(rt.active_part_panel(), Some(kind), "{}", rt.status_message);
        }
        assert_eq!(rt.cancel_part_panel(), Some(kind));
    }
}

/// `Create.Decal` opens the Decal declarative panel wired to the Decal feature slice (#4424).
#[test]
fn decal_command_opens_decal_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.start_command("Create.Decal").unwrap();
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Decal));
    assert_eq!(rt.cancel_part_panel(), Some(PartPanelKind::Decal));
}

#[test]
fn shape_generator_panel_edits_and_stores_study_settings_on_active_part() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part"}),
    );
    rt.start_command("Part.ShapeGenerator").unwrap();
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::ShapeGenerator));
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged {
        field_id: "name".into(),
        value: oblikovati_command_core::PanelValue::Text("Study Alpha".into()),
    });
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.active_part_panel().is_none());
    let part = rt
        .workspace()
        .active_document()
        .and_then(|doc| doc.as_part())
        .expect("active part");
    let study = part
        .document()
        .shape_generator_study()
        .expect("stored study");
    assert_eq!(study.name, "Study Alpha");
}

/// After OK the status bar still had only the result, and did not tell that the command ended.
#[test]
fn the_window_is_ready_after_ok_and_not_after_apply() {
    use super::part_panel_picks_tests::{change, runtime_over_box};
    use oblikovati_command_core::PanelValue;
    let _guard = super::lock_gui_runtime();
    let mut rt = runtime_over_box();
    rt.start_command("WorkPlane.Offset").unwrap();
    for (event, is_ready) in [
        (PropertyPanelEvent::Apply, false),
        (PropertyPanelEvent::Ok, true),
    ] {
        let base = PanelValue::Selection(vec!["origin/plane/xy".into()]);
        change(&mut rt, "base_plane", base);
        rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
        let message = &rt.status_message;
        assert_eq!(message.starts_with("Ready. "), is_ready, "{message}");
    }
    assert!(rt.active_part_panel().is_none());
}

#[test]
fn align_form_command_opens_panel_on_active_part() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part"}),
    );
    rt.start_command("Freeform.AlignForm").unwrap();
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::AlignForm));
    assert_eq!(rt.cancel_part_panel(), Some(PartPanelKind::AlignForm));
}

#[test]
fn on_panel_commit_ok_clears_part_panel_and_a11y_nodes() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
    // OK ends the tool. A tool that is still there has only closed a page of its panel.
    rt.workspace.escape_command_line();
    rt.on_panel_commit_ok("Committed Thread".into(), false);
    assert!(rt.active_part_panel().is_none());
    let tree = rt.accessibility_tree([1280, 800]);
    assert!(!tree.nodes.iter().any(|(_, n)| n.label() == Some("Thread")));
}

#[test]
fn rejected_part_field_edit_emits_single_error_diagnostic() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_part_panel(PartPanelKind::Extrude, ToolLaunchMode::Create);
    rt.handle_property_panel_event(&oblikovati_gui::PropertyPanelEvent::FieldChanged {
        field_id: "distance".into(),
        value: oblikovati_command_core::PanelValue::Expression("0".into()),
    });
    let spec = rt.shell.property_panel().active_spec().unwrap();
    let errors = spec
        .diagnostics
        .iter()
        .filter(|d| d.severity == oblikovati_foundation::Severity::Error)
        .count();
    assert_eq!(
        errors, 1,
        "expected 1 error diagnostic, got {:?}",
        spec.diagnostics
    );
}

#[test]
fn dismiss_all_domain_panels_cancels_active_part_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_part_panel(PartPanelKind::Extrude, ToolLaunchMode::Create);
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Extrude));
    rt.dismiss_all_domain_panels(false);
    assert!(rt.active_part_panel().is_none());
}

#[test]
fn a_new_part_panel_replaces_the_tool_of_the_open_one() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    for kind in [PartPanelKind::Extrude, PartPanelKind::Thread] {
        rt.open_part_panel(kind, ToolLaunchMode::Create);
        assert_eq!(rt.active_part_panel(), Some(kind));
        let tool = rt.workspace().repl().active_tool().unwrap();
        assert_eq!(tool.command_id(), kind.slice_command_id());
    }
}
