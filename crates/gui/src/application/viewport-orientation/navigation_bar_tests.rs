// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn only_running_navigation_owns_viewport_input() {
    let mut navigation = NavigationBar::default();
    let mut actions = Vec::new();
    assert!(!navigation.owns_viewport_input());
    for mode in [
        GuiNavigationMode::Pan,
        GuiNavigationMode::Zoom,
        GuiNavigationMode::Orbit,
        GuiNavigationMode::ConstrainedOrbit,
        GuiNavigationMode::ZoomWindow,
        GuiNavigationMode::ZoomSelected,
    ] {
        navigation.start(mode, &mut actions);
        assert!(navigation.owns_viewport_input());
        navigation.end(&mut actions);
        assert!(!navigation.owns_viewport_input());
    }
}
fn navigate(mode: Option<GuiNavigationMode>) -> GuiShellAction {
    GuiShellAction::ViewCommand(GuiViewCommand::Navigate(mode))
}
#[test]
fn a_held_key_keeps_the_drag_and_its_release_ends_the_command() {
    let mut navigation = NavigationBar::default();
    let mut actions = vec![GuiShellAction::Home, navigate(Some(GuiNavigationMode::Pan))];
    navigation.take_requests(&mut actions);
    assert_eq!(navigation.mode, Some(GuiNavigationMode::Pan));
    assert_eq!(actions[0], GuiShellAction::Home);
    assert!(matches!(
        &actions[1..],
        [GuiShellAction::ViewCommand(GuiViewCommand::Prompt(Some(text)))] if text.starts_with("Pan")
    ));

    navigation.press = Some(([10., 10.], true));
    navigation.take_requests(&mut vec![navigate(Some(GuiNavigationMode::Pan))]);
    assert_eq!(navigation.press, Some(([10., 10.], true)));

    navigation.take_requests(&mut vec![navigate(None)]);
    assert_eq!((navigation.mode, navigation.press), (None, None));
}
#[test]
fn a_drag_becomes_the_running_commands_motion() {
    assert_eq!(
        drag_command(GuiNavigationMode::Pan, [3., -2.]),
        GuiViewCommand::Pan([3, -2])
    );
    assert_eq!(
        drag_command(GuiNavigationMode::Zoom, [5., 0.]),
        GuiViewCommand::Zoom(1.)
    );
    let GuiViewCommand::Orbit { yaw, pitch } = drag_command(GuiNavigationMode::Orbit, [10., 0.])
    else {
        panic!("expected an orbit");
    };
    assert!((yaw - 0.1).abs() < 1e-9 && pitch == 0.);
}

#[test]
fn orbit_guide_records_annotation_only_while_rotating() {
    let mut ctx = crate::test_context::create();
    ctx.io_mut().display_size = [1000., 800.];
    ctx.fonts().build_rgba32_texture();
    let mut navigation = NavigationBar::default();
    let mut actions = Vec::new();

    let guard = crate::accessibility::begin_frame_capture();
    {
        let ui = ctx.frame();
        navigation.draw_guide(ui, [400., 300.], 400.);
    }
    ctx.render();
    let idle = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
    assert!(!idle.iter().any(|w| w.label == "Orbit Guide"));

    navigation.start(GuiNavigationMode::Orbit, &mut actions);
    let guard = crate::accessibility::begin_frame_capture();
    {
        let ui = ctx.frame();
        navigation.draw_guide(ui, [400., 300.], 400.);
    }
    ctx.render();
    let active = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
    let guide = active
        .iter()
        .find(|w| w.label == "Orbit Guide")
        .expect("Orbit Guide annotation should be recorded while orbiting");
    assert_eq!(guide.value.as_deref(), Some("ring,cross,marks"));
    assert!(guide.bounds[2] - guide.bounds[0] > 100.);
}
