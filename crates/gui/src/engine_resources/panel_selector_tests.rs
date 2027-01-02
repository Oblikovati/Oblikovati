// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{GuiAuthoringContext, GuiInputEvent, GuiKey, GuiPointerButton};
use crate::{ribbon::RibbonTab, ribbon_panels::RibbonPanel};

#[test]
fn sketch_parameters_panel_starts_hidden_between_format_and_exit() {
    let state = GuiCommandState {
        document: Some(7),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        authoring: GuiAuthoringContext::Sketch,
        ..Default::default()
    };
    let panels = crate::ribbon_panels::panels_for(RibbonTab::Sketch, &state);
    let index = |panel| {
        panels
            .iter()
            .position(|candidate| *candidate == panel)
            .unwrap()
    };
    assert!(index(RibbonPanel::Format) < index(RibbonPanel::Parameters));
    assert!(index(RibbonPanel::Parameters) < index(RibbonPanel::Exit));
    let display = crate::application::ribbon_display::RibbonDisplayState::default();
    assert!(
        display
            .hidden_panels
            .contains(&(RibbonTab::Sketch, RibbonPanel::Parameters))
    );
    assert!(
        display
            .hidden_panels
            .contains(&(RibbonTab::Model, RibbonPanel::Parameters))
    );
}

fn part_request() -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [1440, 900],
        events: Vec::new(),
        commands: GuiCommandState {
            document: Some(7),
            document_type: Some(oblikovati_api::types::DOCUMENT_PART),
            authoring: GuiAuthoringContext::Part,
            ..Default::default()
        },
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1.; 2],
    }
}
fn settle(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest) {
    request.events.clear();
    for _ in 0..8 {
        assert!(owner.frame(request).unwrap().actions.is_empty());
    }
}
fn pointer_frame(
    owner: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    event: GuiInputEvent,
) -> GuiFrame {
    request.events = vec![event];
    let output = owner.frame(request).unwrap();
    assert!(output.actions.is_empty());
    output.draws
}
fn click(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest, point: [f32; 2]) -> GuiFrame {
    pointer_frame(owner, request, GuiInputEvent::PointerMoved(point));
    let button = |pressed| GuiInputEvent::PointerButton {
        button: GuiPointerButton::Left,
        pressed,
    };
    pointer_frame(owner, request, button(true));
    let released = pointer_frame(owner, request, button(false));
    settle(owner, request);
    released
}
#[test]
fn direct_panel_selector_toggles_repeatedly_without_closing_and_escape_dismisses_it() {
    for backing in [1., 2.] {
        direct_selector_round_trip(backing);
    }
}
#[test]
fn clicking_panel_selector_again_closes_it_without_changing_visibility() {
    let mut owner = GuiFrameEngine::new().unwrap();
    let mut request = part_request();
    settle(&mut owner, &mut request);
    let before = owner.ribbon.display.hidden_panels.clone();
    click(&mut owner, &mut request, [1418., 45.]);
    assert!(
        owner.frame_state.popup_was_open,
        "expected the direct panel list"
    );
    click(&mut owner, &mut request, [1418., 45.]);
    assert!(
        !owner.frame_state.popup_was_open,
        "expected the direct panel list to close"
    );
    assert_eq!(owner.ribbon.display.hidden_panels, before);
}
#[test]
fn keyboard_moves_and_toggles_a_panel_without_closing_the_selector() {
    for activate in [GuiKey::Space, GuiKey::Enter] {
        keyboard_panel_round_trip(activate);
    }
}
#[test]
fn home_and_end_keep_the_focused_panel_row() {
    for key in [GuiKey::Home, GuiKey::End] {
        let mut owner = GuiFrameEngine::new().unwrap();
        let mut request = part_request();
        settle(&mut owner, &mut request);
        focus_create_in_panel_selector(&mut owner, &mut request);
        press_key(&mut owner, &mut request, key);
        press_key(&mut owner, &mut request, GuiKey::Space);
        assert!(
            owner
                .ribbon
                .display
                .hidden_panels
                .contains(&(RibbonTab::Model, RibbonPanel::PartCreate)),
            "{key:?}: expected Create to remain focused"
        );
        assert!(
            owner.frame_state.popup_was_open,
            "{key:?}: expected selector to remain open"
        );
    }
}
fn keyboard_panel_round_trip(activate: GuiKey) {
    let mut owner = GuiFrameEngine::new().unwrap();
    let mut request = part_request();
    settle(&mut owner, &mut request);
    focus_create_in_panel_selector(&mut owner, &mut request);
    let key = (RibbonTab::Model, RibbonPanel::PartCreate);
    assert!(!owner.ribbon.display.hidden_panels.contains(&key));
    for hidden in [true, false] {
        press_key(&mut owner, &mut request, activate);
        assert_eq!(
            owner.ribbon.display.hidden_panels.contains(&key),
            hidden,
            "hidden panels: {:?}",
            owner.ribbon.display.hidden_panels
        );
        assert!(owner.frame_state.popup_was_open);
    }
}
fn focus_create_in_panel_selector(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest) {
    click(owner, request, [1418., 45.]);
    // Create follows Sketch and Primitives, even when Primitives is hidden.
    for _ in 0..3 {
        press_key(owner, request, GuiKey::DownArrow);
    }
}

