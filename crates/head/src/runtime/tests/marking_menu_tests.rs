// SPDX-License-Identifier: GPL-2.0-only
//! The configured marking menu opens in the part and in the sketch, and its commands start (#4422).

use super::*;
use oblikovati_api::{types::*, wire::*};
use oblikovati_command_core::{MarkingMenuDisplay, MarkingMenuOverflow, MarkingMenuStyle};
use oblikovati_gui::{GuiShellAction, GuiViewportMenu, marking_commands};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn part() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Menus", "10 mm");
    rt
}

fn right_click(rt: &mut Runtime) -> Option<GuiViewportMenu> {
    let document = rt.workspace().active_document_id().unwrap().raw();
    let pixel = [1, 1];
    rt.handle_shell_action(&GuiShellAction::ContextClickModel { document, pixel });
    rt.build_frame_commands().viewport_menu
}

fn sectors(menu: &GuiViewportMenu) -> Vec<(u8, &str, bool)> {
    let sectors = menu.sectors.iter();
    let shown = sectors.map(|it| (it.quadrant, it.row.label.as_str(), it.row.enabled));
    shown.collect()
}

fn labels(menu: &GuiViewportMenu) -> Vec<&str> {
    menu.rows.iter().map(|row| row.label.as_str()).collect()
}

fn preferences(overflow: MarkingMenuOverflow) -> GuiShellAction {
    let revolve = MarkingMenuItem {
        quadrant: QUADRANT_SOUTH,
        command_id: "Create.Revolve".into(),
    };
    let menu = MarkingMenuView {
        environment: BASE_ENVIRONMENT,
        quadrants: Some(vec![revolve]),
        overflow: Some(vec!["Modify.Shell".into()]),
    };
    let display = MarkingMenuDisplay {
        classic: true,
        style: MarkingMenuStyle::TextOnly,
        overflow,
    };
    GuiShellAction::SetMarkingMenuPreferences(vec![menu], display)
}

#[test]
fn a_right_click_in_a_part_opens_the_default_menu_and_a_command_closes_it() {
    let _guard = lock_gui_runtime();
    let mut rt = part();
    assert!(rt.build_frame_commands().viewport_menu.is_none());
    let menu = right_click(&mut rt).expect("a menu");
    let shown = sectors(&menu);
    assert!(shown.contains(&(0, "Fillet", true)), "{shown:?}");
    assert!(shown.contains(&(6, "Undo", true)), "{shown:?}");
    assert!(shown.contains(&(7, "Measure", true)), "{shown:?}");
    assert_eq!(labels(&menu), ["Chamfer"]);
    let fillet = menu.sectors.iter().find(|it| it.quadrant == 0).unwrap();
    rt.handle_shell_action(&fillet.row.action);
    let panel = rt.shell().property_panel().active_spec().unwrap();
    assert!(panel.title.contains("Fillet"), "{}", panel.title);
    assert!(rt.build_frame_commands().viewport_menu.is_none());
}

#[test]
fn the_customize_window_gets_and_changes_the_menu_and_its_presentation() {
    let _guard = lock_gui_runtime();
    let mut rt = part();
    let action = preferences(MarkingMenuOverflow::Short);
    rt.handle_shell_action(&action);
    let commands = rt.build_frame_commands();
    let GuiShellAction::SetMarkingMenuPreferences(menus, display) = action else {
        unreachable!("the helper makes this action");
    };
    let stored = commands.marking_menus.expect("the window shows the menus");
    assert_eq!(stored.get(BASE_ENVIRONMENT), menus[0]);
    assert_eq!(commands.marking_menu_display, display);
    assert!(commands.sketch_classic_menu);
    let menu = right_click(&mut rt).unwrap();
    assert_eq!(sectors(&menu), [(4, "Revolve", true)]);
    assert_eq!(labels(&menu), ["Shell"]);
    rt.handle_shell_action(&preferences(MarkingMenuOverflow::RadialOnly));
    assert!(right_click(&mut rt).unwrap().rows.is_empty());
}

