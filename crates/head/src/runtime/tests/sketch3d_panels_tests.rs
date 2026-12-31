// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative 3D Sketch tool panel wiring, viewport picks, triad drag, and
//! Apply/OK commit execution in `DesktopRuntime` (#4303).

use super::super::DesktopRuntime;
use oblikovati_command_core::{PanelControlSpec, PanelValue, ToolLaunchMode};
use oblikovati_gui::{
    DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DPanelKind, Sketch3DTriadAxis,
    Sketch3DViewportAction,
};
use oblikovati_workspace::MemoryDocumentFiles;

#[test]
fn desktop_runtime_starts_and_cancels_all_declarative_sketch3d_panels() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("AllPanelsPart");
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(rt.active_sketch3d_prompt(), None);

    // Project to 3D Sketch needs an open 2D sketch; `planar_projection_tests` start and cancel it.
    let in_3d = |kind: &&Sketch3DPanelKind| **kind != Sketch3DPanelKind::ProjectTo3DSketch;
    for &kind in Sketch3DPanelKind::ALL.iter().filter(in_3d) {
        rt.start_command(kind.command_id())
            .expect("start_command opens declarative 3D sketch panel");
        assert_eq!(rt.active_sketch3d_panel(), Some(kind));
        assert_eq!(rt.active_sketch3d_prompt(), Some(kind.prompt()));
        // 3D Transform has a toolbar in the view.
        let has_panel = kind != Sketch3DPanelKind::Transform;
        assert_eq!(rt.shell().property_panel().is_open(), has_panel, "{kind:?}");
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

    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    let pick = rt
        .handle_sketch3d_viewport_pick("line:10", [1.0, 2.0, 3.0])
        .expect("active panel records viewport pick");
    assert_eq!(
        pick,
        Sketch3DViewportAction::Pick {
            kind: Sketch3DPanelKind::Bend,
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
            kind: Sketch3DPanelKind::Bend,
            axis: Sketch3DTriadAxis::Xy,
            delta: [3.0, 5.0, 0.0],
        }
    );
    assert_eq!(rt.end_sketch3d_triad_drag(), Some([3.0, 5.0, 0.0]));
    assert!(rt.sketch3d_triad_drag().is_some_and(|d| !d.active));

    // Without a part nothing can be committed, thus Apply and OK keep the panel and tell why.
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::FieldChanged {
            field_id: "radius".into(),
            value: PanelValue::Expression("4 mm".into()),
        },
    ));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Apply,
    ));
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Bend));
    assert!(rt.shell().property_panel().is_open());

    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert!(rt.shell().property_panel().is_open());
    assert!(rt.status_message().contains("needs a part"));
}

#[test]
fn desktop_runtime_commits_sketch3d_panel_entities_into_active_part_workspace() {
    use oblikovati_api::wire::{
        EnumerateEntities3DResult, METHOD_SKETCH3_D_ENTITIES, Sketch3DArgs,
    };

    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let mut guids = super::DesktopGuidSource::default();
    rt.workspace_mut()
        .create_document(
            oblikovati_foundation::DocumentKind::Part,
            "S3dPanelPart",
            "0.170.0",
            &mut guids,
        )
        .expect("create part");

    rt.start_command("Sketch3D.Line").expect("open 3D Line");
    assert_eq!(
        rt.shell().active_sketch3d_panel(),
        Some(Sketch3DPanelKind::Line)
    );
    queue_s3d_pick_and_triad_drag(&mut rt);
    let _ = rt.step_frame([1280, 800], [1.0, 1.0], 0.016).expect("step");
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));

    let req = serde_json::to_vec(&Sketch3DArgs { sketch_index: 0 }).unwrap();
    let raw = rt
        .dispatch_wire(METHOD_SKETCH3_D_ENTITIES, &req, &mut || Err("none".into()))
        .expect("sketch3d.entities");
    let ents: EnumerateEntities3DResult = serde_json::from_slice(&raw).unwrap();
    assert!(ents.entities.unwrap_or_default().len() >= 3);
}

fn queue_s3d_pick_and_triad_drag(rt: &mut DesktopRuntime<MemoryDocumentFiles>) {
    use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
    let shift = ViewportModifiers {
        shift: true,
        ..Default::default()
    };
    for input in [
        ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: [500, 400],
            modifiers: ViewportModifiers::default(),
        },
        ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: [500, 400],
            modifiers: shift,
        },
        ViewportInput::Motion {
            position: [580, 360],
            modifiers: shift,
        },
        ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: [580, 360],
            modifiers: ViewportModifiers::default(),
        },
    ] {
        rt.push_viewport_event(ViewportEvent::Input(input));
    }
}

