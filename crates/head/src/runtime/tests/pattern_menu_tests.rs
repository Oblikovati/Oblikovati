// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button while a sketch pattern command is open (#4429).

use super::{
    sketch_tool_input_tests::{Runtime, click, entities, frame, pixel},
    sketch_transform_tests::started,
    viewport_menu_tests::right_click,
};
use oblikovati_gui::{GuiPatternMenuChoice, GuiShellAction, GuiViewportMenuRow};

const PATTERNS: [&str; 2] = ["Sketch.CircularPattern", "Sketch.RectangularPattern"];
/// Beside the lines and not behind the panel of the command.
const FREE: [f64; 2] = [2.0, -1.0];

fn menu_rows(rt: &mut Runtime) -> Vec<GuiViewportMenuRow> {
    let free = pixel(rt, FREE);
    right_click(rt, free);
    let menu = rt.viewport_menu().expect("menu of the active pattern");
    let sectors = menu.sectors.into_iter().map(|sector| sector.row);
    sectors.chain(menu.rows).collect()
}

fn choose(rt: &mut Runtime, label: &str) {
    let mut rows = menu_rows(rt).into_iter();
    let row = rows.find(|row| row.label == label);
    let row = row.unwrap_or_else(|| panic!("menu row {label:?}: expected it"));
    assert!(row.enabled, "{label} is gray");
    rt.handle_shell_action(&row.action);
    rt.close_viewport_menu();
    frame(rt);
}

/// The circular pattern with its line and its axis.
fn picked() -> Runtime {
    let mut rt = started(PATTERNS[0]);
    click(&mut rt, [1.0, 0.0]);
    click(&mut rt, [0.0, 0.0]);
    frame(&mut rt);
    rt
}

#[test]
fn a_right_click_during_each_pattern_opens_its_menu() {
    let _lease = crate::test_context::acquire();
    for pattern in PATTERNS {
        let mut rt = started(pattern);
        let rows = menu_rows(&mut rt);
        let labels: Vec<_> = rows.iter().map(|row| row.label.as_str()).collect();
        let expected = [
            "OK",
            "Cancel",
            "Continue",
            "Home View",
            "Previous View",
            "How To",
        ];
        assert_eq!(labels, expected, "{pattern}");
        assert!(!rows[0].enabled, "{pattern}: OK waits for a pick");
    }
}

#[test]
fn continue_closes_the_menu_and_keeps_the_picks() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked();
    let before = rt.sketch_picks("");
    choose(&mut rt, "Continue");
    assert!(rt.viewport_menu().is_none());
    assert_eq!(rt.active_sketch_tool().as_deref(), Some(PATTERNS[0]));
    assert_eq!(rt.sketch_picks(""), before);
}

#[test]
fn ok_makes_the_pattern_and_cancel_makes_none() {
    let _lease = crate::test_context::acquire();
    for (label, is_made) in [("OK", true), ("Cancel", false)] {
        let mut rt = picked();
        let before = entities(&mut rt, "line").len();
        choose(&mut rt, label);
        assert!(rt.active_sketch_tool().is_none(), "{label}");
        let after = entities(&mut rt, "line").len();
        assert_eq!(after > before, is_made, "{label}");
    }
}

#[test]
fn a_choice_without_a_pattern_command_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked();
    choose(&mut rt, "Cancel");
    let refused = rt.pattern_menu_choice(GuiPatternMenuChoice::Finish);
    assert!(refused.is_err_and(|cause| cause.contains("expected an active sketch pattern")));
    rt.handle_shell_action(&GuiShellAction::SketchPattern(
        GuiPatternMenuChoice::Continue,
    ));
    assert!(
        rt.status_message()
            .contains("expected an active sketch pattern")
    );
}
