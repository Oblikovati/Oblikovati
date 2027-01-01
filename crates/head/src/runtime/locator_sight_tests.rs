// SPDX-License-Identifier: GPL-2.0-only
//! Horizon on the live runtime (#4405).
use super::HANDLE;
use crate::runtime::{
    locators::tests::{Runtime, kept},
    tests::part_panel_picks_tests::{frame, runtime_over_rectangle},
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::GuiCommandState;

fn running() -> Runtime {
    let mut rt = runtime_over_rectangle();
    rt.start_command("Inspect.Horizon").unwrap();
    frame(&mut rt);
    rt
}

fn handle_lines(rt: &Runtime) -> usize {
    let mut commands = GuiCommandState::default();
    rt.draw_view_point(&mut commands);
    let lines = commands.gizmo_lines.iter();
    lines.filter(|line| line.1 == HANDLE).count()
}

#[test]
fn a_drag_moves_the_view_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    assert_eq!((rt.view_point(), handle_lines(&rt)), (Some([0.0; 3]), 3));
    let [start, end] = [[0.0; 3], [1.0, 0.5, 0.0]].map(|at| rt.badge_pixel(at).unwrap());
    assert!(rt.try_route_evaluation_click(start, false));
    rt.drag_evaluation(end);
    rt.release_evaluation(end);
    let at = rt.view_point().unwrap();
    let pixel = rt.badge_pixel(at).unwrap();
    assert!(
        pixel[0].abs_diff(end[0]) <= 1 && pixel[1].abs_diff(end[1]) <= 1,
        "{pixel:?}"
    );
    rt.drag_evaluation(start);
    assert_eq!(rt.view_point(), Some(at), "the mouse does not hold it now");
    assert_eq!(kept(&rt), 0, "the document gets nothing");
}

#[test]
fn a_parallel_view_has_the_direction_of_the_camera_and_no_handle() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    let parallel = PanelValue::Choice("Orthogonal".into());
    assert!(rt.edit_locator_panel("horizonType", &parallel));
    assert_eq!((rt.view_point(), handle_lines(&rt)), (None, 0));
    let tool = rt.running_locator_tool().unwrap();
    let typed = tool
        .options
        .iter()
        .filter(|(id, _)| id.starts_with("viewDirection"));
    assert_eq!(typed.count(), 3);
}

#[test]
fn the_view_waits_for_the_button_without_auto_update() {
    let _lease = crate::test_context::acquire();
    let mut rt = running();
    assert!(!rt.waits_for_update("viewPointX"));
    rt.edit_locator_panel("autoUpdate", &PanelValue::Toggle(false));
    assert!(rt.waits_for_update("viewPointX"));
    assert!(!rt.waits_for_update("update"));
}