#[test]
fn sketch3d_basic_entity_payload_builds_line_arc_and_circle() {
    use super::super::sketch3d_panels_helpers::{Sketch3DPicks, basic_entity_payload};
    let spec = Sketch3DPanelKind::Circle.panel_spec(ToolLaunchMode::Create);
    let p0 = [1.0, 2.0, 3.0];
    let points = vec![p0, [2.0, 2.0, 3.0], [1.0, 3.0, 3.0]];
    let named = |points: &[[f64; 3]]| -> Vec<([f64; 3], String)> {
        points
            .iter()
            .map(|at| (*at, "vertex:a".to_owned()))
            .collect()
    };
    let raw = named(&points);
    let by_sel = std::collections::BTreeMap::from([("points".into(), raw)]);
    let picks = Sketch3DPicks::new(&by_sel);
    let line = basic_entity_payload(Sketch3DPanelKind::Line, &spec, &picks, [0.0; 3]).unwrap();
    assert_eq!((line.0, line.1), ("line", points[..2].to_vec()));
    let arc = basic_entity_payload(Sketch3DPanelKind::Arc, &spec, &picks, [0.0; 3]).unwrap();
    assert_eq!((arc.0, arc.1), ("arc", points.clone()));
    let cir = basic_entity_payload(Sketch3DPanelKind::Circle, &spec, &picks, [0.0; 3]).unwrap();
    assert_eq!(
        (cir.0, cir.1, cir.2.as_str()),
        ("circle", vec![p0], "10 mm")
    );
    // One point is not sufficient, but a drag of the triad can give the end of a line.
    let raw = named(&points[..1]);
    let by_sel = std::collections::BTreeMap::from([("points".into(), raw)]);
    let picks = Sketch3DPicks::new(&by_sel);
    let payload = |kind, delta| basic_entity_payload(kind, &spec, &picks, delta);
    let dragged = payload(Sketch3DPanelKind::Line, [1.0, 0.0, 0.0]).unwrap();
    assert_eq!(dragged.1, points[..2].to_vec());
    for kind in [
        Sketch3DPanelKind::Line,
        Sketch3DPanelKind::Arc,
        Sketch3DPanelKind::Spline,
    ] {
        let refused = payload(kind, [0.0; 3]).unwrap_err();
        assert!(refused.contains("got 1 points (expected >= "), "{refused}");
    }
}

#[test]
fn opening_sketch3d_panel_clears_unclosed_assembly_panel_for_edits_and_commit() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    rt.open_assembly_panel(
        oblikovati_gui::AssemblyPanelKind::Replace,
        ToolLaunchMode::Create,
    );
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    assert_eq!(rt.active_assembly_panel(), None);
    let edit = PropertyPanelEvent::FieldChanged {
        field_id: "radius".into(),
        value: PanelValue::Expression("4 mm".into()),
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(edit));
    assert!(rt.status_message().contains("updated radius"));
    // The 3D sketch tool gets the OK, not the assembly panel that was open before.
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert!(rt.status_message().contains("needs a part"));
}

pub(super) fn part_runtime(name: &str) -> DesktopRuntime<MemoryDocumentFiles> {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").expect("runtime");
    let mut guids = super::DesktopGuidSource::default();
    rt.workspace_mut()
        .create_document(
            oblikovati_foundation::DocumentKind::Part,
            name,
            "0.170.0",
            &mut guids,
        )
        .expect("create part");
    rt
}

pub(super) fn send_panel_field(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    field: &str,
    value: PanelValue,
) {
    let ev = PropertyPanelEvent::FieldChanged {
        field_id: field.into(),
        value,
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(ev));
}

fn active_diag_count(rt: &DesktopRuntime<MemoryDocumentFiles>) -> usize {
    rt.shell()
        .property_panel()
        .active_spec()
        .expect("open spec")
        .diagnostics
        .len()
}

fn selector_id_and_count(
    control: &oblikovati_command_core::PanelControlSpec,
) -> Option<(String, usize)> {
    match control {
        oblikovati_command_core::PanelControlSpec::Selector {
            id, selected_count, ..
        } => Some((id.clone(), *selected_count)),
        _ => None,
    }
}

