// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative 3D Sketch tool panel wiring in `DesktopRuntime` (#4303).

use super::super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_starts_and_cancels_all_declarative_sketch3d_panels() {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(rt.active_sketch3d_prompt(), None);

    for &kind in Sketch3DPanelKind::ALL {
        rt.start_command(kind.command_id())
            .expect("start_command opens declarative 3D sketch panel");
        assert_eq!(rt.active_sketch3d_panel(), Some(kind));
        assert_eq!(rt.active_sketch3d_prompt(), Some(kind.prompt()));
        assert!(rt.shell().property_panel().is_open());
    }

    rt.start_command("Sketch3D.Helix")
        .expect("catalog alias resolves to HelicalCurve");
    assert_eq!(
        rt.active_sketch3d_panel(),
        Some(Sketch3DPanelKind::HelicalCurve)
    );

    assert!(rt.cancel_sketch3d_panel());
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
    assert!(!rt.cancel_sketch3d_panel());

    rt.open_sketch3d_panel(
        Sketch3DPanelKind::Bend,
        ToolLaunchMode::Edit {
            target_id: oblikovati_foundation::FeatureId::new(42).expect("id"),
        },
    );
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Bend));
    assert!(rt.shell().property_panel().is_open());
}
