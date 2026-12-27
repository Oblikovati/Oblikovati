// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a view shows the values of its parent, and it locks them while they are linked.

use super::{parse_scale, shown_scale};
use crate::{model::DrawingDocument, slices::DrawingCommandSlice};
use oblikovati_api::types::{FROM_BASE_VIEW_STYLE, SHADED_VIEW_STYLE};
use oblikovati_command_core::{
    CommandSlice, InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, Surface,
    ToolLaunchMode, ToolPick,
};

type Tool = Box<dyn InteractiveTool>;

fn started(doc: &DrawingDocument, command: &str) -> Tool {
    let slice = DrawingCommandSlice::from_command_id(command).unwrap();
    let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Create) else {
        panic!("{command} has a tool");
    };
    DrawingCommandSlice::start_panel(doc, tool.as_mut(), Some("block.opd")).unwrap();
    tool
}

fn set(tool: &mut Tool, field: &str, value: PanelValue) {
    tool.on_panel_edit(field, value);
}

fn commit(doc: &mut DrawingDocument, tool: &Tool) {
    DrawingCommandSlice::commit_panel(doc, tool.as_ref(), None).unwrap();
}

fn select(doc: &DrawingDocument, tool: &mut Tool, name: &str) {
    let (id, role) = (name.to_owned(), "view".to_owned());
    tool.on_viewport_pick(ToolPick::Entity { id, role });
    DrawingCommandSlice::follow_parent(doc, tool.as_mut()).unwrap();
}

fn value(panel: &PropertyPanelSpec, field: &str) -> Option<String> {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.find_map(|control| match control {
        PanelControlSpec::TextInput { id, value, .. } if id == field => Some(value.clone()),
        PanelControlSpec::QuantityInput { id, expression, .. } if id == field => {
            Some(expression.clone())
        }
        PanelControlSpec::EnumChoice { id, selected, .. } if id == field => Some(selected.clone()),
        _ => None,
    })
}

/// A drawing with a shaded base view at 1:100 and a view below it.
fn drawing() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let mut tool = started(&doc, "Drawing.BaseView");
    set(&mut tool, "scale", PanelValue::Expression("1:100".into()));
    set(&mut tool, "style", PanelValue::Choice("Shaded".into()));
    tool.on_viewport_pick(ToolPick::Point2D([210.0, 60.0]));
    commit(&mut doc, &tool);
    doc
}

#[test]
fn a_new_base_view_is_in_the_middle_and_a_click_adds_a_view_in_line_with_it() {
    let doc = drawing();
    let views = &doc.sheets()[0].views;
    let shown: Vec<_> = views
        .iter()
        .map(|view| (view.name.as_str(), [view.center_x_mm, view.center_y_mm]))
        .collect();
    assert_eq!(
        shown,
        [("VIEW:1", [210.0, 148.5]), ("VIEW:2", [210.0, 60.0])]
    );
    assert_eq!(views[1].parent_view.as_deref(), Some("VIEW:1"));
    assert_eq!((views[0].scale, views[1].scale), (0.01, 0.01));
    assert!(!views[0].show_label(), "a new base view has no label");
}

#[test]
fn a_linked_field_shows_the_value_of_the_parent_and_is_locked() {
    let mut doc = drawing();
    let mut tool = DrawingCommandSlice::view_tool(&doc, 2).unwrap();
    let panel = tool.panel_spec();
    assert_eq!(panel.title, "Drawing View");
    assert_eq!(value(&panel, "scale").as_deref(), Some("1:100"));
    assert_eq!(value(&panel, "style").as_deref(), Some("Shaded"));
    for field in ["model", "scale", "style"] {
        assert!(panel.disabled_fields.contains(field), "{field}");
    }
    set(&mut tool, "scale_link", PanelValue::Toggle(false));
    let panel = tool.panel_spec();
    assert!(!panel.disabled_fields.contains("scale"));
    assert_eq!(value(&panel, "scale").as_deref(), Some("1:100"), "it stays");
    set(&mut tool, "scale", PanelValue::Text("1:4".into()));
    commit(&mut doc, &tool);
    assert_eq!(doc.sheets()[0].views[1].scale, 0.25);

    let mut tool = DrawingCommandSlice::view_tool(&doc, 2).unwrap();
    set(&mut tool, "scale_link", PanelValue::Toggle(true));
    DrawingCommandSlice::follow_parent(&doc, tool.as_mut()).unwrap();
    assert_eq!(value(&tool.panel_spec(), "scale").as_deref(), Some("1:100"));
    commit(&mut doc, &tool);
    assert_eq!(doc.sheets()[0].views[1].scale, 0.01);
}

#[test]
fn a_style_without_its_link_is_the_style_of_the_view() {
    let mut doc = drawing();
    assert_eq!(doc.sheets()[0].views[1].style, FROM_BASE_VIEW_STYLE);
    let mut tool = DrawingCommandSlice::view_tool(&doc, 2).unwrap();
    set(&mut tool, "style_link", PanelValue::Toggle(false));
    commit(&mut doc, &tool);
    assert_eq!(doc.sheets()[0].views[1].style, SHADED_VIEW_STYLE);
}

#[test]
fn a_new_detail_shows_its_letter_and_two_times_the_scale_of_its_parent() {
    let doc = drawing();
    let mut tool = started(&doc, "Drawing.DetailView");
    select(&doc, &mut tool, "VIEW:1");
    let panel = tool.panel_spec();
    assert_eq!(value(&panel, "name").as_deref(), Some("A"));
    assert_eq!(value(&panel, "scale").as_deref(), Some("1:50"));
    assert!(!panel.disabled_fields.contains("scale"));
    assert_eq!(value(&panel, "model"), None, "the parent has the model");
}

#[test]
fn a_projected_view_stands_at_each_click() {
    let mut doc = drawing();
    let mut tool = started(&doc, "Drawing.ProjectedView");
    select(&doc, &mut tool, "VIEW:1");
    for at in [[210.0, 250.0], [400.0, 150.0]] {
        tool.on_viewport_pick(ToolPick::Point2D(at));
    }
    commit(&mut doc, &tool);
    let names: Vec<_> = doc.sheets()[0]
        .views
        .iter()
        .map(|view| &view.name)
        .collect();
    assert_eq!(names, ["VIEW:1", "VIEW:2", "VIEW:3", "VIEW:4"]);
}

#[test]
fn a_scale_is_a_ratio_only_when_the_ratio_is_exact() {
    for (scale, shown) in [
        (0.01, "1:100"),
        (2.0, "2:1"),
        (0.123_456_789, "0.123456789"),
    ] {
        assert_eq!(shown_scale(scale), shown);
        assert_eq!(parse_scale(shown), Some(scale));
    }
    for bad in ["0", "-1", "1:0", "big", "1:-2"] {
        assert_eq!(parse_scale(bad), None, "{bad}");
    }
}
