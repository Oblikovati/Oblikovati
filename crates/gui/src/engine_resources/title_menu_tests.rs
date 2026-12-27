// SPDX-License-Identifier: GPL-2.0-only
//! A right click on each panel title opens the menu of the ribbon, and the menu stays (#4429).
use super::*;
use crate::ribbon::RibbonTab;
use crate::{GuiAuthoringContext, GuiInputEvent, GuiPointerButton};

fn request(authoring: GuiAuthoringContext) -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [1920, 1000],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(7),
            document_type: Some(oblikovati_api::types::DOCUMENT_PART),
            authoring,
            ..Default::default()
        },
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
    }
}

fn frames(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest, events: Vec<GuiInputEvent>) {
    request.events = events;
    owner.frame(request).unwrap();
    request.events.clear();
    for _ in 0..8 {
        owner.frame(request).unwrap();
    }
}

fn right_click(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest, point: [f32; 2]) {
    let button = |pressed| GuiInputEvent::PointerButton {
        button: GuiPointerButton::Right,
        pressed,
    };
    frames(owner, request, vec![GuiInputEvent::PointerMoved(point)]);
    frames(owner, request, vec![button(true)]);
    frames(owner, request, vec![button(false)]);
}

fn titles(owner: &mut GuiFrameEngine, request: &GuiFrameRequest) -> Vec<(String, [f32; 2])> {
    let shown = owner.frame(request).unwrap().accessible_widgets.into_iter();
    let titles = shown.filter(|it| {
        it.role == crate::GuiAccessibleRole::StaticText && it.label.ends_with(" panel")
    });
    let middle = |it: &crate::GuiAccessibleWidget| {
        let [left, top, right, bottom] = it.bounds;
        [(left + right) / 2., (top + bottom) / 2.]
    };
    titles.map(|it| (it.label.clone(), middle(&it))).collect()
}

fn check_titles(tab: RibbonTab, authoring: GuiAuthoringContext) {
    let mut owner = GuiFrameEngine::new().unwrap();
    owner.panels.home.active = false;
    let mut request = request(authoring);
    owner.ribbon.select_tab(tab);
    frames(&mut owner, &mut request, Vec::new());
    owner.ribbon.select_tab(tab);
    frames(&mut owner, &mut request, Vec::new());
    let all = titles(&mut owner, &request);
    assert!(all.len() > 1, "{tab:?}: expected panel titles, got {all:?}");
    for (title, place) in all {
        right_click(&mut owner, &mut request, place);
        let shown = owner.frame(&request).unwrap().accessible_widgets;
        let is_open = shown.iter().any(|it| it.label == "Show Panels");
        assert!(is_open, "{tab:?}, {title} at {place:?}: expected the menu");
        right_click(&mut owner, &mut request, place);
        let shown = owner.frame(&request).unwrap().accessible_widgets;
        let is_open = shown.iter().any(|it| it.label == "Show Panels");
        assert!(is_open, "{tab:?}, {title}: expected the menu again");
        frames(
            &mut owner,
            &mut request,
            vec![GuiInputEvent::PointerMoved([900., 800.])],
        );
        close(&mut owner, &mut request);
    }
}

fn close(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest) {
    let button = |pressed| GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed,
    };
    frames(owner, request, vec![button(true)]);
    frames(owner, request, vec![button(false)]);
    assert!(
        !owner.frame_state.popup_was_open,
        "expected the menu closed"
    );
}

#[test]
fn each_ribbon_title_of_a_part_opens_the_menu() {
    check_titles(RibbonTab::Model, GuiAuthoringContext::Part);
}

#[test]
fn each_ribbon_title_of_a_sketch_opens_the_menu() {
    check_titles(RibbonTab::Sketch, GuiAuthoringContext::Sketch);
}