#[test]
fn keyboard_wraps_from_first_to_last_panel() {
    let mut owner = GuiFrameEngine::new().unwrap();
    let mut request = part_request();
    settle(&mut owner, &mut request);
    click(&mut owner, &mut request, [1418., 45.]);
    press_key(&mut owner, &mut request, GuiKey::DownArrow);
    press_key(&mut owner, &mut request, GuiKey::UpArrow);
    press_key(&mut owner, &mut request, GuiKey::Space);
    assert!(
        owner
            .ribbon
            .display
            .hidden_panels
            .contains(&(RibbonTab::Model, RibbonPanel::PartPrint)),
        "expected the last panel to be hidden after wrapping focus"
    );
    assert!(owner.frame_state.popup_was_open);
}
fn press_key(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest, key: GuiKey) {
    for pressed in [true, false] {
        pointer_frame(owner, request, GuiInputEvent::Key { key, pressed });
    }
    settle(owner, request);
}
fn direct_selector_round_trip(backing: f32) {
    let mut owner = GuiFrameEngine::new().unwrap();
    let mut request = part_request();
    request.extent = request.extent.map(|value| (value as f32 * backing) as u32);
    request.framebuffer_scale = [backing; 2];
    settle(&mut owner, &mut request);
    let key = (RibbonTab::Model, RibbonPanel::Parameters);
    assert!(owner.ribbon.display.hidden_panels.contains(&key));
    click(&mut owner, &mut request, [1418. * backing, 45. * backing]);
    assert!(
        owner.frame_state.popup_was_open,
        "expected the direct panel list"
    );
    toggle_parameter_twice(&mut owner, &mut request, backing);
    dismiss_selector(&mut owner, &mut request);
    assert!(!owner.frame_state.popup_was_open);
    assert!(owner.ribbon.display.hidden_panels.contains(&key));
}
fn toggle_parameter_twice(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest, backing: f32) {
    let style = owner.context.style();
    let row_height = 13. + 2. * style.frame_padding[1] + style.item_spacing[1];
    let key = (RibbonTab::Model, RibbonPanel::Parameters);
    let index = crate::ribbon_panels::panels_for(key.0, &request.commands)
        .iter()
        .position(|panel| *panel == key.1)
        .unwrap();
    let point = [
        1280.,
        60. + style.window_padding[1] + index as f32 * row_height + 8.,
    ]
    .map(|value| value * backing);
    for hidden in [false, true] {
        let released = click(owner, request, point);
        assert_eq!(owner.ribbon.display.hidden_panels.contains(&key), hidden);
        assert!(
            owner.frame_state.popup_was_open,
            "the panel list must stay open"
        );
        require_parameter_icon_on_release(owner, &released, !hidden);
    }
}
fn require_parameter_icon_on_release(owner: &GuiFrameEngine, released: &GuiFrame, visible: bool) {
    let icon = owner.icons.presentation.key(
        crate::icons::IconGlyph::Parameters,
        crate::icons::IconSize::Large,
    );
    assert_eq!(
        released.batches.iter().any(|batch| batch.texture == icon),
        visible,
        "the release frame must show the updated panel without another input event"
    );
}
fn dismiss_selector(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest) {
    for pressed in [true, false] {
        request.events = vec![GuiInputEvent::Key {
            key: GuiKey::Escape,
            pressed,
        }];
        owner.frame(request).unwrap();
    }
    settle(owner, request);
}

