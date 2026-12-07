// SPDX-License-Identifier: GPL-2.0-only
//! A browser host owns its window frame, so the GUI draws no window controls for it.
use oblikovati_gui::*;

/// Dear ImGui allows one context per process; tests that create an engine take turns.
static GUI_CONTEXT: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn exclusive_gui() -> std::sync::MutexGuard<'static, ()> {
    GUI_CONTEXT
        .lock()
        .unwrap_or_else(|error| error.into_inner())
}

const EXTENT: [u32; 2] = [640, 360];
/// The Close control is the right-most 46-pixel cell of the top bar.
const CLOSE_POINT: [f32; 2] = [EXTENT[0] as f32 - 23., 12.];
/// Free top-bar space above the centered title text and right of Quick Access.
const BAR_POINT: [f32; 2] = [300., 4.];

fn request(chrome: GuiWindowChrome) -> GuiFrameRequest {
    GuiFrameRequest {
        extent: EXTENT,
        status: None,
        events: Vec::new(),
        commands: GuiCommandState {
            window_chrome: chrome,
            ..Default::default()
        },
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
    }
}

fn frame(
    engine: &mut GuiFrameEngine,
    input: &mut GuiFrameRequest,
    events: Vec<GuiInputEvent>,
) -> GuiFrameOutput {
    input.events = events;
    engine.frame(input).unwrap()
}

fn button(pressed: bool) -> GuiInputEvent {
    GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed,
    }
}

fn click(
    engine: &mut GuiFrameEngine,
    input: &mut GuiFrameRequest,
    point: [f32; 2],
) -> GuiFrameOutput {
    frame(engine, input, vec![GuiInputEvent::PointerMoved(point)]);
    frame(engine, input, vec![button(true)]);
    frame(engine, input, vec![button(false)])
}

fn close_actions(chrome: GuiWindowChrome) -> Vec<GuiShellAction> {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut input = request(chrome);
    frame(&mut engine, &mut input, Vec::new());
    click(&mut engine, &mut input, CLOSE_POINT).actions
}

fn bar_double_click_action(chrome: GuiWindowChrome) -> Option<GuiWindowAction> {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut input = request(chrome);
    frame(&mut engine, &mut input, Vec::new());
    click(&mut engine, &mut input, BAR_POINT);
    frame(&mut engine, &mut input, vec![button(true)]).window_action
}

#[test]
fn browser_chrome_has_no_close_control() {
    let _gui = exclusive_gui();
    assert_eq!(
        close_actions(GuiWindowChrome::Application),
        [GuiShellAction::Exit]
    );
    assert!(close_actions(GuiWindowChrome::Browser).is_empty());
}

#[test]
fn browser_chrome_ignores_title_bar_maximize_gesture() {
    let _gui = exclusive_gui();
    assert_eq!(
        bar_double_click_action(GuiWindowChrome::Application),
        Some(GuiWindowAction::ToggleMaximize)
    );
    assert_eq!(bar_double_click_action(GuiWindowChrome::Browser), None);
}

#[test]
fn browser_chrome_exposes_no_focusable_frame_controls() {
    let _gui = exclusive_gui();
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut input = request(GuiWindowChrome::Browser);
    let first = frame(&mut engine, &mut input, Vec::new());
    assert_eq!(first.window_controls.bounds, [[0.; 4]; 3]);
    engine.focus_accessible(GuiAccessibleFocus::Frame(2));
    for _ in 0..4 {
        assert_eq!(
            frame(&mut engine, &mut input, Vec::new())
                .window_controls
                .focused,
            None
        );
    }
}
