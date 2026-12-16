// SPDX-License-Identifier: GPL-2.0-only
//! Headless ImGui render coverage for Assembly dialogs and Model Browser trees.
#[path = "assembly_dialogs_render/fixtures.rs"]
mod fixtures;

use fixtures::{
    assembly_request, browser_constraint_state, conflict_recover_state, constraint_state,
    joint_state, part_request, sample_assembly_browser,
};
use oblikovati_gui::declarative::view_models::{
    GuiAssemblyConstraintTab as AssemblyConstraintTab,
    GuiAssemblyMirrorPlane as AssemblyMirrorPlane, GuiJointDialogTab as JointDialogTab,
};
use oblikovati_gui::*;
use std::sync::Mutex;

static GUI_LOCK: Mutex<()> = Mutex::new(());

fn with_engine(run: impl FnOnce(&mut GuiFrameEngine)) {
    let _guard = GUI_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let mut engine = GuiFrameEngine::new().expect("headless GuiFrameEngine");
    run(&mut engine);
}

fn render(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    events: Vec<GuiInputEvent>,
) -> GuiFrameOutput {
    request.events = events;
    let out = engine
        .frame(request)
        .expect("headless GuiFrameEngine frame");
    assert!(!out.accessible_widgets.is_empty());
    out
}

fn widget_center(output: &GuiFrameOutput, label: &str) -> [f32; 2] {
    let widget = output
        .accessible_widgets
        .iter()
        .rfind(|w| w.label == label)
        .or_else(|| {
            output
                .accessible_widgets
                .iter()
                .rfind(|w| w.label.starts_with(label))
        })
        .unwrap_or_else(|| panic!("expected accessible widget {label:?}"));
    [
        (widget.bounds[0] + widget.bounds[2]) * 0.5,
        (widget.bounds[1] + widget.bounds[3]) * 0.5,
    ]
}

fn click(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    output: &GuiFrameOutput,
    label: &str,
    button: GuiPointerButton,
) -> GuiFrameOutput {
    let pos = widget_center(output, label);
    render(engine, request, vec![GuiInputEvent::PointerMoved(pos)]);
    for pressed in [true, false] {
        render(
            engine,
            request,
            vec![GuiInputEvent::PointerButton { button, pressed }],
        );
    }
    render(engine, request, Vec::new())
}

fn click_left(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    output: &GuiFrameOutput,
    label: &str,
) -> GuiFrameOutput {
    click(engine, request, output, label, GuiPointerButton::Left)
}

#[test]
fn assembly_constraint_dialog_renders_tabs_and_auxiliary_dialogs() {
    with_engine(|engine| {
        let mut req = assembly_request(sample_assembly_browser());
        for (tab, idx) in [
            (AssemblyConstraintTab::Assembly, 0),
            (AssemblyConstraintTab::Assembly, 1),
            (AssemblyConstraintTab::Assembly, 2),
            (AssemblyConstraintTab::Assembly, 3),
            (AssemblyConstraintTab::Assembly, 4),
            (AssemblyConstraintTab::Motion, 0),
            (AssemblyConstraintTab::Motion, 1),
            (AssemblyConstraintTab::Transitional, 0),
            (AssemblyConstraintTab::ConstraintSet, 0),
        ] {
            req.commands.assembly_constraint = Some(constraint_state(tab, idx));
            let out = render(engine, &mut req, Vec::new());
            assert!(out.accessible_widgets.iter().any(|w| w.label == "OK"));
        }
    });
}

#[test]
fn assembly_constraint_conflict_and_recover_stages_render() {
    with_engine(|engine| {
        let mut req = assembly_request(sample_assembly_browser());
        for (kind, stage) in [
            (
                GuiConflictKind::SingleRelationship,
                GuiRecoverStage::Identify,
            ),
            (
                GuiConflictKind::MultiFaceRelationships,
                GuiRecoverStage::Examine,
            ),
            (
                GuiConflictKind::UnsuppressInconsistent,
                GuiRecoverStage::Treat,
            ),
        ] {
            req.commands.assembly_constraint = Some(conflict_recover_state(kind, stage));
            assert!(
                render(engine, &mut req, Vec::new())
                    .accessible_widgets
                    .len()
                    > 5
            );
        }
    });
}

