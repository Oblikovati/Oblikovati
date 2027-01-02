// SPDX-License-Identifier: GPL-2.0-only
//! The commands of the marking menu are around the cursor, each in its direction (#4422).
use super::*;
use crate::{GuiMarkingSector, GuiViewportMenu, GuiViewportMenuRow};
use oblikovati_command_core::MarkingMenuStyle;

const CURSOR: [f32; 2] = [600., 300.];

fn row(command: &str, enabled: bool) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        enabled,
        ..GuiViewportMenuRow::new(command, GuiShellAction::RunCommand(command.into()))
    }
}

fn sector(quadrant: u8, command: &str) -> GuiMarkingSector {
    let enabled = command != "Inspect.Measure";
    let row = row(command, enabled);
    GuiMarkingSector { quadrant, row }
}

fn opened(style: MarkingMenuStyle) -> DialogFixture {
    let mut commands = GuiCommandState {
        viewport_menu: Some(GuiViewportMenu {
            token: 1,
            sectors: vec![
                sector(0, "Modify.Fillet"),
                sector(2, "Create.Revolve"),
                sector(4, "Modify.Hole"),
                sector(7, "Inspect.Measure"),
            ],
            rows: vec![row("Modify.Chamfer", true)],
        }),
        ..Default::default()
    };
    commands.marking_menu_display.style = style;
    let mut fixture = DialogFixture::new(commands);
    fixture.open();
    fixture
}

impl DialogFixture {
    fn open(&mut self) {
        let mut none = Vec::new();
        self.frame(&[GuiInputEvent::PointerMoved(CURSOR)], &mut none);
        for _ in 0..3 {
            self.frame(&[], &mut none);
        }
    }

    /// Press and release the button at an offset from the cursor.
    fn choose(&mut self, [x, y]: [f32; 2]) -> Vec<GuiShellAction> {
        let mut found = Vec::new();
        let at = [CURSOR[0] + x, CURSOR[1] + y];
        self.frame(&[GuiInputEvent::PointerMoved(at)], &mut found);
        for pressed in [true, false] {
            let button = GuiPointerButton::Left;
            self.frame(
                &[GuiInputEvent::PointerButton { button, pressed }],
                &mut found,
            );
        }
        found
    }
}

fn run(command: &str) -> Vec<GuiShellAction> {
    vec![GuiShellAction::RunCommand(command.into())]
}

#[test]
fn each_direction_starts_its_command_and_the_center_starts_none() {
    for style in [MarkingMenuStyle::IconAndText, MarkingMenuStyle::TextOnly] {
        assert_eq!(opened(style).choose([0., -32.]), run("Modify.Fillet"));
        assert_eq!(opened(style).choose([90., 0.]), run("Create.Revolve"));
        assert_eq!(opened(style).choose([0., 32.]), run("Modify.Hole"));
        assert_eq!(opened(style).choose([0., 0.]), []);
    }
    let mut icons = opened(MarkingMenuStyle::IconOnly);
    assert_eq!(icons.choose([34., 0.]), run("Create.Revolve"));
}

#[test]
fn a_command_that_cannot_start_is_gray_and_the_list_is_below() {
    let mut fixture = opened(MarkingMenuStyle::IconAndText);
    assert_eq!(fixture.choose([-90., -32.]), []);
    assert_eq!(fixture.choose([0., 64.]), run("Modify.Chamfer"));
}

#[test]
fn the_classic_menu_is_one_list_and_a_disabled_marking_menu_shows_only_the_rows() {
    let mut fixture = opened(MarkingMenuStyle::IconAndText);
    fixture.request.commands.sketch_classic_menu = true;
    fixture.dialogs = OperationDialogs::default();
    fixture.open();
    assert_eq!(fixture.choose([20., 16.]), run("Modify.Fillet"));
    drop(fixture);
    let mut fixture = opened(MarkingMenuStyle::IconAndText);
    fixture.marking_menu_enabled = false;
    fixture.dialogs = OperationDialogs::default();
    fixture.open();
    assert_eq!(fixture.choose([20., 16.]), run("Modify.Chamfer"));
}