fn active_selector_count(rt: &DesktopRuntime<MemoryDocumentFiles>) -> usize {
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .find_map(selector_id_and_count)
        .expect("selector control")
        .1
}

fn all_selector_counts(rt: &DesktopRuntime<MemoryDocumentFiles>) -> Vec<usize> {
    let spec = rt.shell().property_panel().active_spec().expect("spec");
    spec.sections
        .iter()
        .flat_map(|s| &s.controls)
        .filter_map(selector_id_and_count)
        .map(|(_, count)| count)
        .collect()
}

#[test]
fn domain_panels_and_repl_tools_symmetrically_cancel_sketch3d_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SymIsoPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    rt.open_assembly_panel(
        oblikovati_gui::AssemblyPanelKind::Replace,
        ToolLaunchMode::Create,
    );
    assert_eq!(rt.active_sketch3d_panel(), None);
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    rt.open_drawing_panel(
        oblikovati_gui::DrawingPanelKind::BaseView,
        ToolLaunchMode::Create,
    );
    assert_eq!(rt.active_sketch3d_panel(), None);
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    rt.start_command("Create.Revolve").expect("start repl tool");
    assert_eq!(rt.active_sketch3d_panel(), None);
}

#[test]
fn command_window_repl_launch_and_fallback_dismiss_sketch3d_panel() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("CmdWinDismissPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    let submit = DeclarativeGuiEvent::SubmitCommandLine("Create.Revolve".into());
    rt.handle_gui_event(&submit);
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert!(rt.workspace().repl().active_tool().is_some());
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    rt.execute_command_line_fallback("Create.Revolve")
        .expect("fallback repl launch");
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert!(rt.workspace().repl().active_tool().is_some());
}

#[test]
fn editing_sketch3d_field_clears_diagnostics_only_on_valid_edit() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("DiagResetPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::EquationCurve, ToolLaunchMode::Create);
    send_panel_field(&mut rt, "xExpr", PanelValue::Text(String::new()));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(active_diag_count(&rt), 1);
    send_panel_field(&mut rt, "unknown_field", PanelValue::Text("x".into()));
    assert_eq!(active_diag_count(&rt), 1);
    send_panel_field(&mut rt, "xExpr", PanelValue::Text("t".into()));
    assert_eq!(active_diag_count(&rt), 0);
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    assert_eq!(rt.active_sketch3d_panel(), None);
}

#[test]
fn an_equation_curve_opens_with_the_coordinate_system_of_its_last_use() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("SystemPart");
    let names = |rt: &DesktopRuntime<MemoryDocumentFiles>| {
        let spec = rt.shell.property_panel().active_spec().unwrap();
        let controls = spec.sections.iter().flat_map(|part| &part.controls);
        let names = controls.filter_map(|control| match control {
            PanelControlSpec::TextInput { label, .. } => Some(label.clone()),
            _ => None,
        });
        names.collect::<Vec<_>>()
    };
    rt.open_sketch3d_panel(Sketch3DPanelKind::EquationCurve, ToolLaunchMode::Create);
    assert_eq!(names(&rt), ["x(t)", "y(t)", "z(t)", "tmin", "tmax"]);
    send_panel_field(
        &mut rt,
        "coordinateSystem",
        PanelValue::Choice("Spherical".into()),
    );
    let spherical = ["r(t)", "\u{3C6}(t)", "\u{3B8}(t)", "tmin", "tmax"];
    assert_eq!(names(&rt), spherical);
    assert!(rt.cancel_sketch3d_panel());
    rt.open_sketch3d_panel(Sketch3DPanelKind::EquationCurve, ToolLaunchMode::Create);
    assert_eq!(names(&rt), spherical);
}

#[test]
fn sketch3d_commit_error_preserves_state_and_pick_syncs_selector() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ErrStatePart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Circle, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("vertex:1", [1.0, 2.0, 3.0]);
    send_panel_field(&mut rt, "radius", PanelValue::Expression("-5 mm".into()));
    assert!(rt.begin_sketch3d_triad_drag(Sketch3DTriadAxis::X, [0.0; 3]));
    assert!(rt.commit_sketch3d_panel(false).is_none());
    assert_eq!(active_diag_count(&rt), 1);
    assert_eq!(rt.sketch3d_panels.picks().len(), 1);
    assert_eq!(rt.sketch3d_panels.field("radius"), Some("-5 mm"));
    assert!(rt.sketch3d_triad_drag().is_some());
    let _ = rt.handle_sketch3d_viewport_pick("vertex:2", [2.0, 0.0, 0.0]);
    assert_eq!(active_diag_count(&rt), 0);
    assert_eq!(active_selector_count(&rt), 2);
}