#[test]
fn a_refused_menu_changes_nothing() {
    let _guard = lock_gui_runtime();
    let mut rt = part();
    let before = rt.workspace().preferences().marking_menus.clone();
    let twice = MarkingMenuItem {
        quadrant: QUADRANT_EAST,
        command_id: "Create.Revolve".into(),
    };
    let menu = MarkingMenuView {
        environment: BASE_ENVIRONMENT,
        quadrants: Some(vec![twice.clone(), twice]),
        overflow: None,
    };
    let display = MarkingMenuDisplay {
        classic: true,
        ..Default::default()
    };
    rt.handle_shell_action(&GuiShellAction::SetMarkingMenuPreferences(
        vec![menu],
        display,
    ));
    assert!(rt.status_message().contains("quadrant 2"));
    assert_eq!(rt.workspace().preferences().marking_menus, before);
    assert!(!rt.workspace().preferences().marking_menu_display.classic);
}

/// The Customize window offered no command for a part and for a 2D sketch.
#[test]
fn each_command_that_the_user_can_choose_has_work_or_is_gray() {
    let _guard = lock_gui_runtime();
    for environment in [BASE_ENVIRONMENT, SKETCH_ENVIRONMENT, SKETCH3_D_ENVIRONMENT] {
        for (command, name) in marking_commands(environment) {
            let mut rt = part();
            if environment == SKETCH_ENVIRONMENT {
                rt.start_sketch_on_plane("XY").unwrap();
            }
            if environment == SKETCH3_D_ENVIRONMENT {
                rt.start_command("Sketch3D.Start").unwrap();
            }
            let refusal = rt.start_command(command).err().unwrap_or_default();
            // A new document has nothing to do again, and no face or edge to measure.
            let expected = [
                "not available",
                "stack is empty",
                "one or two selected faces",
            ];
            let is_expected = expected.iter().any(|cause| refusal.contains(cause));
            assert!(refusal.is_empty() || is_expected, "{name}: {refusal}");
        }
    }
}

#[test]
fn a_right_click_in_a_3d_sketch_opens_its_own_menu() {
    let _guard = lock_gui_runtime();
    let mut rt = part();
    rt.start_command("Sketch3D.Start").unwrap();
    let menu = right_click(&mut rt).expect("a menu");
    let shown = sectors(&menu);
    assert!(shown.contains(&(0, "Create 3D Line", true)), "{shown:?}");
    assert!(shown.contains(&(4, "Finish 3D Sketch", true)), "{shown:?}");
    let line = menu.sectors.iter().find(|it| it.quadrant == 0).unwrap();
    rt.handle_shell_action(&line.row.action);
    assert!(rt.active_sketch3d_panel().is_some());
    assert!(right_click(&mut rt).is_none(), "the tool keeps the mouse");
}

#[test]
fn selecting_a_solid_face_emits_face_pick_cue_and_context_menu_rows() {
    let _guard = lock_gui_runtime();
    let mut rt = part();
    rt.frame.pick.extent = Some([640, 480]);
    assert!(rt.build_frame_commands().sketch_pick_cue.is_none());
    rt.select_model_item(
        "face:0".into(),
        [320, 240],
        crate::runtime::model_selection::ClickMode::Replace,
    )
    .expect("select face");
    let cue = rt
        .build_frame_commands()
        .sketch_pick_cue
        .expect("face pick cue");
    assert_eq!(cue.candidates, vec!["1. Face"]);
    assert_eq!(cue.pixel, [320, 240]);

    rt.open_part_menu();
    let menu = rt
        .build_frame_commands()
        .viewport_menu
        .expect("face context menu");
    let rows = labels(&menu);
    for expected in [
        "New Sketch",
        "Select Other...",
        "Select Tangencies",
        "Properties",
        "Export Face As...",
    ] {
        assert!(rows.contains(&expected), "missing {expected} in {rows:?}");
    }

    assert!(rt.clear_model_selection());
    assert!(rt.build_frame_commands().sketch_pick_cue.is_none());
}
