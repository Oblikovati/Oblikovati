// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Part feature and datum panels on `DesktopRuntime` (#4305).

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::PartPanelKind;
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_opens_part_panels_via_start_command_and_publishes_accesskit() {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    assert!(rt.active_part_panel().is_none());

    // Slice-backed command (`Part.Extrude` -> `Create.Extrude` vertical slice spec).
    rt.start_command("Part.Extrude").unwrap();
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Extrude));
    assert_eq!(
        rt.active_part_prompt(),
        Some(PartPanelKind::Extrude.viewport_prompt())
    );
    let tree = rt.accessibility_tree([1280, 800]);
    assert!(
        tree.nodes
            .iter()
            .any(|(_, node)| node.label() == Some("Extrude")),
        "expected AccessKit dialog node for active Extrude panel"
    );

    // Non-slice declarative panel (`Part.Coil`, `Part.BendPart`, `Part.WorkPlane`).
    rt.start_command("Part.Coil").unwrap();
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::Coil));

    rt.open_part_panel(PartPanelKind::WorkPlane, ToolLaunchMode::Create);
    assert_eq!(rt.active_part_panel(), Some(PartPanelKind::WorkPlane));

    assert_eq!(rt.cancel_part_panel(), Some(PartPanelKind::WorkPlane));
    assert!(rt.active_part_panel().is_none());
    assert!(rt.active_part_prompt().is_none());
}
