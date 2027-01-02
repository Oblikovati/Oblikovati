// SPDX-License-Identifier: GPL-2.0-only
//! The drag of a label and the rows of the browser, on the live runtime (#4405).
use super::super::tests::{Runtime, labels, measured, step, steps};
use crate::runtime::tests::part_panel_picks_tests::frame;
use oblikovati_gui::{GuiAccessibleRole, GuiBrowserChoice, GuiBrowserLocator};

fn kept() -> Runtime {
    let mut rt = measured();
    assert!(rt.commit_head_owned_contextual_panel(false));
    frame(&mut rt);
    rt
}

fn label_at(rt: &Runtime) -> [i32; 2] {
    let lines = rt.build_frame_commands().backed_labels;
    lines.iter().find(|line| line.2 == "10 mm").unwrap().0[0]
}

fn rows(rt: &Runtime) -> Vec<GuiBrowserLocator> {
    rt.build_frame_commands().browser.unwrap().locators
}

fn choose(rt: &mut Runtime, choice: &GuiBrowserChoice) {
    rt.locator_choice(choice).unwrap().unwrap();
    frame(rt);
}

#[test]
fn a_drag_moves_the_label_as_one_step_and_keeps_the_value() {
    let _lease = crate::test_context::acquire();
    let mut rt = kept();
    let (before, from) = (steps(&mut rt), label_at(&rt));
    rt.start_command("Inspect.MoveLocator").unwrap();
    assert_eq!(rt.status_message(), super::PROMPT);
    assert!(rt.try_route_locator_click([from[0] + 10, from[1] + 8]));
    rt.drag_locator_label([from[0] + 50, from[1] - 40]);
    let held = label_at(&rt);
    assert!((held[0] - from[0] - 40).abs() <= 1 && (held[1] - from[1] + 48).abs() <= 1);
    assert_eq!(steps(&mut rt), before, "no step before the release");
    rt.release_locator_label([from[0] + 50, from[1] - 40]);
    frame(&mut rt);
    assert_eq!((label_at(&rt), steps(&mut rt)), (held, before + 1));
    step(&mut rt, false);
    assert_eq!(label_at(&rt), from);
}

/// The frame has the text of a label as a widget at its place (#4405).
#[test]
fn the_text_of_a_label_does_not_cover_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = kept();
    rt.step_frame([1280, 720], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let mut widgets = rt.frame.accessible_widgets.iter();
    let label = widgets.find(|it| {
        let in_view = it.bounds[3] < 690.0; // The status bar below has the same text.
        it.label == "10 mm" && it.role == GuiAccessibleRole::StaticText && in_view
    });
    let [left, top, right, bottom] = label.expect("the label as a widget").bounds;
    let middle = [(left + right) / 2.0, (top + bottom) / 2.0].map(|at| at as i32);
    assert!(rt.view_is_covered(middle));
    rt.start_command("Inspect.MoveLocator").unwrap();
    assert!(rt.try_route_locator_click(middle));
    assert_eq!(rt.status_message(), "Move Distance");
}

#[test]
fn escape_puts_a_held_label_back_and_then_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = kept();
    let (before, from) = (steps(&mut rt), label_at(&rt));
    rt.start_command("Inspect.MoveLocator").unwrap();
    assert!(rt.try_route_locator_click(from));
    rt.drag_locator_label([from[0] + 30, from[1]]);
    assert!(rt.end_locator_tool());
    assert_eq!((label_at(&rt), steps(&mut rt)), (from, before));
    assert!(rt.end_locator_tool());
    assert!(!rt.end_locator_tool());
}

#[test]
fn a_click_beside_each_label_moves_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = kept();
    let (before, from) = (steps(&mut rt), label_at(&rt));
    rt.start_command("Inspect.MoveLocator").unwrap();
    assert!(rt.try_route_locator_click([from[0], from[1] + 60]));
    rt.release_locator_label([from[0] + 30, from[1]]);
    assert_eq!((label_at(&rt), steps(&mut rt)), (from, before));
}

/// The usual distance of an annotation is in pixels, and the drag starts there without a jump.
#[test]
fn a_dragged_annotation_follows_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    rt.start_command("Inspect.Annotate").unwrap();
    let place = rt.badge_pixel([0.0; 3]).unwrap();
    assert!(rt.try_route_locator_click(place));
    assert!(rt.commit_head_owned_contextual_panel(false));
    let note = |rt: &Runtime| {
        let lines = rt.build_frame_commands().backed_labels;
        lines.iter().find(|line| line.2 == "Text").unwrap().0[0]
    };
    let from = note(&rt);
    rt.start_command("Inspect.MoveLocator").unwrap();
    assert!(rt.try_route_locator_click(from));
    rt.release_locator_label([from[0] + 20, from[1] - 60]);
    frame(&mut rt);
    let now = note(&rt);
    assert!((now[0] - from[0] - 20).abs() <= 1 && (now[1] - from[1] + 60).abs() <= 1);
}

#[test]
fn a_row_shows_the_value_and_the_ends() {
    let _lease = crate::test_context::acquire();
    let rt = kept();
    let row = rows(&rt).remove(0);
    assert_eq!((row.name.as_str(), row.visible), ("Distance1", true));
    let expected = [
        "Distance: 10 mm",
        "Point Locator at 0 mm, 0 mm, 0 mm",
        "Point Locator at 10 mm, 0 mm, 0 mm",
    ];
    assert_eq!(row.details, expected);
}

#[test]
fn each_action_of_a_row_is_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = kept();
    let (before, id) = (steps(&mut rt), rows(&rt)[0].id);
    choose(
        &mut rt,
        &GuiBrowserChoice::LocatorVisible { id, visible: false },
    );
    assert!(labels(&rt).is_empty());
    assert!(!rows(&rt)[0].visible, "the row stays");
    let name = String::from("wheelbase");
    choose(&mut rt, &GuiBrowserChoice::RenameLocator { id, name });
    assert_eq!(rows(&rt)[0].name, "wheelbase");
    choose(&mut rt, &GuiBrowserChoice::DeleteLocator(id));
    assert!(rows(&rt).is_empty());
    assert_eq!(steps(&mut rt), before + 3);
    for _ in 0..3 {
        step(&mut rt, false);
    }
    assert_eq!(rows(&rt)[0].name, "Distance1");
    assert_eq!(labels(&rt), ["10 mm"]);
}