fn assert_multi_selector_panel_picks(kind: Sketch3DPanelKind, pick_n: usize, expected: &[usize]) {
    let mut rt = part_runtime("MultiSelPart");
    rt.open_sketch3d_panel(kind, ToolLaunchMode::Create);
    for i in 0..pick_n {
        let _ = rt.handle_sketch3d_viewport_pick(&format!("ent:{i}"), [i as f64, 0.0, 0.0]);
    }
    assert_eq!(all_selector_counts(&rt), expected, "{kind:?} counts");
    let panel = rt.shell_mut().property_panel_mut();
    assert!(panel.active_spec().expect("spec").is_valid(), "{kind:?}");
    assert!(panel.trigger_ok().is_some(), "{kind:?} OK enabled");
    assert!(panel.trigger_apply().is_some(), "{kind:?} Apply enabled");
}

#[test]
fn multi_selector_sketch3d_panels_route_picks_and_enable_ok_apply() {
    let _guard = super::lock_gui_runtime();
    assert_multi_selector_panel_picks(Sketch3DPanelKind::SmoothG2, 2, &[1, 1]);
    assert_multi_selector_panel_picks(Sketch3DPanelKind::CurveOnFace, 3, &[1, 2]);
    assert_multi_selector_panel_picks(Sketch3DPanelKind::SilhouetteCurve, 2, &[1, 1, 0]);
    assert_multi_selector_panel_picks(Sketch3DPanelKind::IntersectionCurve, 2, &[1, 1]);
    assert_multi_selector_panel_picks(Sketch3DPanelKind::ProjectToSurface, 2, &[1, 1, 0]);
}

#[test]
fn apply_resets_sketch3d_selector_counts_and_rearms_first_selector() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ApplyResetPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Line, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("v:1", [0.0, 0.0, 0.0]);
    let _ = rt.handle_sketch3d_viewport_pick("v:2", [2.0, 0.0, 0.0]);
    assert_eq!(active_selector_count(&rt), 2);
    assert!(rt.commit_sketch3d_panel(true).is_some());
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Line));
    assert_eq!(active_selector_count(&rt), 0);
    assert_eq!(
        rt.shell().property_panel().active_selector(),
        Some("points")
    );
}

#[test]
fn repl_sync_clears_sketch3d_shell_tag_on_valid_repl_tool() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ReplSyncPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    assert_eq!(
        rt.shell().active_sketch3d_panel(),
        Some(Sketch3DPanelKind::Bend)
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "Create.Revolve".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(rt.shell().active_sketch3d_panel(), None);
    assert!(rt.shell().property_panel().is_open());
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(
        PropertyPanelEvent::Cancel,
    ));
    assert!(!rt.shell().property_panel().is_open());
}

#[test]
fn repl_typo_keeps_sketch3d_panel_open_while_fallback_none_tool_dismisses() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("ReplTypoPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Bend, ToolLaunchMode::Create);
    rt.handle_gui_event(&DeclarativeGuiEvent::SubmitCommandLine(
        "NotACommand".into(),
    ));
    assert_eq!(rt.active_sketch3d_panel(), Some(Sketch3DPanelKind::Bend));
    assert!(rt.shell().property_panel().is_open());
    rt.execute_command_line_fallback("")
        .expect("empty fallback succeeds with no active tool");
    assert_eq!(rt.active_sketch3d_panel(), None);
    assert_eq!(rt.shell().active_sketch3d_panel(), None);
    assert!(!rt.shell().property_panel().is_open());
}

#[test]
fn dimension_panel_preserves_status_prompt_across_edits_and_picks() {
    let _guard = super::lock_gui_runtime();
    let mut rt = part_runtime("DimPromptPart");
    rt.open_sketch3d_panel(Sketch3DPanelKind::Dimension, ToolLaunchMode::Create);
    let _ = rt.handle_sketch3d_viewport_pick("line:1", [0.0, 0.0, 0.0]);
    assert_eq!(rt.status_message(), "Select geometry to dimension");
    let edit = PropertyPanelEvent::FieldChanged {
        field_id: "expression".into(),
        value: PanelValue::Expression("10 mm".into()),
    };
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(edit));
    assert_eq!(rt.status_message(), "Select geometry to dimension");
}
