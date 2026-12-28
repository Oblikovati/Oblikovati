// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for contextual Shape Generator (Analysis) ribbon mode and panels (#4432).

use super::super::tests::{call_wire, lock_gui_runtime};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use oblikovati_gui::{GuiAuthoringContext, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

#[test]
fn shape_generator_mode_constraints_mesh_view_and_finish_round_trip() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, json!({"type": "part"}));
    rt.start_command("Part.ShapeGenerator").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::ShapeGenerator
    );
    rt.start_command("Analysis.Fixed").unwrap();
    assert_eq!(
        rt.shell()
            .property_panel()
            .active_spec()
            .map(|s| s.title.as_str()),
        Some("Fixed Constraint")
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.shell().property_panel().is_open());
    rt.start_command("Analysis.MeshView").unwrap();
    assert!(rt.build_frame_commands().shape_generator_mesh_view);
    rt.start_command("Part.FinishAnalysis").unwrap();
    assert_eq!(
        rt.build_frame_commands().authoring,
        GuiAuthoringContext::Part
    );
    assert!(!rt.build_frame_commands().shape_generator_mesh_view);
}
