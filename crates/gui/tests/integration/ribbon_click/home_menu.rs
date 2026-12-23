// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::wire::DocumentInfo;

fn has_node(frame: &GuiFrameOutput, name: &str) -> bool {
    let mut names = frame
        .accessible_widgets
        .iter()
        .map(|node| node.label.as_str());
    names.any(|shown| shown == name)
}

fn home_place(frame: &GuiFrameOutput) -> [f32; 2] {
    let mut nodes = frame.accessible_widgets.iter();
    let home = nodes.find(|node| node.role == GuiAccessibleRole::Tab && node.label == "Home");
    let [left, top, right, bottom] = home.expect("the Home tab").bounds;
    [(left + right) / 2., (top + bottom) / 2.]
}

fn press(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest, button: GuiPointerButton) {
    for pressed in [true, false] {
        request.events = vec![GuiInputEvent::PointerButton { button, pressed }];
        engine.frame(request).unwrap();
    }
}

#[test]
fn the_menu_of_home_opens_while_home_is_in_front() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = ribbon_request();
    enter_part(&mut request);
    request.commands.document = Some(1);
    request.commands.documents = vec![DocumentInfo {
        id: 1,
        name: "Bracket".into(),
        visible: true,
        ..Default::default()
    }];
    settle_ribbon(&mut engine, &mut request);
    // Home hides the browser, so its tab is at another place while it is in front.
    for button in [GuiPointerButton::Left, GuiPointerButton::Right] {
        let home = home_place(&engine.frame(&request).unwrap());
        request.events = vec![GuiInputEvent::PointerMoved(home)];
        engine.frame(&request).unwrap();
        press(&mut engine, &mut request, button);
        settle_ribbon(&mut engine, &mut request);
    }
    let shown = engine.frame(&request).unwrap();
    assert!(has_node(&shown, "Close Tabs"));
    assert!(has_node(&shown, "Close All"));
}
