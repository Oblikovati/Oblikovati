// SPDX-License-Identifier: GPL-2.0-only
//! The menus of the fields: the parameters of a quantity, and the style of a choice (#4424).
use super::panel_tests::{click, click_events, draw_once, small_context};
use super::{full_test_panel_spec, *};
use crate::GuiAccessibleRole;

fn open_panel() -> GenericPropertyPanel {
    let mut panel = GenericPropertyPanel::default();
    panel.open(full_test_panel_spec());
    panel
}

#[test]
fn the_menu_of_a_quantity_lists_the_parameters_of_its_dimension() {
    let (mut panel, mut ctx) = (open_panel(), small_context());
    let named = |name: &str, dimension, value: &str| (name.to_owned(), dimension, value.to_owned());
    panel.offer_parameters(vec![
        named("Depth", Dimension::Length, "4 mm"),
        named("Slope", Dimension::Angle, "5 deg"),
    ]);
    click(&mut panel, &mut ctx, "Distance menu");
    let list = click(&mut panel, &mut ctx, "List Parameters");
    assert!(!list.iter().any(|it| it.label.starts_with("Slope")));
    let events = click_events(&mut panel, &mut ctx, "Depth = 4 mm");
    let expected = PropertyPanelEvent::FieldChanged {
        field_id: "distance".into(),
        value: PanelValue::Expression("Depth".into()),
    };
    assert_eq!(events, [expected]);
}

/// A sweep showed only the parameters, thus the user typed the same twist again (#4432).
#[test]
fn the_menu_of_a_quantity_offers_the_accepted_values_again() {
    let (mut panel, mut ctx) = (open_panel(), small_context());
    let value = PanelValue::Expression("45 mm".into());
    panel.edit_field("distance", value.clone());
    let rows = click(&mut panel, &mut ctx, "Distance menu");
    assert!(
        !rows
            .iter()
            .any(|it| it.label == "45 mm" || it.label == "Recent")
    );
    click(&mut panel, &mut ctx, "Distance menu");
    click_events(&mut panel, &mut ctx, "OK");
    panel.open(full_test_panel_spec());
    click(&mut panel, &mut ctx, "Distance menu");
    let rows = draw_once(&mut panel, &mut ctx);
    assert!(rows.iter().any(|it| it.label == "Recent"));
    let events = click_events(&mut panel, &mut ctx, "45 mm");
    let field_id = "distance".into();
    assert_eq!(
        events,
        [PropertyPanelEvent::FieldChanged { field_id, value }]
    );
}

#[test]
fn the_menu_of_a_quantity_opens_the_parameter_table() {
    let (mut panel, mut ctx) = (open_panel(), small_context());
    click(&mut panel, &mut ctx, "Distance menu");
    let events = click_events(&mut panel, &mut ctx, "Parameters");
    let field_id = "distance".into();
    assert_eq!(events, [PropertyPanelEvent::OpenParameters { field_id }]);
}

/// Scale-15: the status bar asks for a dimension when the menu opened.
#[test]
fn the_open_menu_of_a_quantity_offers_a_dimension() {
    let (mut panel, mut ctx) = (open_panel(), small_context());
    let events = click_events(&mut panel, &mut ctx, "Distance menu");
    let (field_id, tool) = ("distance".into(), QuantityTool::Reference);
    assert_eq!(
        events,
        [PropertyPanelEvent::QuantityTool { field_id, tool }]
    );
}

#[test]
fn the_menu_of_a_quantity_starts_a_tool_for_its_field() {
    let (mut panel, mut ctx) = (open_panel(), small_context());
    let tools = [
        QuantityTool::Measure,
        QuantityTool::FeatureDimension,
        QuantityTool::Tolerance,
    ];
    for tool in tools {
        click(&mut panel, &mut ctx, "Distance menu");
        let events = click_events(&mut panel, &mut ctx, tool.label());
        let field_id = "distance".into();
        assert_eq!(
            events,
            [PropertyPanelEvent::QuantityTool { field_id, tool }]
        );
    }
}

#[test]
fn a_row_of_icons_becomes_a_list_and_stays_one_for_the_next_feature() {
    let (mut panel, mut ctx) = (open_panel(), small_context());
    click(&mut panel, &mut ctx, "Operation menu");
    let events = click_events(&mut panel, &mut ctx, "Dropdown");
    assert!(events.is_empty(), "the panel keeps the style: {events:?}");
    let mut spec = full_test_panel_spec();
    spec.title = "Revolve".into();
    panel.open(spec);
    draw_once(&mut panel, &mut ctx);
    let widgets = draw_once(&mut panel, &mut ctx);
    let has_buttons = widgets
        .iter()
        .any(|it| it.role == GuiAccessibleRole::RadioButton);
    assert!(!has_buttons, "{widgets:?}");
    let list = widgets.iter().find(|it| it.label == "Operation");
    assert_eq!(list.unwrap().value.as_deref(), Some("Join"));
    click(&mut panel, &mut ctx, "Operation menu");
    let after = click(&mut panel, &mut ctx, "Icons");
    let buttons = after
        .iter()
        .filter(|it| it.role == GuiAccessibleRole::RadioButton);
    assert_eq!(buttons.count(), 3);
}

/// Without icons for all options the style would have no effect.
#[test]
fn a_list_without_icons_has_no_style_menu() {
    let (mut panel, mut ctx) = (open_panel(), small_context());
    draw_once(&mut panel, &mut ctx);
    let widgets = draw_once(&mut panel, &mut ctx);
    assert!(!widgets.iter().any(|it| it.label == "Direction menu"));
}