#[test]
fn assembly_joint_dialog_renders_tabs_and_auxiliary_dialogs() {
    with_engine(|engine| {
        let mut req = assembly_request(sample_assembly_browser());
        for (tab, kind) in [
            (JointDialogTab::Joint, GuiJointConflictKind::PlaceOrEdit),
            (JointDialogTab::Limits, GuiJointConflictKind::ProtectLocked),
            (
                JointDialogTab::Joint,
                GuiJointConflictKind::UnsuppressConflicting,
            ),
        ] {
            req.commands.assembly_joint = Some(joint_state(tab, kind));
            let out = render(engine, &mut req, Vec::new());
            assert!(out.accessible_widgets.iter().any(|w| w.label == "Joint"));
        }
    });
}

#[test]
fn assembly_mirror_dialog_renders_status_and_file_names_stages() {
    with_engine(|engine| {
        let mut req = assembly_request(sample_assembly_browser());
        let out = render(engine, &mut req, Vec::new());
        let _ = click_left(engine, &mut req, &out, "Mirror");
        req.commands.assembly_mirror_pick = Some(GuiAssemblyMirrorPick {
            document: 1,
            generation: 1,
            seq: 1,
            occurrence_path: vec![(1, 1, 0)],
            occurrence_name: "Bracket:1".into(),
            component: "Bracket.opd".into(),
        });
        let out = render(engine, &mut req, Vec::new());
        let out = click_left(engine, &mut req, &out, "Options >>");
        let out = click_left(engine, &mut req, &out, AssemblyMirrorPlane::Yz.label());
        let out = click_left(engine, &mut req, &out, "Next");
        assert!(
            out.accessible_widgets
                .iter()
                .any(|w| w.label == "Return to Selection")
        );
        let out = click_left(engine, &mut req, &out, "Return to Selection");
        assert!(out.accessible_widgets.iter().any(|w| w.label == "Next"));
    });
}

#[test]
fn assembly_pattern_dialog_renders_all_three_modes() {
    with_engine(|engine| {
        let mut req = assembly_request(sample_assembly_browser());
        let out = render(engine, &mut req, Vec::new());
        let _ = click_left(engine, &mut req, &out, "Pattern");
        req.commands.assembly_pattern_active = true;
        req.commands.assembly_pattern_pick = Some(GuiAssemblyPatternPick {
            document: 1,
            generation: 1,
            seq: 1,
            occurrence_path: vec![(1, 1, 0)],
            occurrence_name: "Bracket:1".into(),
            component: "Bracket.opd".into(),
        });
        req.commands.assembly_pattern_preview = Some(GuiAssemblyPatternPreview {
            highlighted_origin_rows: vec![3],
            circular_arrow: None,
        });
        let out = render(engine, &mut req, Vec::new());
        let out = click_left(engine, &mut req, &out, "Rectangular");
        let out = click_left(engine, &mut req, &out, "Circular");
        assert!(out.accessible_widgets.iter().any(|w| w.label == "Circular"));
    });
}

#[test]
fn simplify_dialog_renders_part_and_assembly_controls() {
    with_engine(|engine| {
        let mut req = part_request();
        let out = render(engine, &mut req, Vec::new());
        let out = click_left(engine, &mut req, &out, "Simplify");
        assert!(out.accessible_widgets.iter().any(|w| w.label == "Preset"));
    });
    with_engine(|engine| {
        let mut req = assembly_request(sample_assembly_browser());
        let out = render(engine, &mut req, Vec::new());
        let mut out = click_left(engine, &mut req, &out, "Simplify");
        out = click_left(engine, &mut req, &out, "v Output");
        for section in [
            "Input",
            "Replace with Envelopes",
            "Exclude Components",
            "Remove Features",
            "Advanced Properties",
        ] {
            out = click_left(engine, &mut req, &out, &format!("> {section}"));
            out = click_left(engine, &mut req, &out, &format!("v {section}"));
        }
        assert!(out.accessible_widgets.iter().any(|w| w.label == "Preset"));
    });
}

#[test]
fn assembly_browser_renders_occurrences_and_relationships() {
    with_engine(|engine| {
        let mut req = assembly_request(sample_assembly_browser());
        req.commands.assembly_constraint = Some(browser_constraint_state());
        let _ = render(engine, &mut req, Vec::new());
        let out = render(engine, &mut req, Vec::new());
        let out = click(engine, &mut req, &out, "Bracket:1", GuiPointerButton::Right);
        assert!(out.accessible_widgets.len() > 5);
    });
}
