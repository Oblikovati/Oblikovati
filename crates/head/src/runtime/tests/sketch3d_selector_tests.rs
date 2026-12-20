// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for per-selector pick routing, `SelectorActivated`, `CurveOnFace`, and
//! `SmoothG2`/`Bend` pick capping on declarative 3D Sketch panels (#4303).

use super::super::{
    DesktopRuntime,
    sketch3d_panels_helpers::{Sketch3DPicks, build_bend_entity_args, build_surface_curve_args},
};
use oblikovati_command_core::{SelectorKind, ToolLaunchMode};
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DPanelKind};
use oblikovati_workspace::MemoryDocumentFiles;

fn part_runtime(name: &str) -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let _ = super::call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_DOCUMENTS_CREATE,
        serde_json::json!({"type": "part", "name": name}),
    );
    rt
}

fn activate_selector(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    field_id: &str,
    kind: SelectorKind,
) {
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::SelectorActivated {
            field_id: field_id.into(),
            kind,
        },
    ));
}

#[test]
fn selector_activated_routes_intersection_picks_without_swapping_or_dropping() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("IntersectSelPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::IntersectionCurve, ToolLaunchMode::Create);
    activate_selector(&mut rt, "secondSet", SelectorKind::Face);
    let _ = rt.handle_sketch3d_viewport_pick("yz", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick("xy", [1.0, 0.0, 0.0]);
    activate_selector(&mut rt, "firstSet", SelectorKind::Face);
    let _ = rt.handle_sketch3d_viewport_pick("xz", [2.0, 0.0, 0.0]);
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks {
        all: rt.sketch3d_panels.picks(),
        by_selector: rt.sketch3d_panels.all_selector_picks(),
    };
    let args = build_surface_curve_args(0, Sketch3DPanelKind::IntersectionCurve, spec, &picks);
    assert_eq!(args.face_refs, Some(vec!["xy".into(), "yz".into()]));
    assert_eq!(rt.sketch3d_panels.selector_picks("firstSet").len(), 2);
}

#[test]
fn curve_on_face_uses_points_selector_uv_not_face_pick() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("CurveOnFacePart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::CurveOnFace, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("xy", [99.0, 88.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("pt:1", [0.25, 0.5, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("pt:2", [0.75, 0.9, 0.0]);
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks {
        all: rt.sketch3d_panels.picks(),
        by_selector: rt.sketch3d_panels.all_selector_picks(),
    };
    let args = build_surface_curve_args(0, Sketch3DPanelKind::CurveOnFace, spec, &picks);
    assert_eq!(args.face_refs, Some(vec!["xy".into()]));
    assert_eq!(args.uv, Some(vec![0.25, 0.5, 0.75, 0.9]));
}

#[test]
fn smooth_g2_replaces_capped_selector_picks_without_overflow() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SmoothCapPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::SmoothG2, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("spline:10", [0.0; 3]);
    let _ = rt.handle_sketch3d_viewport_pick("line:20", [1.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("line:21", [2.0, 0.0, 0.0]);
    activate_selector(&mut rt, "spline", SelectorKind::Edge);
    let _ = rt.handle_sketch3d_viewport_pick("spline:11", [0.0; 3]);
    assert_eq!(
        rt.sketch3d_panels.selector_picks("spline")[0].1,
        "spline:11"
    );
    assert_eq!(rt.sketch3d_panels.selector_picks("curve")[0].1, "line:21");
    assert_eq!(rt.sketch3d_panels.selector_picks("spline").len(), 1);
    assert_eq!(rt.sketch3d_panels.selector_picks("curve").len(), 1);
}

#[test]
fn bend_caps_lines_selector_to_two_most_recent_picks() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("BendCapPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    for id in ["line:1", "line:2", "line:3"] {
        let _ = rt.handle_sketch3d_viewport_pick(id, [0.0; 3]);
    }
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    let picks = Sketch3DPicks {
        all: rt.sketch3d_panels.picks(),
        by_selector: rt.sketch3d_panels.all_selector_picks(),
    };
    let bend = build_bend_entity_args(0, spec, &picks).expect("bend args");
    assert_eq!(bend.lines, Some(vec![2, 3]));
}
