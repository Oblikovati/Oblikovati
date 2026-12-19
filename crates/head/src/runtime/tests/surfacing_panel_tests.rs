// SPDX-License-Identifier: GPL-2.0-only
//! Headless runtime tests for declarative surfacing and diagnostic panels (#4304).

use super::DesktopRuntime;
use oblikovati_gui::{DeclarativeGuiEvent, SurfacingPanelKind};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_opens_every_surfacing_and_diagnostic_panel_and_clears_on_escape() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();

    for &kind in SurfacingPanelKind::ALL {
        rt.start_command(kind.command_id())
            .unwrap_or_else(|e| panic!("start_command({}) failed: {e}", kind.command_id()));
        assert_eq!(rt.active_surfacing_panel(), Some(kind));
        assert!(rt.shell().property_panel().is_open());
        let active_spec = rt.shell().property_panel().active_spec().unwrap();
        assert!(
            active_spec.command_id == kind.command_id()
                || active_spec.command_id == kind.slice_command_id(),
            "unexpected command_id {} for {:?}",
            active_spec.command_id,
            kind
        );
        assert_eq!(rt.status_message(), kind.viewport_prompt());
    }

    // Diagnostic panels remain open across step_frame (no REPL feature tool active).
    rt.start_command("Surface.ZebraAnalysis").unwrap();
    let _ = rt.step_frame([800, 600], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(
        rt.active_surfacing_panel(),
        Some(SurfacingPanelKind::ZebraAnalysis)
    );
    assert!(rt.shell().property_panel().is_open());

    // Escape closes the active surfacing/diagnostic panel.
    rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    assert_eq!(rt.active_surfacing_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
}

/// Regression for PR #4372 review: the Stitch spec has one owner, the workspace command catalog.
#[test]
fn stitch_panel_uses_the_workspace_owned_stitch_spec() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    rt.start_command(SurfacingPanelKind::Stitch.command_id())
        .unwrap();
    let spec = rt.shell().property_panel().active_spec().unwrap();
    let ids: Vec<&str> = spec
        .sections
        .iter()
        .flat_map(|s| &s.controls)
        .map(stitch_control_id)
        .collect();
    assert_eq!(spec.command_id, "Surface.Stitch");
    assert_eq!(ids, ["surfaces", "tolerance", "maintainAsSurface"]);
}

fn stitch_control_id(control: &oblikovati_command_core::PanelControlSpec) -> &str {
    use oblikovati_command_core::PanelControlSpec as C;
    match control {
        C::Selector { id, .. }
        | C::QuantityInput { id, .. }
        | C::EnumChoice { id, .. }
        | C::Toggle { id, .. }
        | C::TextInput { id, .. }
        | C::CustomView { id, .. } => id,
    }
}