#[test]
fn finish_panel_follows_the_sketch_context_on_each_part_tab() {
    let mut state = GuiCommandState {
        document: Some(7),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        authoring: GuiAuthoringContext::Sketch,
        ..Default::default()
    };
    for tab in [
        RibbonTab::Model,
        RibbonTab::Sketch,
        RibbonTab::Tools,
        RibbonTab::Manage,
        RibbonTab::View,
        RibbonTab::Annotate,
    ] {
        let panels = crate::ribbon_panels::panels_for(tab, &state);
        assert_eq!(
            panels
                .iter()
                .filter(|panel| **panel == RibbonPanel::Exit)
                .count(),
            1,
            "{tab:?}"
        );
        assert_eq!(panels.last(), Some(&RibbonPanel::Exit));
    }
    state.authoring = GuiAuthoringContext::Part;
    for tab in [
        RibbonTab::Model,
        RibbonTab::Tools,
        RibbonTab::Manage,
        RibbonTab::View,
        RibbonTab::Annotate,
    ] {
        assert!(
            !crate::ribbon_panels::panels_for(tab, &state).contains(&RibbonPanel::Exit),
            "{tab:?}"
        );
    }
}

#[test]
fn part_manage_has_its_own_panel_inventory() {
    let part = crate::GuiCommandState {
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        ..Default::default()
    };
    let panels = crate::ribbon_panels::panels_for(RibbonTab::Manage, &part);
    let display = crate::application::ribbon_display::RibbonDisplayState::default();
    assert!(
        panels
            .iter()
            .all(|panel| { !display.hidden_panels.contains(&(RibbonTab::Manage, *panel)) })
    );
    assert_eq!(
        panels
            .into_iter()
            .map(RibbonPanel::label)
            .collect::<Vec<_>>(),
        [
            "Update",
            "Parameters",
            "Manage",
            "Styles and Standards",
            "Insert",
            "Point Cloud",
            "Layout",
            "Author",
            "iLogic",
            "Content Center",
            "Clean Up",
        ]
    );
    assert_eq!(
        crate::ribbon_panels::panels_for(RibbonTab::Manage, &crate::GuiCommandState::default()),
        [RibbonPanel::Parameters]
    );
}

fn place_of(owner: &mut GuiFrameEngine, request: &mut GuiFrameRequest, name: &str) -> [f32; 4] {
    request.events.clear();
    let widgets = owner.frame(request).unwrap().accessible_widgets;
    let found = widgets.iter().find(|it| it.label == name);
    let shown = || widgets.iter().map(|it| &*it.label).collect::<Vec<_>>();
    found
        .unwrap_or_else(|| panic!("expected {name:?}, got {:?}", shown()))
        .bounds
}

/// The display menu was over the button beside it, thus no click could go to the panel list.
#[test]
fn the_display_menu_leaves_the_panel_selector_free() {
    let mut owner = GuiFrameEngine::new().unwrap();
    let mut request = part_request();
    settle(&mut owner, &mut request);
    let middle = |[x, y, right, bottom]: [f32; 4]| [(x + right) / 2., (y + bottom) / 2.];
    let button = place_of(&mut owner, &mut request, "Ribbon Display Options");
    click(&mut owner, &mut request, middle(button));
    settle(&mut owner, &mut request);
    let row = place_of(&mut owner, &mut request, "Minimize to Tabs");
    let selector = place_of(&mut owner, &mut request, "Ribbon panel selector");
    assert!(row[1] >= selector[3], "{row:?} is over {selector:?}");
    click(&mut owner, &mut request, middle(selector));
    settle(&mut owner, &mut request);
    assert!(owner.ribbon.display.selector_open);
}

/// The right-click that closes the list opened the marking menu of the face behind it (#4429).
#[test]
fn a_right_click_behind_the_panel_list_only_chooses_the_face() {
    let mut owner = GuiFrameEngine::new().unwrap();
    let mut request = part_request();
    settle(&mut owner, &mut request);
    let [x, y, right, bottom] = place_of(&mut owner, &mut request, "Ribbon panel selector");
    click(
        &mut owner,
        &mut request,
        [(x + right) / 2., (y + bottom) / 2.],
    );
    settle(&mut owner, &mut request);
    assert!(owner.ribbon.display.selector_open);
    pointer_frame(
        &mut owner,
        &mut request,
        GuiInputEvent::PointerMoved([800., 600.]),
    );
    request.events = vec![GuiInputEvent::PointerButton {
        button: GuiPointerButton::Right,
        pressed: true,
    }];
    let actions = owner.frame(&request).unwrap().actions;
    let chosen = |it: &GuiShellAction| matches!(it, GuiShellAction::ClickModel { .. });
    assert!(actions.iter().any(chosen), "got {actions:?}");
    let menu = |it: &GuiShellAction| matches!(it, GuiShellAction::ContextClickModel { .. });
    assert!(!actions.iter().any(menu), "got {actions:?}");
}
