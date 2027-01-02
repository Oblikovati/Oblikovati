// SPDX-License-Identifier: GPL-2.0-only
//! A button of a panel that does the same as OK, such as "Fill All" (#4405).

use super::*;
use crate::GuiAccessibleWidget;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

/// A panel with a selection, a text field, and the button.
fn fill_panel(selected_count: usize) -> PropertyPanelSpec {
    let mesh = PanelControlSpec::Selector {
        id: "mesh".into(),
        label: "Mesh".into(),
        kind: oblikovati_command_core::SelectorKind::Face,
        min_count: 1,
        max_count: Some(1),
        selected_count,
    };
    let size = PanelControlSpec::TextInput {
        id: "size".into(),
        label: "Size".into(),
        value: "150".into(),
        required: true,
    };
    let fill = PanelControlSpec::Button {
        id: PanelControlSpec::ACCEPT.into(),
        label: "Fill All".into(),
        enabled: true,
    };
    let mut spec = PropertyPanelSpec::new("Surface.EditMesh", "Fill Holes");
    spec.sections.push(PanelSection {
        id: "fill".into(),
        title: "Fill".into(),
        collapsed: false,
        controls: vec![mesh, size, fill],
    });
    spec
}

struct Window {
    panel: GenericPropertyPanel,
    ctx: crate::test_context::TestContext,
}

impl Window {
    fn new(selected_count: usize) -> Self {
        let mut ctx = crate::test_context::create();
        ctx.set_ini_filename(None);
        ctx.io_mut().display_size = [1024., 768.];
        ctx.fonts().build_rgba32_texture();
        let mut panel = GenericPropertyPanel::default();
        panel.open(fill_panel(selected_count));
        let mut window = Self { panel, ctx };
        window.frame();
        window
    }

    fn frame(&mut self) -> (Vec<GuiAccessibleWidget>, Vec<PropertyPanelEvent>) {
        let guard = crate::accessibility::begin_frame_capture();
        let mut events = Vec::new();
        self.panel.draw(self.ctx.frame(), None, &mut events);
        let widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
        self.ctx.render();
        (widgets, events)
    }

    fn is_enabled(&mut self, label: &str) -> bool {
        let widgets = self.frame().0;
        let found = widgets.iter().find(|it| it.label == label);
        found.expect(label).enabled
    }

    /// All events of a click on this widget and of the two frames after it.
    fn click(&mut self, label: &str) -> Vec<PropertyPanelEvent> {
        let widgets = self.frame().0;
        let found = widgets.iter().find(|it| it.label == label);
        let [left, top, ..] = found.expect(label).bounds;
        self.ctx.io_mut().add_mouse_pos_event([left + 4., top + 4.]);
        let mut events = self.frame().1;
        for pressed in [true, false] {
            let button = imgui::MouseButton::Left;
            self.ctx.io_mut().add_mouse_button_event(button, pressed);
            events.extend(self.frame().1);
        }
        events.extend((0..2).flat_map(|_| self.frame().1));
        events
    }
}

#[test]
fn the_button_is_disabled_when_ok_is_disabled_and_the_panel_tells_why() {
    for (selected, is_enabled) in [(0, false), (1, true)] {
        let mut window = Window::new(selected);
        let states = ["OK", "Fill All"].map(|label| window.is_enabled(label));
        assert_eq!(states, [is_enabled; 2], "{selected} selected");
        let reasons = window.panel.active_spec().unwrap().validate();
        assert_eq!(reasons.is_empty(), is_enabled, "{reasons:?}");
    }
    let mut window = Window::new(0);
    assert_eq!(window.click("Fill All"), window.click("OK"));
}

#[test]
fn ok_that_the_command_does_not_permit_disables_the_button() {
    let mut window = Window::new(1);
    let mut spec = fill_panel(1);
    spec.actions.can_ok = false;
    window.panel.update_spec(spec);
    assert!(!window.is_enabled("Fill All"));
}

/// A panel with the button `id` after the other ones.
fn with_button(id: &str, selected: usize) -> Window {
    let mut window = Window::new(selected);
    let mut spec = fill_panel(selected);
    spec.sections[0].controls.push(PanelControlSpec::Button {
        id: id.into(),
        label: "Extra".into(),
        enabled: true,
    });
    window.panel = GenericPropertyPanel::default();
    window.panel.open(spec);
    window
}

#[test]
fn a_delete_button_changes_its_field_before_ok() {
    let events = with_button(PanelControlSpec::ACCEPT_DELETE, 1).click("Extra");
    let [PropertyPanelEvent::FieldChanged { field_id, .. }, last] = &events[..] else {
        panic!("expected a change and OK, got {events:?}");
    };
    assert_eq!(field_id, PanelControlSpec::ACCEPT_DELETE);
    assert_eq!(*last, PropertyPanelEvent::Ok);
}

#[test]
fn a_done_button_accepts_a_complete_panel_and_closes_another_one() {
    for (selected, expected) in [(1, PropertyPanelEvent::Ok), (0, PropertyPanelEvent::Cancel)] {
        let events = with_button(PanelControlSpec::DONE, selected).click("Extra");
        assert_eq!(events, [expected], "{selected} selected");
    }
}

#[test]
fn a_panel_with_a_preview_button_shows_the_result_only_after_the_press() {
    let mut window = with_button(PanelControlSpec::PREVIEW, 1);
    window.panel.offer_preview();
    assert!(!window.panel.shows_preview());
    assert_eq!(window.click("Extra"), [], "no field changed");
    assert!(window.panel.shows_preview());
}

/// The host gets the event of OK, thus the panel stays open or closes as after OK.
#[test]
fn a_click_gives_the_event_of_ok_one_time() {
    let pressed = |label: &str| {
        let mut window = Window::new(1);
        let events = window.click(label);
        (events, window.panel.is_open())
    };
    let filled = pressed("Fill All");
    assert_eq!(filled.0, [PropertyPanelEvent::Ok]);
    assert_eq!(filled, pressed("OK"));
}

#[test]
fn enter_in_a_field_accepts_the_panel_and_does_not_press_the_button() {
    let mut window = Window::new(1);
    window.panel.focus_field("size");
    window.frame();
    window.frame();
    let mut events = Vec::new();
    for is_down in [true, false] {
        window
            .ctx
            .io_mut()
            .add_key_event(imgui::Key::Enter, is_down);
        events.extend(window.frame().1);
    }
    events.extend(window.frame().1);
    let accepts = events.iter();
    let accepts = accepts.filter(|it| !matches!(it, PropertyPanelEvent::FieldChanged { .. }));
    assert_eq!(
        accepts.collect::<Vec<_>>(),
        [&PropertyPanelEvent::Confirm],
        "{events:?}"
    );
}
