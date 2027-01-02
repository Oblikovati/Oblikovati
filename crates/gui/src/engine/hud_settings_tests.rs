// SPDX-License-Identifier: GPL-2.0-only
//! HUD Settings in the live frame of the Application Options (#4430).

use crate::{
    GuiAccessibleRole, GuiAccessibleWidget, GuiCommandState, GuiFrameEngine, GuiFrameRequest,
    GuiInputEvent, GuiKey, GuiPointerButton, GuiShellAction,
};
use oblikovati_command_core::SketchApplicationOptions;

struct Options {
    engine: GuiFrameEngine,
    request: GuiFrameRequest,
    actions: Vec<GuiShellAction>,
}

impl Options {
    fn open_hud() -> Self {
        let commands = GuiCommandState {
            document: Some(1),
            document_type: Some(oblikovati_api::types::DOCUMENT_PART),
            authoring: crate::GuiAuthoringContext::Part,
            sketch_options: Some(SketchApplicationOptions::default()),
            ui_scale: Some(Default::default()),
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
        let mut engine = GuiFrameEngine::new().expect("engine");
        engine.panels.preferences.request();
        let actions = Vec::new();
        let mut options = Self {
            engine,
            request,
            actions,
        };
        options.send(Vec::new());
        options.click("Sketch", 1);
        options.click("HUD Settings", 0);
        options
    }

    /// The frames after the events let a window open or close.
    fn send(&mut self, events: Vec<GuiInputEvent>) -> Vec<GuiAccessibleWidget> {
        self.request.events = events;
        let mut widgets = Vec::new();
        for _ in 0..4 {
            let output = self.engine.frame(&self.request).expect("frame");
            self.actions.extend(output.actions);
            widgets = output.accessible_widgets;
            self.request.events.clear();
        }
        widgets
    }

    fn all(&mut self, name: &str) -> Vec<GuiAccessibleWidget> {
        let widgets = self.send(Vec::new()).into_iter();
        let is_control = |role| role != GuiAccessibleRole::Dialog;
        let named = widgets.filter(|it| it.label == name && is_control(it.role));
        named.collect()
    }

    fn click(&mut self, name: &str, index: usize) {
        let found = self.all(name);
        let widget = found
            .get(index)
            .unwrap_or_else(|| panic!("no {name} {index}: {found:?}"));
        let [left, top, right, bottom] = widget.bounds;
        let place = [(left + right) / 2., (top + bottom) / 2.];
        self.send(vec![GuiInputEvent::PointerMoved(place)]);
        let button = GuiPointerButton::Left;
        for pressed in [true, false] {
            self.send(vec![GuiInputEvent::PointerButton { button, pressed }]);
        }
    }

    fn escape(&mut self) {
        let key = GuiKey::Escape;
        for pressed in [true, false] {
            self.send(vec![GuiInputEvent::Key { key, pressed }]);
        }
    }

    fn sent(&self) -> Option<&SketchApplicationOptions> {
        self.actions.iter().find_map(|action| match action {
            GuiShellAction::SetSketchOptions(options) => Some(options),
            _ => None,
        })
    }
}

#[test]
fn the_polar_choice_of_each_input_goes_to_the_options_with_apply() {
    let mut options = Options::open_hud();
    options.click("Polar Coordinates", 0);
    let polar = options.all("Polar Coordinates");
    assert_eq!(
        polar.iter().map(|it| it.checked).collect::<Vec<_>>(),
        [Some(true); 2]
    );
    let cartesian = options.all("Cartesian Coordinates");
    assert_eq!(
        cartesian.iter().map(|it| it.checked).collect::<Vec<_>>(),
        [Some(false); 2]
    );
    options.click("OK", 0);
    assert!(options.all("Polar Coordinates").is_empty());
    assert!(options.sent().is_none(), "Apply sends the edit");
    options.click("Apply", 0);
    let sent = options.sent().expect("the options");
    assert!(!sent.pointer_input_cartesian && !sent.dimension_input_cartesian);
}

/// Stretch-32: the key of Apply does the work of the button, thus Cancel becomes Close.
#[test]
fn the_key_of_apply_presses_the_button_of_the_application_options() {
    let mut options = Options::open_hud();
    options.click("OK", 0);
    assert!(options.engine.press_apply_of_options());
    options.send(Vec::new());
    assert!(options.sent().is_none(), "Apply is gray without an edit");
    options.click("HUD Settings", 0);
    options.click("Polar Coordinates", 0);
    options.click("OK", 0);
    assert!(options.engine.press_apply_of_options());
    options.send(Vec::new());
    let sent = options.sent().expect("the options").clone();
    options.request.commands.sketch_options = Some(sent);
    assert_eq!(options.all("Close").len(), 1);
    assert!(options.engine.dismiss_application_options());
    assert!(!options.engine.press_apply_of_options());
}

#[test]
fn an_input_that_is_off_makes_its_modes_gray() {
    let mut options = Options::open_hud();
    options.click("Enable Pointer Input", 0);
    let modes = options.all("Cartesian Coordinates");
    assert_eq!(
        modes.iter().map(|it| it.enabled).collect::<Vec<_>>(),
        [false, true]
    );
}

#[test]
fn escape_closes_the_settings_without_a_change_and_then_the_options() {
    let mut options = Options::open_hud();
    options.click("Polar Coordinates", 0);
    options.escape();
    assert!(options.all("Polar Coordinates").is_empty());
    assert_eq!(
        options.all("HUD Settings").len(),
        1,
        "the options stay open"
    );
    options.escape();
    assert!(options.all("HUD Settings").is_empty());
    assert!(options.sent().is_none());
}
