// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Part feature and datum panels on `DesktopRuntime` (#4305).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::{DeclarativeGuiEvent, PartPanelKind, PropertyPanelEvent};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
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
fn all_twelve_sliceless_part_panels_commit_apply_and_ok_cleanly() {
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
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Apply,
    ));
    assert_eq!(rt.status_message, format!("Applied {}", kind.title()));
    assert_eq!(rt.active_part_panel(), Some(kind));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.status_message, format!("Committed {}", kind.title()));
    assert!(rt.active_part_panel().is_none());
    assert!(rt.shell.active_part_panel().is_none());
}

#[test]
fn viewport_clicks_populate_active_part_selectors_and_enable_ok() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_part_panel(PartPanelKind::Coil, ToolLaunchMode::Create);
    assert!(rt.shell.property_panel_mut().trigger_ok().is_none());
    push_left_viewport_click(&mut rt, [640, 400]);
    push_left_viewport_click(&mut rt, [700, 420]);
    let events = std::mem::take(&mut rt.pending_events);
    let _ = rt.route_viewport_events(&events);
    assert_eq!(rt.part_panel.picked_refs().len(), 2);
    assert_eq!(
        rt.shell.property_panel_mut().trigger_ok(),
        Some(PropertyPanelEvent::Ok)
    );
}

fn push_left_viewport_click(rt: &mut DesktopRuntime<MemoryDocumentFiles>, position: [i32; 2]) {
    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position,
        modifiers: ViewportModifiers::default(),
    }));
}

#[test]
fn on_panel_commit_ok_clears_part_panel_and_a11y_nodes() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.open_part_panel(PartPanelKind::Thread, ToolLaunchMode::Create);
    assert!(rt.pick_part_viewport_entity("body/0/face/0"));
    rt.on_panel_commit_ok("Committed Thread".into(), false);
    assert!(rt.active_part_panel().is_none());
    let tree = rt.accessibility_tree([1280, 800]);
    assert!(!tree.nodes.iter().any(|(_, n)| n.label() == Some("Thread")));
}
