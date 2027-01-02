// SPDX-License-Identifier: GPL-2.0-only

//! The mouse selects, deletes, and drags the labels and marks of the open sketch (#4308).

use super::{
    call_wire,
    sketch_annotation_tests::dimensioned_line,
    sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch, pixel, press},
};
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiShellAction, GuiSketchMark};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use serde_json::json;

/// The line with all marks visible: "Fix" at the origin, "H" at the line, and the label.
pub(super) fn marked_line() -> Runtime {
    let mut rt = dimensioned_line();
    rt.start_command("Sketch.ShowConstraints").expect("marks");
    frame(&mut rt);
    rt
}

pub(super) fn mark(rt: &Runtime, text: &str) -> GuiSketchMark {
    let commands = rt.build_frame_commands();
    let mut glyphs = commands.constraint_glyphs.iter();
    let glyph = glyphs.find(|glyph| glyph.text == text);
    let mut shown = rt.frame.marks.shown.iter();
    let found = shown.find(|mark| match glyph {
        Some(glyph) => mark.constraint == glyph.constraint.0,
        None => mark.dimension,
    });
    *found.expect("a visible mark")
}

pub(super) fn center(mark: GuiSketchMark) -> [i32; 2] {
    [0, 1].map(|axis| ((mark.bounds[axis] + mark.bounds[axis + 2]) / 2.0) as i32)
}

fn button(rt: &mut Runtime, position: [i32; 2], pressed: bool) {
    push_button(rt, ViewportButton::Left, position, pressed);
}

pub(super) fn push_button(
    rt: &mut Runtime,
    button: ViewportButton,
    position: [i32; 2],
    pressed: bool,
) {
    let input = ViewportInput::Button {
        button,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    };
    rt.push_viewport_event(ViewportEvent::Input(input));
    frame(rt);
}

fn motion(rt: &mut Runtime, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let input = ViewportInput::Motion {
        position,
        modifiers,
    };
    rt.push_viewport_event(ViewportEvent::Input(input));
    frame(rt);
}

pub(super) fn click_mark(rt: &mut Runtime, mark: GuiSketchMark) {
    button(rt, center(mark), true);
    button(rt, center(mark), false);
}

#[test]
fn the_mouse_shows_and_selects_a_relation_and_delete_removes_only_the_relation() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let level = mark(&rt, "H");
    let glyph = |rt: &Runtime| {
        let glyphs = rt.build_frame_commands().constraint_glyphs.into_iter();
        let mut level = glyphs.filter(|glyph| glyph.text == "H");
        level.next().map(|glyph| (glyph.hovered, glyph.selected))
    };
    assert_eq!(glyph(&rt), Some((false, false)));
    motion(&mut rt, center(level));
    assert_eq!(glyph(&rt), Some((true, false)));
    assert_eq!(rt.entities_of_hovered_mark().len(), 1, "the line is green");
    assert_eq!(rt.entities_of_marks().len(), 0, "nothing is selected");
    click_mark(&mut rt, level);
    assert_eq!(rt.entities_of_marks(), rt.entities_of_hovered_mark());
    assert_eq!(glyph(&rt), Some((true, true)));
    assert_eq!(rt.status_message(), "1 sketch constraint selected");
    press(&mut rt, &[ViewportPhysicalKey::Delete]);
    frame(&mut rt);
    assert_eq!(rt.status_message(), "Deleted 1 sketch constraint");
    assert_eq!(glyph(&rt), None);
    assert_eq!(entities(&mut rt, "line").len(), 1);
}

#[test]
fn delete_removes_a_selected_dimension_and_its_parameter() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let width = mark(&rt, "label");
    click_mark(&mut rt, width);
    let selected = rt.build_frame_commands().selected_sketch_dimensions;
    assert_eq!(selected, [(width.sketch, width.constraint)]);
    press(&mut rt, &[ViewportPhysicalKey::Delete]);
    assert!(rt.build_frame_commands().dimension_labels.is_empty());
    let listed = call_wire(&mut rt, METHOD_PARAMETERS_LIST, json!({}));
    assert_eq!(listed["parameters"].as_array().map_or(0, Vec::len), 0);
}

#[test]
fn a_label_follows_the_mouse_and_stays_at_its_new_place() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let label = |rt: &Runtime| {
        let labels = rt.build_frame_commands().dimension_labels;
        (labels[0].pixel, labels[0].line)
    };
    let (start, line) = label(&rt);
    let from = center(mark(&rt, "label"));
    button(&mut rt, from, true);
    motion(&mut rt, [from[0] + 2, from[1]]);
    assert_eq!(label(&rt).0, start, "a short movement is a click");
    motion(&mut rt, [from[0] + 30, from[1] - 40]);
    let (held, held_line) = label(&rt);
    assert_eq!(held, [start[0] + 30, start[1] - 40]);
    let across = [0, 1].map(|end| held_line.unwrap()[end][1] - line.unwrap()[end][1]);
    assert_eq!(across, [-40; 2], "the line moves only across its direction");
    button(&mut rt, [from[0] + 30, from[1] - 40], false);
    assert_eq!(rt.status_message(), "Moved the dimension");
    let (kept, _) = label(&rt);
    assert!((0..2).all(|axis| (kept[axis] - held[axis]).abs() <= 1));
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    frame(&mut rt);
    assert_eq!(label(&rt).0, start);
}

