// SPDX-License-Identifier: GPL-2.0-only
//! Each word of the Command Manual starts its command, or the reply names the command (#4308).

use super::*;
use oblikovati_api::{types::BASE_ENVIRONMENT, wire::*};
use oblikovati_command_core::{CommandVocabulary, PanelValue};
use oblikovati_gui::{GuiConstraintKind, GuiJointKind};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime_with(kind: &str) -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": kind, "name": "Words"}),
    );
    rt
}

fn active_tool(rt: &Runtime) -> Option<&str> {
    rt.workspace()
        .repl()
        .active_tool()
        .map(|tool| tool.command_id())
}

#[test]
fn no_word_of_the_command_manual_is_unknown() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    let window_words = ["GetStarted.", "View.Close"];
    for spec in CommandVocabulary::default_vocabulary().entries() {
        if window_words.iter().any(|id| spec.action_id.starts_with(id)) {
            continue;
        }
        let reply = rt.submit_repl_line(spec.canonical);
        assert!(
            !reply.error.contains("unknown command"),
            "{}: {}",
            spec.canonical,
            reply.error
        );
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    }
}

/// One panel edits a curve, thus the word of a curve tool opens it with that tool chosen (#4405).
#[test]
fn a_curve_word_opens_the_curve_panel_with_its_operation() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    for (word, operation) in [
        ("TRIMCURVE", "Trim"),
        ("OFFSETCURVE", "Offset"),
        ("COMBINECURVES", "Combine"),
        ("LINETANGENT", "Line Tangent"),
    ] {
        assert_eq!(rt.submit_repl_line(word).error, "", "{word}");
        assert_eq!(active_tool(&rt), Some("Surface.EditCurve"), "{word}");
        let values = rt.workspace().repl().active_tool().unwrap().commit_values();
        assert_eq!(values["operation"], PanelValue::Choice(operation.into()));
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    }
}

/// A rebuild has a panel of its own and not the one of Edit Curve (#4405).
#[test]
fn the_word_of_a_rebuild_opens_its_own_panel() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    assert_eq!(rt.submit_repl_line("REBUILDCURVE").error, "");
    assert_eq!(active_tool(&rt), Some("Surface.RebuildCurve"));
}

#[test]
fn sketch_words_work_only_while_a_sketch_is_open() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    assert!(rt.submit_repl_line("LINE").error.contains("disabled"));
    rt.start_sketch_on_plane("XY").unwrap();
    assert_eq!(rt.submit_repl_line("LINE").error, "");
    assert_eq!(active_tool(&rt), Some("Sketch.Line"));
    rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    assert_eq!(rt.submit_repl_line("FINISHSKETCH").error, "");
    assert_eq!(rt.workspace().active_environment(), BASE_ENVIRONMENT);
    assert!(rt.submit_repl_line("LINE").error.contains("disabled"));
}

/// The name "Arc" is a sketch tool in a sketch and a surface tool outside of it (#4405).
#[test]
fn a_name_of_two_tools_starts_the_tool_of_the_environment() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    for (name, shape) in [
        ("Arc", "Arc"),
        ("Ellipse", "Ellipse"),
        ("Lines", "Line"),
        ("Line-arc", "Line-arc"),
    ] {
        assert_eq!(rt.submit_repl_line(name).error, "", "{name}");
        assert_eq!(active_tool(&rt), Some("Surface.KeypointCurve"), "{name}");
        let values = rt.workspace().repl().active_tool().unwrap().commit_values();
        assert_eq!(values["shape"], PanelValue::Choice(shape.into()));
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    }
    rt.start_sketch_on_plane("XY").unwrap();
    for (name, tool) in [("Arc", "Sketch.Arc"), ("Ellipse", "Sketch.Ellipse")] {
        assert_eq!(rt.submit_repl_line(name).error, "", "{name}");
        assert_eq!(active_tool(&rt), Some(tool), "{name}");
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    }
}

/// "Stretch" is also a sketch tool, which is disabled when no sketch is open (#4405).
#[test]
fn each_curve_edit_starts_with_its_name_and_its_operation() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    for (name, operation) in [
        ("Stretch", "Stretch"),
        ("Curve Section", "Section"),
        ("Duplicate Curve", "Duplicate"),
        ("Transform Curve", "Transform to Rails"),
        ("Project Tangent", "Project Tangent"),
    ] {
        let found = rt.workspace().repl().catalog().resolve_id_or_alias(name);
        let command = found.expect(name).id.clone();
        rt.start_command(&command).expect(name);
        assert_eq!(active_tool(&rt), Some("Surface.EditCurve"), "{name}");
        let values = rt.workspace().repl().active_tool().unwrap().commit_values();
        assert_eq!(values["operation"], PanelValue::Choice(operation.into()));
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
        rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    }
    assert_eq!(rt.submit_repl_line("Stretch").error, "");
    assert_eq!(active_tool(&rt), Some("Surface.EditCurve"));
}

