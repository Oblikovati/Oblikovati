// SPDX-License-Identifier: GPL-2.0-only
//! A mouse with one wheel reaches each command of a ribbon that is wider than the window (#4405).
use super::*;

fn narrow_part() -> (GuiFrameEngine, GuiFrameRequest) {
    let mut request = ribbon_request();
    request.extent = [420, 360];
    enter_part(&mut request);
    let mut engine = GuiFrameEngine::new().unwrap();
    settle_ribbon(&mut engine, &mut request);
    (engine, request)
}

fn turn_wheel(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    at: [f32; 2],
    turns: f32,
) {
    request.events = vec![GuiInputEvent::PointerMoved(at)];
    engine.frame(request).unwrap();
    request.events = vec![GuiInputEvent::Wheel([0., turns])];
    engine.frame(request).unwrap();
    settle_ribbon(engine, request);
}

#[test]
fn the_wheel_shows_the_last_command_of_a_long_list_and_the_first_one_again() {
    let (mut engine, mut request) = narrow_part();
    request.commands.authoring = GuiAuthoringContext::Sketch;
    settle_ribbon(&mut engine, &mut request);
    open_collapsed_panel(&mut engine, &mut request, "Constrain");
    let first = ribbon_caption(&mut engine, &mut request, "Coincident", true);
    turn_wheel(&mut engine, &mut request, first, -40.);
    let last = ribbon_caption(&mut engine, &mut request, "Tangent", true);
    assert!(last[0] < 420., "the last command: {last:?}");
    turn_wheel(&mut engine, &mut request, last, 40.);
    let again = ribbon_caption(&mut engine, &mut request, "Coincident", true);
    assert_eq!(again, first);
}

#[test]
fn the_wheel_moves_a_row_of_buttons_that_is_wider_than_the_window() {
    let (mut engine, mut request) = narrow_part();
    request.commands.authoring = GuiAuthoringContext::Sketch;
    request.extent[0] = 320;
    settle_ribbon(&mut engine, &mut request);
    turn_wheel(&mut engine, &mut request, [200., 88.], -40.);
    let finish = ribbon_caption(&mut engine, &mut request, "Finish Sketch", false);
    assert!(finish[0] < 320., "Finish Sketch: {finish:?}");
}
