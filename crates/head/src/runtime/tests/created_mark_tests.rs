// SPDX-License-Identifier: GPL-2.0-only
//! The marks of the relations that come into the open sketch while the user works in it (#4430).

use super::{
    call_wire,
    sketch_marks_tests::{center, click_mark, mark},
    sketch_tool_input_tests::{Runtime, click, frame, open_sketch, pixel, press},
    viewport_menu_tests::{choose, right_click},
};
use oblikovati_api::wire::*;
use oblikovati_gui::GuiShellAction;
use oblikovati_viewport::ViewportPhysicalKey;
use serde_json::json;

fn add_line(rt: &mut Runtime, points: [[f64; 2]; 2]) {
    let line = json!({"sketchIndex": 0, "kind": "line", "points": points});
    call_wire(rt, METHOD_SKETCH_ADD_ENTITY, line);
    frame(rt);
}

fn texts(rt: &Runtime) -> Vec<String> {
    let glyphs = rt.build_frame_commands().constraint_glyphs.into_iter();
    glyphs.map(|glyph| glyph.text).collect()
}

/// The relation that the application makes with the new line.
fn level_line() -> Runtime {
    let mut rt = open_sketch();
    frame(&mut rt);
    add_line(&mut rt, [[1.0, 1.0], [4.0, 1.0]]);
    rt
}

#[test]
fn a_new_relation_shows_its_mark_until_the_user_hides_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_line();
    assert_eq!(texts(&rt), ["H"]);
    assert!(!rt.build_frame_commands().sketch_constraints_shown);
    let level = center(mark(&rt, "H"));
    right_click(&mut rt, level);
    choose(&mut rt, "Hide");
    assert_eq!(texts(&rt), Vec::<String>::new());
    add_line(&mut rt, [[1.0, 2.0], [1.0, 4.0]]);
    assert_eq!(texts(&rt), ["V"], "only the mark of the newest line");
}

/// `sketch/constraint-glyph-hover`: the user selects a mark, and opens the menu on a free place.
#[test]
fn hide_on_a_free_place_hides_only_the_selected_mark() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_line();
    add_line(&mut rt, [[1.0, 2.0], [1.0, 4.0]]);
    let free = pixel(&rt, [-2.0, -2.0]);
    let level = mark(&rt, "H");
    click_mark(&mut rt, level);
    right_click(&mut rt, free);
    choose(&mut rt, "Hide");
    assert_eq!(texts(&rt), ["V"]);
}

#[test]
fn hide_all_hides_the_marks_of_new_relations() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_line();
    let level = center(mark(&rt, "H"));
    right_click(&mut rt, level);
    choose(&mut rt, "Hide All Constraints");
    assert_eq!(texts(&rt), Vec::<String>::new());
}

#[test]
fn the_document_setting_stops_the_marks_of_new_relations() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    frame(&mut rt);
    let mut settings = rt.active_sketch_settings().expect("part settings");
    settings.display_constraints_on_creation = false;
    let document = rt.workspace().active_document_id().expect("part").raw();
    let request = json!({"document": document, "settings": settings});
    call_wire(&mut rt, METHOD_DOCUMENT_SET_SKETCH_SETTINGS, request);
    frame(&mut rt);
    add_line(&mut rt, [[1.0, 1.0], [4.0, 1.0]]);
    assert_eq!(texts(&rt), Vec::<String>::new());
}

#[test]
fn a_sketch_that_opens_again_has_no_new_relations() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_line();
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    frame(&mut rt);
    call_wire(&mut rt, METHOD_SKETCH_EDIT, json!({"sketchIndex": 0}));
    frame(&mut rt);
    assert_eq!(texts(&rt), Vec::<String>::new());
}

/// Ellipse outline (#4430): F8 shows all marks, F9 hides them, and nothing stays selected.
#[test]
fn f8_and_f9_show_and_hide_all_marks_and_clear_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = level_line();
    for (key, shown) in [
        (ViewportPhysicalKey::F9, false),
        (ViewportPhysicalKey::F8, true),
        (ViewportPhysicalKey::F8, true),
        (ViewportPhysicalKey::F9, false),
    ] {
        click(&mut rt, [3.0, 1.0]);
        assert_eq!(rt.workspace().selected_sketch_entities().len(), 1);
        press(&mut rt, &[key]);
        frame(&mut rt);
        let commands = rt.build_frame_commands();
        assert_eq!(commands.sketch_constraints_shown, shown, "{key:?}");
        assert_eq!(!commands.constraint_glyphs.is_empty(), shown, "{key:?}");
        assert!(rt.workspace().selected_sketch_entities().is_empty());
    }
}