impl DialogFixture {
    fn right_button(&mut self, pressed: bool, at: [f32; 2]) -> Vec<GuiShellAction> {
        let mut found = Vec::new();
        let button = GuiPointerButton::Right;
        let events = [
            GuiInputEvent::PointerMoved(at),
            GuiInputEvent::PointerButton { button, pressed },
        ];
        self.frame(&events, &mut found);
        self.frame(&[], &mut found);
        found
    }
}

/// The menu of a part is open while the button is down; the menu of a sketch opens after it.
#[test]
fn a_drag_with_the_right_button_starts_the_command_in_its_direction() {
    let east = [CURSOR[0] + 60., CURSOR[1] + 5.];
    for opens_at_press in [true, false] {
        let mut fixture = opened(MarkingMenuStyle::IconAndText);
        let menu = fixture.request.commands.viewport_menu.take();
        fixture.dialogs = OperationDialogs::default();
        let shown = |token| menu.clone().map(|menu| GuiViewportMenu { token, ..menu });
        let mut none = Vec::new();
        fixture.frame(&[], &mut none);
        assert_eq!(fixture.right_button(true, CURSOR), []);
        if opens_at_press {
            fixture.request.commands.viewport_menu = shown(7);
            fixture.frame(&[], &mut none);
        }
        let mut found = fixture.right_button(false, east);
        fixture.request.commands.viewport_menu = shown(7);
        fixture.frame(&[], &mut found);
        fixture.frame(&[], &mut found);
        assert_eq!(found, run("Create.Revolve"), "at press: {opens_at_press}");
    }
}

/// The host keeps the menu of a sketch that closed, and tells it again for the next sketch.
#[test]
fn the_menu_of_a_closed_sketch_does_not_open_again_with_the_next_sketch() {
    let mut fixture = opened(MarkingMenuStyle::IconAndText);
    assert!(fixture.dialogs.viewport_menu_shown());
    let menu = fixture.request.commands.viewport_menu.take();
    fixture.open();
    assert!(!fixture.dialogs.viewport_menu_shown());
    fixture.request.commands.viewport_menu = menu.clone();
    fixture.open();
    assert!(!fixture.dialogs.viewport_menu_shown(), "the old menu");
    let next = menu.map(|menu| GuiViewportMenu { token: 2, ..menu });
    fixture.request.commands.viewport_menu = next;
    fixture.open();
    assert!(fixture.dialogs.viewport_menu_shown(), "a new menu");
}

/// A slow frame can get a click and a right-click together. The window opens the menu at once, but
/// it shows one button change in each frame, and the later press closed the menu (#4439).
#[test]
fn a_menu_stays_open_when_earlier_clicks_arrive_with_it() {
    let mut fixture = opened(MarkingMenuStyle::IconAndText);
    let menu = fixture.request.commands.viewport_menu.take();
    let mut none = Vec::new();
    for _ in 0..3 {
        fixture.frame(&[GuiInputEvent::PointerMoved(CURSOR)], &mut none);
    }
    let menu = menu.map(|menu| GuiViewportMenu { token: 2, ..menu });
    fixture.request.commands.viewport_menu = menu;
    let clicks = [GuiPointerButton::Left, GuiPointerButton::Right].map(|button| {
        [true, false].map(|pressed| GuiInputEvent::PointerButton { button, pressed })
    });
    fixture.frame(clicks.as_flattened(), &mut none);
    for _ in 0..6 {
        fixture.frame(&[], &mut none);
    }
    assert_eq!(fixture.choose([90., 0.]), run("Create.Revolve"));
}

