// SPDX-License-Identifier: GPL-2.0-only
//! A typed field shows a live value while it is empty, and a refused value in red (#4430).

use super::*;
use crate::GuiAccessibleWidget;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

fn length_panel(value: &str) -> PropertyPanelSpec {
    let length = PanelControlSpec::TextInput {
        id: "primary".into(),
        label: "Length".into(),
        value: value.into(),
        required: false,
    };
    let mut spec = PropertyPanelSpec::new("Sketch.Line", "Line");
    spec.sections.push(PanelSection {
        id: "size".into(),
        title: "Size".into(),
        collapsed: false,
        controls: vec![length],
    });
    spec
}

/// The value of the field for a screen reader, and the number of red corners in the picture.
fn draw(spec: PropertyPanelSpec) -> (Option<String>, usize) {
    let (widgets, red) = rendered(spec);
    let field = widgets.into_iter().find(|widget| widget.label == "Length");
    (field.and_then(|field| field.value), red)
}

fn rendered(spec: PropertyPanelSpec) -> (Vec<GuiAccessibleWidget>, usize) {
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut shown = (Vec::new(), 0);
    for _ in 0..2 {
        let guard = crate::accessibility::begin_frame_capture();
        panel.draw(ctx.frame(), None, &mut Vec::new());
        let widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
        let lists = ctx.render().draw_lists();
        let is_red = |color: [u8; 4]| color[0] > 200 && color[1] < 80 && color[2] < 100;
        let corners = lists.flat_map(|list| list.vtx_buffer());
        let red = corners.filter(|corner| is_red(corner.col)).count();
        shown = (widgets, red);
    }
    shown
}

#[test]
fn an_empty_field_shows_the_value_at_the_pointer() {
    let mut spec = length_panel("");
    spec.live_values
        .insert("primary".into(), "12.500 mm".into());
    assert_eq!(draw(spec), (Some("12.500 mm".into()), 0));
}

#[test]
fn a_typed_value_hides_the_live_value_and_a_refused_one_is_red() {
    let mut spec = length_panel("0");
    spec.live_values
        .insert("primary".into(), "12.500 mm".into());
    assert_eq!(draw(spec.clone()), (Some("0".into()), 0));
    spec.refused_fields.insert("primary".into());
    let (value, red) = draw(spec);
    assert_eq!(value.as_deref(), Some("0"));
    assert!(red > 0, "expected the refused value in red");
}

#[test]
fn a_locked_field_has_a_lock_with_a_name() {
    let mut spec = length_panel("6 mm");
    let has_lock = |spec| {
        let (widgets, _) = rendered(spec);
        widgets.iter().any(|it| it.label == "Length is locked")
    };
    assert!(!has_lock(spec.clone()));
    spec.locked_fields.insert("primary".into());
    assert!(has_lock(spec));
}

/// Two frames of the panel: a letter goes in the second one. The answer is the changed text.
fn type_into(
    panel: &mut GenericPropertyPanel,
    ctx: &mut imgui::Context,
) -> Vec<PropertyPanelEvent> {
    let mut events = Vec::new();
    for letter in [None, None, Some('7'), None] {
        if let Some(letter) = letter {
            ctx.io_mut().add_input_character(letter);
        }
        panel.draw(ctx.frame(), None, &mut events);
        ctx.render();
    }
    events
}

#[test]
fn a_panel_does_not_take_the_focus_that_another_panel_asked_for() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut panels = [
        GenericPropertyPanel::default(),
        GenericPropertyPanel::default(),
    ];
    for panel in &mut panels {
        panel.open(length_panel(""));
    }
    let [asking, other] = &mut panels;
    asking.focus_field("primary");
    assert_eq!(type_into(other, &mut ctx), []);
    let typed = PropertyPanelEvent::FieldChanged {
        field_id: "primary".into(),
        value: PanelValue::Text("7".into()),
    };
    assert_eq!(type_into(asking, &mut ctx), [typed]);
}

#[test]
fn an_empty_size_is_a_fault_only_when_the_user_can_type_it() {
    let mut spec = length_panel("");
    spec.sections[0].controls = vec![PanelControlSpec::QuantityInput {
        id: "primary".into(),
        label: "Length".into(),
        dimension: oblikovati_foundation::Dimension::Length,
        expression: String::new(),
        parameter_menu: true,
    }];
    let texts = |spec: PropertyPanelSpec| {
        let widgets = rendered(spec).0.into_iter();
        let labels = widgets.map(|widget| widget.label);
        labels.collect::<Vec<_>>()
    };
    let has_fault = |texts: &[String]| texts.iter().any(|text| text.contains("non-empty"));
    assert!(has_fault(&texts(spec.clone())));
    spec.set_enabled("primary", false);
    let waiting = texts(spec);
    assert!(!has_fault(&waiting) && waiting.iter().any(|it| it == "Length menu"));
}