#[test]
fn a_sketch_word_scales_the_selected_geometry() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    rt.start_sketch_on_plane("XY").unwrap();
    let listed = call_wire(&mut rt, METHOD_SKETCH_LIST, json!({}));
    let sketch = listed["sketches"][0]["index"].clone();
    let line = json!({"sketchIndex": sketch, "kind": "line", "points": [[1.0, 1.0], [2.0, 1.0]]});
    let line = call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line)["entityId"].clone();
    let identity = rt.workspace().sketch_at_wire_index(0).unwrap();
    let refs = [format!("sketch:{identity}/entity/{line}")];
    call_wire(&mut rt, METHOD_MODEL_SELECT, json!({"refs": refs}));
    let reply = rt.submit_repl_line("SCALE 3 0,0");
    assert_eq!((reply.error.as_str(), reply.awaiting), ("", false));
    let rows = call_wire(
        &mut rt,
        METHOD_SKETCH_ENTITIES,
        json!({"sketchIndex": sketch}),
    );
    let mut rows = rows["entities"].as_array().unwrap().iter();
    let scaled = rows.rfind(|row| row["id"] == line).unwrap();
    assert_eq!(scaled["points"], json!([[3.0, 3.0], [6.0, 3.0]]));
}

#[test]
fn undo_and_an_empty_line_that_repeats_it_change_the_document() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    for name in ["first", "second"] {
        let parameter = json!({"name": name, "expression": "10 mm"});
        call_wire(&mut rt, METHOD_PARAMETERS_ADD, parameter);
    }
    let parameters =
        |rt: &mut Runtime| call_wire(rt, METHOD_PARAMETERS_LIST, json!({})).to_string();
    let reply = rt.submit_repl_line("undo");
    assert_eq!(reply.error, "");
    assert_eq!(reply.output.unwrap()[0], "undo");
    assert!(!parameters(&mut rt).contains("second"));
    assert_eq!(rt.submit_repl_line("").error, "");
    assert!(!parameters(&mut rt).contains("first"));
    let refused = rt.submit_repl_line("REDO 3").error;
    assert!(
        refused.contains("expected no arguments, got \"3\""),
        "{refused}"
    );
}

#[test]
fn a_word_starts_the_command_of_the_open_document() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    // A drawing has a Slice view too.
    assert_eq!(rt.submit_repl_line("SLICE").error, "");
    assert_eq!(active_tool(&rt), Some("Modify.Split"));
}

#[test]
fn a_constraint_word_opens_the_window_with_its_type() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("assembly");
    let slider = GuiConstraintKind::Joint(GuiJointKind::Slider);
    // Flush is the second solution of a mate.
    for (word, expected) in [
        ("FLUSH", (GuiConstraintKind::Mate, 1)),
        ("JOINTSLIDER", (slider, 0)),
    ] {
        assert_eq!(rt.submit_repl_line(word).error, "");
        let window = rt.build_frame_commands().relationship_window;
        let draft = window.and_then(|window| window.draft).expect(word);
        assert_eq!((draft.kind, draft.solution), expected, "{word}");
    }
}

#[test]
fn local_words_write_only_to_the_command_window() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    let mut output = |line: &str| rt.submit_repl_line(line).output.unwrap().join("\n");
    assert!(output("HELP LINE").contains("Aliases"));
    assert!(output("status").contains("Environment"));
    assert!(output("PARAMETERS").contains("Parameters"));
    assert!(output("HISTORY").contains("PARAMETERS"));
    assert_eq!(output("CLEAR"), "");
}

#[test]
fn the_update_word_opens_the_dialog_and_the_sketch_word_goes_to_the_window() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("assembly");
    assert_eq!(rt.submit_repl_line("UPD").error, "");
    assert!(rt.shell().software_update().is_open());
    assert!(active_tool(&rt).is_none());
    // The window asks for the plane, thus no tool starts in the host (#4428).
    assert_eq!(rt.submit_repl_line("ASMSKETCH").error, "");
    assert!(active_tool(&rt).is_none());
}

#[test]
fn a_drawing_refuses_the_sketch_word_of_an_assembly() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("drawing");
    assert_ne!(rt.submit_repl_line("ASMSKETCH").error, "");
}

#[test]
fn the_word_and_the_shortcut_show_and_hide_the_command_window() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with("part");
    assert!(!rt.shell.command_window().is_open());
    rt.submit_repl_line("COMMANDLINE");
    assert!(rt.shell.command_window().is_open());
    // Ctrl+9 starts the command by its identity.
    rt.start_command("View.CommandWindow").expect("toggle");
    assert!(!rt.shell.command_window().is_open());
}