#[test]
fn escape_stops_a_drag_and_a_tool_gets_the_clicks_on_the_marks() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let start = rt.build_frame_commands().dimension_labels[0].pixel;
    let from = center(mark(&rt, "label"));
    button(&mut rt, from, true);
    motion(&mut rt, [from[0] + 30, from[1]]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    button(&mut rt, [from[0] + 30, from[1]], false);
    assert_eq!(rt.build_frame_commands().dimension_labels[0].pixel, start);

    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    rt.start_command("Sketch.Line").expect("line tool");
    let level = mark(&rt, "H");
    click_mark(&mut rt, level);
    assert!(rt.workspace().selected_sketch_constraints().is_empty());
    click(&mut rt, [3.0, -2.0]);
    press(&mut rt, &[ViewportPhysicalKey::Enter]);
    assert_eq!(entities(&mut rt, "line").len(), 2);
}

#[test]
fn a_drag_from_an_entity_does_not_select_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Line").expect("line tool");
    click(&mut rt, [-2.0, 0.5]);
    click(&mut rt, [2.0, 0.5]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    let [x, y] = pixel(&rt, [1.0, 0.5]);
    for (moved, status) in [(60, "Ready"), (2, "1 sketch entity selected")] {
        button(&mut rt, [x, y], true);
        motion(&mut rt, [x, y - moved]);
        button(&mut rt, [x, y - moved], false);
        assert_eq!(rt.status_message(), status, "{moved} pixels");
    }
}

/// #4430: at a smooth join, the mark of Coincident is at the place of the mark of Smooth.
#[test]
fn the_menu_at_two_marks_is_for_the_selected_mark_or_else_for_the_first() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let (fix, level) = (mark(&rt, "Fix"), mark(&rt, "H"));
    for shown in &mut rt.frame.marks.shown {
        if shown.constraint == level.constraint {
            shown.bounds = fix.bounds;
        }
    }
    let hits = rt.marks_at(center(fix));
    let ids: Vec<_> = hits.iter().map(|mark| mark.constraint).collect();
    assert_eq!(ids.len(), 2, "two marks at one place");
    let drawn = rt.frame.marks.shown.iter().map(|mark| mark.constraint);
    let last = drawn.rev().find(|id| ids.contains(id));
    assert_eq!(
        Some(ids[0]),
        last,
        "the mark above the other one is the first"
    );
    rt.open_sketch_menu(center(fix));
    assert_eq!(rt.workspace().selected_sketch_constraints(), [ids[0]]);
    rt.workspace.select_sketch_constraint(ids[1], false);
    rt.open_sketch_menu(center(fix));
    assert_eq!(rt.workspace().selected_sketch_constraints(), [ids[1]]);
}

/// Ellipse-25: the geometry that the user selected before stays selected.
#[test]
fn the_hide_of_a_relation_takes_only_the_relation_out_of_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = marked_line();
    let level = mark(&rt, "H").constraint;
    let end = rt.workspace().sketch_entities_near([0.0; 2], 0.1)[0].0;
    rt.workspace_mut().select_sketch_entity(end, false);
    rt.workspace_mut().select_sketch_constraint(level, true);
    rt.handle_shell_action(&GuiShellAction::HideSketchConstraint(level));
    assert_eq!(rt.workspace().selected_sketch_constraints(), [0; 0]);
    assert_eq!(rt.workspace().selected_sketch_entities(), [end]);
    assert_eq!(rt.status_message(), "The constraint mark is hidden");
}

/// Scenario "Hide a selected single-edge relation without hiding other glyphs" (#4405): the mark of
/// Perpendicular covered the mark of Horizontal, and took its clicks.
#[test]
fn each_relation_of_a_drawn_edge_has_a_mark_that_takes_a_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command("Sketch.Rectangle").expect("tool");
    frame(&mut rt);
    click(&mut rt, [1.0, 1.0]);
    click(&mut rt, [4.0, 3.0]);
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    for text in ["H", "Perp"] {
        let wanted = mark(&rt, text);
        click_mark(&mut rt, wanted);
        let selected = rt.workspace().selected_sketch_constraints();
        assert_eq!(selected, [wanted.constraint], "{text}");
    }
}
