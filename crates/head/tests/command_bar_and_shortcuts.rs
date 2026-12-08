// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end Command Bar REPL, typing funnel, and keyboard shortcut/chord tests (ADR-0037).
use crate::files::{MemoryDocumentFiles, OwnerThreadGuids};
use oblikovati_automation::dispatch::DispatchWakeup;
use oblikovati_gui::{
    GuiAdvancedSurfacingAction, GuiCommandBarAction, GuiHoleAction, GuiOriginPlaneKind,
    GuiShellAction, GuiSketchCopyAction, GuiSketchTool,
};
use oblikovati_head::{
    DesktopDispatchOptions, DesktopObservations, DesktopOwner, HeadSketchWork, HeadWork,
};
use oblikovati_model::cmdline::CommandSeverity;
use oblikovati_session::files::FileWorkspace;
use oblikovati_viewport::{
    ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers, ViewportPhysicalKey,
};

#[derive(Clone)]
struct CmdTestWake;
impl DispatchWakeup for CmdTestWake {
    fn wake(&self) -> Result<(), String> {
        Ok(())
    }
}

type TestOwner = DesktopOwner<
    DesktopObservations,
    DesktopObservations,
    MemoryDocumentFiles,
    OwnerThreadGuids,
    DesktopObservations,
    CmdTestWake,
>;

fn new_part_owner() -> TestOwner {
    let observations = DesktopObservations::default();
    let workspace = FileWorkspace::new(observations.clone(), MemoryDocumentFiles::default());
    let mut owner = DesktopOwner::new(
        workspace,
        OwnerThreadGuids::default(),
        observations,
        "test".into(),
        CmdTestWake,
        DesktopDispatchOptions::default(),
    );
    owner.create_part_document().unwrap();
    owner
}

fn press_key(key: ViewportPhysicalKey, modifiers: ViewportModifiers) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        command: None,
        pressed: true,
        modifiers,
    })
}

#[test]
fn command_bar_repl_handles_help_status_history_clear_and_unknown_words() {
    let mut owner = new_part_owner();
    assert_eq!(
        owner
            .command_bar_action_from_gui(&GuiCommandBarAction::Submit("HELP EXTRUDE".into()))
            .unwrap(),
        None
    );
    let state = owner.gui_command_state().unwrap();
    assert!(
        state
            .command_bar
            .lines
            .iter()
            .any(|l| l.text.contains("EXTRUDE") && l.text.contains("Part"))
    );

    assert_eq!(
        owner
            .command_bar_action_from_gui(&GuiCommandBarAction::Submit("STATUS".into()))
            .unwrap(),
        None
    );
    let state = owner.gui_command_state().unwrap();
    assert!(
        state
            .command_bar
            .lines
            .iter()
            .any(|l| l.text.contains("Context: Part"))
    );

    // Bare single-letter words are rejected per ADR-0037.
    assert_eq!(
        owner
            .command_bar_action_from_gui(&GuiCommandBarAction::Submit("L".into()))
            .unwrap(),
        None
    );
    let state = owner.gui_command_state().unwrap();
    assert!(
        state.command_bar.lines.iter().any(|l| {
            l.severity == CommandSeverity::Error && l.text.contains("Unknown command")
        })
    );

    owner
        .command_bar_action_from_gui(&GuiCommandBarAction::Clear)
        .unwrap();
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .command_bar
            .lines
            .is_empty()
    );
}

#[test]
fn command_bar_inline_line_creates_real_sketch_geometry_and_supports_repeat() {
    let mut owner = new_part_owner();
    owner
        .start_sketch_on_plane_from_gui(GuiOriginPlaneKind::Xy)
        .unwrap();
    assert_eq!(
        owner
            .command_bar_action_from_gui(&GuiCommandBarAction::Submit("LINE 0,0 10,0 @0,5".into()))
            .unwrap(),
        None
    );
    let doc = owner.documents().workspace().active_document().unwrap();
    let _sketch = owner.sketch_edit().unwrap().sketch;
    let session = owner.documents().workspace().session(doc).unwrap();
    let entity_count = session.snapshot().sketches.entity_ids().len();
    assert!(
        entity_count >= 2,
        "expected LINE 0,0 10,0 @0,5 to commit at least 2 sketch entities, got {entity_count}"
    );

    // Finish active tool via empty Enter, then repeat last command (LINE) via second empty Enter.
    owner
        .command_bar_action_from_gui(&GuiCommandBarAction::Submit(String::new()))
        .unwrap();
    let repeated = owner
        .command_bar_action_from_gui(&GuiCommandBarAction::Submit(String::new()))
        .unwrap();
    assert_eq!(
        repeated,
        Some(GuiShellAction::PlaceSketchTool(GuiSketchTool::Line))
    );
}