/// Each label of the menu with its area, in each frame after the menu opened at `cursor`.
fn frames_at(cursor: [f32; 2]) -> Vec<Vec<(String, [f32; 4])>> {
    let mut fixture = opened(MarkingMenuStyle::IconAndText);
    fixture.dialogs = OperationDialogs::default();
    let mut none = Vec::new();
    let menu = fixture.request.commands.viewport_menu.take();
    fixture.frame(&[GuiInputEvent::PointerMoved(cursor)], &mut none);
    fixture.request.commands.viewport_menu = menu;
    let frame = |_| {
        let guard = crate::accessibility::begin_frame_capture();
        fixture.frame(&[], &mut Vec::new());
        let shown = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
        let rows = shown.into_iter().filter(|it| it.label.contains('.'));
        rows.map(|it| (it.label, it.bounds)).collect()
    };
    // The library hides the first frame, because it measures the menu there.
    (0..5).map(frame).skip(1).collect()
}

/// A menu near a side of the window moves into the window before the user sees it (#4430).
#[test]
fn the_whole_menu_is_in_the_window_from_its_first_visible_frame() {
    let [width, height] = DISPLAY;
    let sides = [
        [2., 300.],
        [width - 2., 300.],
        [600., 2.],
        [600., height - 2.],
        [width - 2., height - 2.],
    ];
    for cursor in sides {
        let frames = frames_at(cursor);
        for rows in &frames {
            assert_eq!(rows, &frames[0], "the menu jumps at {cursor:?}");
            assert_eq!(rows.len(), 5, "at {cursor:?}: {rows:?}");
            let inside = |[left, top, right, bottom]: [f32; 4]| {
                left >= 0. && top >= 0. && right <= width && bottom <= height && bottom - top > 10.
            };
            assert!(rows.iter().all(|it| inside(it.1)), "{cursor:?}: {rows:?}");
        }
    }
}

/// The labels and their areas keep their distances, thus a click starts the command of its label.
#[test]
fn a_moved_menu_starts_the_command_under_each_label() {
    let cursor = [DISPLAY[0] - 2., DISPLAY[1] - 2.];
    for (label, [left, top, right, bottom]) in frames_at(cursor).pop().expect("a frame") {
        if label == "Inspect.Measure" {
            continue;
        }
        let mut fixture = opened(MarkingMenuStyle::IconAndText);
        fixture.dialogs = OperationDialogs::default();
        let mut none = Vec::new();
        fixture.frame(&[GuiInputEvent::PointerMoved(cursor)], &mut none);
        for _ in 0..3 {
            fixture.frame(&[], &mut none);
        }
        let middle = [0.5 * (left + right), 0.5 * (top + bottom)];
        let offset = [middle[0] - CURSOR[0], middle[1] - CURSOR[1]];
        assert_eq!(fixture.choose(offset), run(&label));
    }
}

/// Dear ImGui closes only the open group with Escape. A menu of the view leaves completely (#4430).
#[test]
fn one_escape_closes_the_menu_together_with_its_open_group() {
    let mut fixture = opened(MarkingMenuStyle::IconAndText);
    let rows = vec![GuiViewportMenuRow::group(
        "Fit Method",
        vec![row("Fit.Standard", true)],
    )];
    fixture.request.commands.viewport_menu = Some(GuiViewportMenu {
        token: 2,
        sectors: Vec::new(),
        rows,
    });
    fixture.open();
    assert_eq!(fixture.choose([20., 16.]), [], "a group is not a command");
    let guard = crate::accessibility::begin_frame_capture();
    fixture.frame(&[], &mut Vec::new());
    let shown = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
    let is_open = shown.iter().any(|it| it.label == "Fit.Standard");
    assert!(is_open, "the group must be open: {shown:?}");
    for pressed in [true, false] {
        let key = crate::GuiKey::Escape;
        fixture.frame(&[GuiInputEvent::Key { key, pressed }], &mut Vec::new());
    }
    fixture.frame(&[], &mut Vec::new());
    assert!(!fixture.dialogs.viewport_menu_shown());
}
