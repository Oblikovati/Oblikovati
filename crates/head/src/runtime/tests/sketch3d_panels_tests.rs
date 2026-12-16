// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative 3D Sketch tool panel wiring, viewport picks, triad drag, and
//! Apply/OK commit execution in `DesktopRuntime` (#4303).

use super::super::DesktopRuntime;
use oblikovati_command_core::{PanelValue, ToolLaunchMode};
use oblikovati_gui::{
    DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DPanelKind, Sketch3DTriadAxis,
    Sketch3DViewportAction,
};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_starts_and_cancels_all_declarative_sketch3d_panels() {
    let _guard = super::lock_gui_runtime();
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

#[test]
fn desktop_runtime_routes_sketch3d_picks_triad_drag_and_apply_ok_commit() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    assert!(
        rt.handle_sketch3d_viewport_pick("vertex:1", [1.0, 0.0, 0.0])
            .is_none()
    );
    assert!(!rt.begin_sketch3d_triad_drag(Sketch3DTriadAxis::X, [0.0; 3]));

    rt.open_sketch3d_panel(Sketch3DPanelKind::Transform, ToolLaunchMode::Create);
    let pick = rt
        .handle_sketch3d_viewport_pick("line:10", [1.0, 2.0, 3.0])
        .expect("active panel records viewport pick");
    assert_eq!(
        pick,
        Sketch3DViewportAction::Pick {
            kind: Sketch3DPanelKind::Transform,
            entity: "line:10".into(),
            point: [1.0, 2.0, 3.0],
            pick_count: 1,
        }
    );

    assert!(rt.begin_sketch3d_triad_drag(Sketch3DTriadAxis::Xy, [1.0, 2.0, 3.0]));
    let drag = rt
        .update_sketch3d_triad_drag([4.0, 7.0, 9.0])
        .expect("triad drag emits constrained delta");
    assert_eq!(
        drag,
        Sketch3DViewportAction::TriadDrag {
            kind: Sketch3DPanelKind::Transform,
            axis: Sketch3DTriadAxis::Xy,
            delta: [3.0, 5.0, 0.0],
        }
    );
    assert_eq!(rt.end_sketch3d_triad_drag(), Some([3.0, 5.0, 0.0]));
    assert!(rt.sketch3d_triad_drag().is_some_and(|d| !d.active));

    // Apply via PropertyPanelEvent commits while keeping the panel open.
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "angle".into(),
            value: PanelValue::Expression("45 deg".into()),
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Apply,
    ));
    assert_eq!(
        rt.active_sketch3d_panel(),
        Some(Sketch3DPanelKind::Transform)
    );
    assert!(rt.shell().property_panel().is_open());

    // OK via PropertyPanelEvent commits and closes the panel.
    let _ = rt.handle_sketch3d_viewport_pick("line:11", [2.0, 0.0, 0.0]);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
}
