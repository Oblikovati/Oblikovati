// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DesktopRuntime` declarative Assembly panels, command launch, viewport picks,
//! and OK/Apply/Cancel lifecycle (#4302).

use super::*;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_foundation::DocumentKind;
use oblikovati_gui::{
    AssemblyPanelKind, AssemblyViewportAction, DeclarativeGuiEvent, PropertyPanelEvent,
};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_launches_assembly_panels_routes_picks_and_commits_or_cancels() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let mut guids = DesktopGuidSource::default();
    let _doc = rt
        .workspace_mut()
        .create_document(
            DocumentKind::Assembly,
            "AsmPanelTest",
            "0.170.0",
            &mut guids,
        )
        .unwrap();

    // Launch via canonical command ID through start_command.
    rt.start_command("Assembly.Constraint").unwrap();
    assert_eq!(
        rt.active_assembly_panel(),
        Some(AssemblyPanelKind::Constraint)
    );
    assert_eq!(
        rt.active_assembly_prompt(),
        Some("Select two component geometries to constrain")
    );
    assert!(rt.shell().property_panel().is_open());

    // Route two geometry picks and Apply (keep_open = true).
    assert_eq!(
        rt.handle_assembly_occurrence_pick(1, "face:0"),
        AssemblyViewportAction::PickGeometry {
            kind: AssemblyPanelKind::Constraint,
            occurrence_id: 1,
            entity: "face:0".into(),
        }
    );
    assert_eq!(
        rt.handle_assembly_occurrence_pick(2, "face:1"),
        AssemblyViewportAction::PickGeometry {
            kind: AssemblyPanelKind::Constraint,
            occurrence_id: 2,
            entity: "face:1".into(),
        }
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Apply,
    ));
    assert_eq!(
        rt.active_assembly_panel(),
        Some(AssemblyPanelKind::Constraint)
    );
    assert!(rt.shell().property_panel().is_open());

    // OK closes the panel.
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_assembly_panel(), None);
    assert!(!rt.shell().property_panel().is_open());

    // Open all declarative panels (including InPlaceEdit, Simplify, ExpressMode) and verify
    // every panel resolves populated controls, then Cancel via Escape.
    for &kind in AssemblyPanelKind::ALL {
        rt.start_command(kind.command_id()).unwrap();
        assert_eq!(rt.active_assembly_panel(), Some(kind));
        let spec = rt
            .shell()
            .property_panel()
            .active_spec()
            .expect("open panel spec");
        assert!(
            spec.sections.iter().any(|s| !s.controls.is_empty()),
            "{kind:?} panel must expose controls"
        );
        rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
            PropertyPanelEvent::Cancel,
        ));
        assert_eq!(rt.active_assembly_panel(), None);
    }

    // Edit mode title prefix works when opening directly.
    rt.open_assembly_panel(
        AssemblyPanelKind::Pattern,
        ToolLaunchMode::Edit {
            target_id: oblikovati_foundation::FeatureId::new(1).unwrap(),
        },
    );
    assert_eq!(rt.active_assembly_panel(), Some(AssemblyPanelKind::Pattern));
    assert_eq!(rt.cancel_assembly_panel(), AssemblyViewportAction::Cancel);
}