#[test]
fn command_bar_queues_feature_dialogs_and_dispatches_surfacing_commands() {
    let mut owner = new_part_owner();
    assert_eq!(
        owner
            .command_bar_action_from_gui(&GuiCommandBarAction::Submit("EXTRUDE".into()))
            .unwrap(),
        None
    );
    let state = owner.gui_command_state().unwrap();
    assert_eq!(
        state
            .command_bar
            .pending_action
            .as_ref()
            .map(|(_, action)| action.as_ref()),
        Some(&GuiShellAction::OpenExtrude)
    );

    assert_eq!(
        owner
            .command_bar_action_from_gui(&GuiCommandBarAction::Submit("HOLE".into()))
            .unwrap(),
        None
    );
    let state = owner.gui_command_state().unwrap();
    assert_eq!(
        state
            .command_bar
            .pending_action
            .as_ref()
            .map(|(_, action)| action.as_ref()),
        Some(&GuiShellAction::Hole(GuiHoleAction::Open))
    );

    // Unified Surfacing commands resolve directly to real GuiAdvancedSurfacingAction values.
    assert_eq!(
        owner
            .command_bar_action_from_gui(&GuiCommandBarAction::Submit("SURFSKIN".into()))
            .unwrap(),
        Some(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::CreateSkin
        ))
    );
    assert_eq!(
        owner
            .command_bar_action_from_gui(&GuiCommandBarAction::Submit("CVCURVE".into()))
            .unwrap(),
        Some(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::CreateCvCurve
        ))
    );
}

#[test]
fn curated_shortcuts_echo_canonical_words_and_toggle_command_bar() {
    let mut owner = new_part_owner();
    let ctrl = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    let shift = ViewportModifiers {
        shift: true,
        ..Default::default()
    };

    // Ctrl+Z -> Undo viewport command + echoes "UNDO" to Command Bar
    let resolved = owner.resolve_shortcut(press_key(ViewportPhysicalKey::Z, ctrl));
    assert!(matches!(
        resolved,
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            command: Some(ViewportKey::Undo),
            ..
        })
    ));
    let state = owner.gui_command_state().unwrap();
    assert!(
        state
            .command_bar
            .lines
            .iter()
            .any(|l| l.severity == CommandSeverity::Echo && l.text == "UNDO")
    );

    // Ctrl+9 -> toggles Command Bar visibility sequence
    let prev_toggle = state.command_bar.toggle_request_seq;
    owner.resolve_shortcut(press_key(ViewportPhysicalKey::Alpha9, ctrl));
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .command_bar
            .toggle_request_seq,
        prev_toggle + 1
    );

    // Shift+H in Part context -> Hole action
    owner.resolve_shortcut(press_key(ViewportPhysicalKey::H, shift));
    assert_eq!(
        owner.take_shortcut_action(),
        Some(GuiShellAction::Hole(GuiHoleAction::Open))
    );

    // Shift+F in Part context -> Fillet action
    owner.resolve_shortcut(press_key(ViewportPhysicalKey::F, shift));
    assert_eq!(
        owner.take_shortcut_action(),
        Some(GuiShellAction::OpenFillet)
    );
}

#[test]
fn typing_funnel_seeds_command_bar_and_matches_multikey_chords() {
    let mut owner = new_part_owner();

    // Bare key in Part mode seeds Command Bar typing cleanly (e.g. 'w' -> WORKPLANE).
    let (consumed, action) =
        owner.funnel_command_typing(ViewportEvent::Input(ViewportInput::Text('w')));
    assert!(consumed);
    assert_eq!(action, None);
    let state = owner.gui_command_state().unwrap();
    assert_eq!(
        state
            .command_bar
            .type_seed
            .as_ref()
            .map(|(_, s)| s.as_str()),
        Some("w")
    );

    // Multi-key chord "EXT" in Part mode buffers prefix E -> EX -> matches EXTRUDE!
    let (c1, a1) = owner.funnel_command_typing(ViewportEvent::Input(ViewportInput::Text('e')));
    assert!(c1 && a1.is_none());
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .command_bar
            .active_chord_prefix,
        "E"
    );
    let (c2, a2) = owner.funnel_command_typing(ViewportEvent::Input(ViewportInput::Text('x')));
    assert!(c2 && a2.is_none());
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .command_bar
            .active_chord_prefix,
        "EX"
    );
    let (c3, a3) = owner.funnel_command_typing(ViewportEvent::Input(ViewportInput::Text('t')));
    assert!(c3 && a3.is_none());
    let state = owner.gui_command_state().unwrap();
    assert_eq!(state.command_bar.active_chord_prefix, "");
    assert_eq!(
        state
            .command_bar
            .pending_action
            .as_ref()
            .map(|(_, action)| action.as_ref()),
        Some(&GuiShellAction::OpenExtrude)
    );

    // In Sketch2D context, multi-key chord "CO" triggers Sketch Copy without colliding with Part chords.
    owner
        .start_sketch_on_plane_from_gui(GuiOriginPlaneKind::Xy)
        .unwrap();
    // Temporarily leave sketch alias empty by typing via direct command_bar / chord test:
    let action = owner
        .command_bar_action_from_gui(&GuiCommandBarAction::Submit("CO".into()))
        .unwrap();
    assert_eq!(
        action,
        Some(GuiShellAction::SketchCopy(GuiSketchCopyAction::Start))
    );
}
