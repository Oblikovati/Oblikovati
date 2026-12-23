// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Part feature and datum panels on `DesktopRuntime` (#4305).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DeclarativeGuiEvent, PartPanelKind, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;

const SLICELESS_PART_PANELS: [PartPanelKind; 12] = [
    PartPanelKind::Coil,
    PartPanelKind::Slot,
    PartPanelKind::SketchDrivenPattern,
    PartPanelKind::Rib,
    PartPanelKind::Emboss,
    PartPanelKind::Decal,
    PartPanelKind::Thread,
    PartPanelKind::BendPart,
    PartPanelKind::Mark,
    PartPanelKind::Finish,
    PartPanelKind::Unwrap,
    PartPanelKind::Ucs,
];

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

#[test]
fn all_twelve_sliceless_part_panels_refuse_apply_and_ok_without_a_feature_slice() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    for kind in SLICELESS_PART_PANELS {
        verify_single_sliceless_commit(&mut rt, kind);
    }
}

fn verify_single_sliceless_commit(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    kind: PartPanelKind,
) {
    rt.start_command(kind.command_id()).unwrap();
    assert_eq!(rt.shell.active_part_panel(), Some(kind));
    for event in [PropertyPanelEvent::Apply, PropertyPanelEvent::Ok] {
        rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(event));
        assert!(
            rt.status_message.contains("has no FeatureSlice"),
            "{kind:?}: expected a refusal, got {:?}",
            rt.status_message
        );
        assert_eq!(rt.active_part_panel(), Some(kind));
        assert_eq!(rt.shell.active_part_panel(), Some(kind));
    }
    assert_eq!(rt.cancel_part_panel(), Some(kind));
}

#[test]
fn on_panel_commit_ok_clears_part_panel_and_a11y_nodes() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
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
fn open_sliceless_part_panel_dismisses_prior_repl_tool() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_part_panel(PartPanelKind::Extrude, ToolLaunchMode::Create);
    assert!(rt.workspace().repl().active_tool().is_some());
    rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Thread));
    assert!(rt.workspace().repl().active_tool().is_none());
    let err = rt.commit_part_panel(false).unwrap_err();
    assert!(err.contains("no FeatureSlice"), "unexpected err: {err}");
}
