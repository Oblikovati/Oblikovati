// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the browser and the panels beside it (#4404).

use super::*;
use crate::{GuiInputEvent, GuiKey, GuiPointerButton};

const PREFERENCES: &str = "Display Preferences";
const PREFERENCE: &str = "Show Extended Names";
const LAUNCHER: &str = "Model Browser menu";

struct Browser {
    engine: GuiFrameEngine,
    request: GuiFrameRequest,
}

impl Browser {
    fn new() -> Self {
        let commands = GuiCommandState {
            document: Some(1),
            document_type: Some(oblikovati_api::types::DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Part,
            browser: Some(Default::default()),
            ..Default::default()
        };
        let request = GuiFrameRequest {
            extent: [1920, 1080],
            events: Vec::new(),
            commands,
            status: None,
            delta_seconds: 1. / 60.,
            framebuffer_scale: [1.; 2],
        };
        let engine = GuiFrameEngine::new().expect("engine");
        let mut browser = Self { engine, request };
        browser.send(Vec::new());
        browser
    }

    /// The frames after the events let a popup open or close.
    fn send(&mut self, events: Vec<GuiInputEvent>) -> Vec<String> {
        self.request.events = events;
        let _ = self.engine.frame(&self.request).expect("frame");
        self.request.events.clear();
        for _ in 0..3 {
            let _ = self.engine.frame(&self.request).expect("frame");
        }
        let output = self.engine.frame(&self.request).expect("frame");
        output
            .accessible_widgets
            .into_iter()
            .map(|it| it.label)
            .collect()
    }

    fn click(&mut self, name: &str) -> Vec<String> {
        let widgets = self
            .engine
            .frame(&self.request)
            .expect("frame")
            .accessible_widgets;
        let found = widgets.iter().find(|it| it.label == name);
        let [left, top, right, bottom] = found.unwrap_or_else(|| panic!("no {name}")).bounds;
        let button = GuiPointerButton::Left;
        self.send(vec![GuiInputEvent::PointerMoved([
            (left + right) / 2.,
            (top + bottom) / 2.,
        ])]);
        self.send(vec![GuiInputEvent::PointerButton {
            button,
            pressed: true,
        }]);
        self.send(vec![GuiInputEvent::PointerButton {
            button,
            pressed: false,
        }])
    }

    fn escape(&mut self) -> Vec<String> {
        let key = GuiKey::Escape;
        self.send(vec![GuiInputEvent::Key { key, pressed: true }]);
        self.send(vec![GuiInputEvent::Key {
            key,
            pressed: false,
        }])
    }
}

fn has(names: &[String], name: &str) -> bool {
    names.iter().any(|it| it == name)
}

#[test]
fn escape_closes_the_preferences_and_then_the_menu_of_the_browser() {
    let mut browser = Browser::new();
    assert!(has(&browser.click(LAUNCHER), PREFERENCES));
    assert!(has(&browser.click(PREFERENCES), PREFERENCE));
    let names = browser.escape();
    assert!(!has(&names, PREFERENCE), "got {names:?}");
    let names = browser.escape();
    assert!(!has(&names, PREFERENCES), "got {names:?}");
}

/// The first place of Log is the dock at the left, but the browser is not there any more.
#[test]
fn a_new_panel_opens_beside_a_browser_that_the_user_moved() {
    use crate::{application::workspace_layout::panel_tabs::DockPanel, widget_abi as abi};
    let mut browser = Browser::new();
    assert!(abi::move_window_to("Model", abi::DockSide::Right, 300.));
    browser.send(Vec::new());
    browser.engine.workspace.panels.open_panel(DockPanel::Log);
    browser.send(Vec::new());
    let output = browser.engine.frame(&browser.request).expect("frame");
    let tab = |name: &str| {
        let is_tab = |it: &&crate::GuiAccessibleWidget| {
            it.role == crate::GuiAccessibleRole::Tab && it.label == name
        };
        let found = output.accessible_widgets.iter().find(is_tab);
        found.unwrap_or_else(|| panic!("no tab {name}")).bounds
    };
    let [model, log] = ["Model", "Log"].map(tab);
    assert!(
        model[0] > 1000.,
        "expected Model at the right, got {model:?}"
    );
    let gap = log[0] - model[2];
    assert!(
        (0. ..20.).contains(&gap),
        "expected Log beside {model:?}, got {log:?}"
    );
}

/// The close mark of a short tab covered its middle, thus this click closed the panel.
#[test]
fn a_click_on_a_tab_behind_the_front_one_shows_its_panel() {
    use crate::application::workspace_layout::panel_tabs::DockPanel;
    let mut browser = Browser::new();
    browser.engine.workspace.panels.open_panel(DockPanel::Log);
    browser.send(Vec::new());
    browser.click("Model");
    browser.click("Log");
    let output = browser.engine.frame(&browser.request).expect("frame");
    let is_front = |it: &crate::GuiAccessibleWidget| {
        it.role == crate::GuiAccessibleRole::Tab && it.label == "Log" && it.checked == Some(true)
    };
    assert!(output.accessible_widgets.iter().any(is_front));
}
