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
        self.click_at([(left + right) / 2., (top + bottom) / 2.])
    }

    fn click_at(&mut self, position: [f32; 2]) -> Vec<String> {
        let button = GuiPointerButton::Left;
        self.send(vec![GuiInputEvent::PointerMoved(position)]);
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

/// The arrow keys turned the view, and the chosen row stayed (#4403).
#[test]
fn a_chosen_row_keeps_the_arrow_keys_until_the_user_clicks_the_view() {
    let mut browser = Browser::new();
    browser.request.commands.browser = Some(crate::GuiModelBrowser {
        has_origin: true,
        ..Default::default()
    });
    let arrows = |browser: &mut Browser| {
        let output = browser.engine.frame(&browser.request).expect("frame");
        output.capture.arrows
    };
    browser.send(Vec::new());
    assert!(!arrows(&mut browser));
    browser.click("YZ Plane");
    assert!(arrows(&mut browser));
    browser.click_at([1200., 600.]);
    assert!(!arrows(&mut browser));
}

/// The first click on the close mark removes the text, and the second one closes the field (#4404).
#[test]
fn find_gives_the_keys_to_the_field_each_time() {
    let mut browser = Browser::new();
    for (typed, clicks) in [("a", 1), ("b", 2), ("c", 1)] {
        browser.click("Find in Model Browser");
        browser.send(vec![GuiInputEvent::Text(typed.into())]);
        assert_eq!(browser.engine.workspace.view.query(), Some(typed));
        for _ in 0..clicks {
            browser.click("×");
        }
    }
}

/// A work plane had no row to follow the size of the model or to stay in its place (#4432).
#[test]
fn a_work_plane_has_rows_for_auto_resize_and_grounded() {
    let id = oblikovati_foundation::DatumFeatureId(7);
    let plane = crate::GuiBrowserFeature {
        id,
        name: "Work Plane1".into(),
        suppressed: false,
        extended: None,
        kind: "Work Plane",
        perf_summary: None,
    };
    let mut browser = Browser::new();
    browser.request.commands.browser = Some(crate::GuiModelBrowser {
        features: vec![plane],
        plane_auto_resize: [(id, false)].into(),
        grounded_planes: [id].into(),
        ..Default::default()
    });
    browser.send(Vec::new());
    let output = browser.engine.frame(&browser.request).expect("frame");
    let row = output.accessible_widgets.iter();
    let row = row
        .clone()
        .find(|it| it.label == "Work Plane1")
        .expect("the row");
    let [left, top, right, bottom] = row.bounds;
    let place = [(left + right) / 2., (top + bottom) / 2.];
    browser.send(vec![GuiInputEvent::PointerMoved(place)]);
    let button = GuiPointerButton::Right;
    for pressed in [true, false] {
        browser.send(vec![GuiInputEvent::PointerButton { button, pressed }]);
    }
    let output = browser.engine.frame(&browser.request).expect("frame");
    for (label, marked) in [("Auto-Resize", false), ("Grounded", true)] {
        let mut widgets = output.accessible_widgets.iter();
        let item = widgets.find(|it| it.label == label).expect("the menu row");
        assert_eq!(item.checked == Some(true), marked, "{item:?}");
    }
}

/// The window kept the setting of an origin plane, thus the file did not have it (#4432).
#[test]
fn the_document_decides_and_receives_auto_resize_of_an_origin_plane() {
    let item = oblikovati_command_core::OriginItem::YzPlane;
    let mut browser = Browser::new();
    browser.request.commands.browser = Some(crate::GuiModelBrowser {
        has_origin: true,
        fixed_origin_planes: Some([item].into()),
        ..Default::default()
    });
    browser.send(Vec::new());
    let place = middle_of_row(&mut browser, "YZ Plane").0;
    browser.send(vec![GuiInputEvent::PointerMoved(place)]);
    let button = GuiPointerButton::Right;
    for pressed in [true, false] {
        browser.send(vec![GuiInputEvent::PointerButton { button, pressed }]);
    }
    let (place, checked) = middle_of_row(&mut browser, "Auto-Resize");
    assert_ne!(checked, Some(true));
    let button = GuiPointerButton::Left;
    let press = |pressed| GuiInputEvent::PointerButton { button, pressed };
    let inputs = [
        GuiInputEvent::PointerMoved(place),
        press(true),
        press(false),
    ];
    let answers = inputs.map(|input| {
        browser.request.events = vec![input];
        browser
            .engine
            .frame(&browser.request)
            .expect("frame")
            .actions
    });
    let choice = crate::GuiBrowserChoice::OriginAutoResize {
        item,
        automatic: true,
    };
    let document = 1;
    let wanted = crate::GuiShellAction::BrowserChoice { document, choice };
    assert!(answers.concat().contains(&wanted), "{answers:?}");
}

fn middle_of_row(browser: &mut Browser, name: &str) -> ([f32; 2], Option<bool>) {
    let shown = browser.engine.frame(&browser.request).expect("frame");
    let mut rows = shown.accessible_widgets.into_iter();
    let row = rows.find(|it| it.label == name);
    let row = row.unwrap_or_else(|| panic!("no row {name:?}"));
    let [left, top, right, bottom] = row.bounds;
    let place = [f32::midpoint(left, right), f32::midpoint(top, bottom)];
    (place, row.checked)
}
