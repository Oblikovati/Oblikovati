// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for contextual Freeform ribbon mode, display toggles, and command panels (#4432).

use super::super::tests::{call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use oblikovati_gui::{GuiAuthoringContext, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

#[test]
fn freeform_ribbon_mode_toggles_and_panels_round_trip() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Freeform.EditForm").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Freeform
    );
    assert_eq!(
        rt.shell()
            .property_panel()
            .active_spec()
            .map(|s| s.title.as_str()),
        Some("Edit Form")
    );
    rt.start_command("Freeform.ToggleSmooth").unwrap();
    assert!(!rt.build_frame_commands().freeform_smooth_display());
    rt.start_command("Freeform.ToggleTranslucent").unwrap();
    assert!(rt.build_frame_commands().freeform_display.translucent);
    rt.start_command("Freeform.SelectThrough").unwrap();
    assert!(!rt.build_frame_commands().freeform_display.select_through);
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Freeform
    );
    rt.start_command("Freeform.Finish").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Part
    );
}
