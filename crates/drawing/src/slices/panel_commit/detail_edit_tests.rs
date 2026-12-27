// SPDX-License-Identifier: GPL-2.0-only
//! The window that the menu of a fence opens (#4434).

use super::tests::{set, started, text};
use crate::{
    model::{DetailCutoutShape, DetailFenceShape, DrawingDetailSpec, DrawingDocument},
    slices::DrawingCommandSlice,
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolPick};

fn ok(doc: &mut DrawingDocument, tool: &dyn InteractiveTool) {
    DrawingCommandSlice::commit_panel(doc, tool, None).unwrap();
}

/// A view with its middle at 100,150 and a rectangular detail of it.
fn detailed() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let mut base = started("Drawing.BaseView", &[[100.0, 150.0]]);
    set(&mut base, "name", text("Front"));
    ok(&mut doc, base.as_ref());
    let mut detail = started("Drawing.DetailView", &[]);
    let (id, role) = ("Front".to_owned(), "view".to_owned());
    detail.on_viewport_pick(ToolPick::Entity { id, role });
    for click in [[110.0, 150.0], [115.0, 158.0], [200.0, 150.0]] {
        detail.on_viewport_pick(ToolPick::Point2D(click));
    }
    set(&mut detail, "fence", choice("Rectangular"));
    ok(&mut doc, detail.as_ref());
    doc
}

fn spec(doc: &DrawingDocument) -> &DrawingDetailSpec {
    let view = doc.sheets()[0].views.last().unwrap();
    view.detail.as_ref().unwrap()
}

fn choice(label: &str) -> PanelValue {
    PanelValue::Choice(label.into())
}

fn window(doc: &DrawingDocument) -> Box<dyn InteractiveTool> {
    let view = doc.detail_with_fence_at([105.0, 150.0], 1.0);
    let name = &view.expect("the left side of the fence").name;
    DrawingCommandSlice::detail_tool(doc, name).unwrap()
}

fn is_locked(tool: &dyn InteractiveTool, field: &str) -> bool {
    tool.panel_spec().disabled_fields.contains(field)
}

#[test]
fn ok_without_a_change_keeps_the_detail() {
    let mut doc = detailed();
    let before = spec(&doc).clone();
    let tool = window(&doc);
    ok(&mut doc, tool.as_ref());
    assert_eq!(*spec(&doc), before);
    assert_eq!(before.fence_extents_mm, [5.0, 8.0]);
}

#[test]
fn only_a_smooth_cutout_has_a_boundary_and_a_connection_line() {
    let mut doc = detailed();
    let mut tool = window(&doc);
    assert!(is_locked(tool.as_ref(), "attach_fence"));
    set(&mut tool, "cutout", choice("Irregular"));
    for field in ["full_boundary", "connection_line"] {
        assert!(is_locked(tool.as_ref(), field), "{field}");
    }
    ok(&mut doc, tool.as_ref());
    assert_eq!(spec(&doc).cutout_shape, DetailCutoutShape::Irregular);
    assert!(!spec(&doc).full_boundary);

    let mut tool = window(&doc);
    set(&mut tool, "cutout", choice("Smooth"));
    assert!(is_locked(tool.as_ref(), "connection_line"));
    set(&mut tool, "full_boundary", PanelValue::Toggle(true));
    assert!(!is_locked(tool.as_ref(), "connection_line"));
    set(&mut tool, "connection_line", PanelValue::Toggle(true));
    ok(&mut doc, tool.as_ref());
    assert!(spec(&doc).full_boundary && spec(&doc).connection_line);
}

#[test]
fn a_rectangle_becomes_a_circle_that_has_the_longer_side() {
    let mut doc = detailed();
    let mut tool = window(&doc);
    set(&mut tool, "fence", choice("Circular"));
    ok(&mut doc, tool.as_ref());
    assert_eq!(spec(&doc).fence_shape, DetailFenceShape::Circular);
    assert_eq!(spec(&doc).fence_extents_mm, [8.0; 2]);
}

#[test]
fn a_view_without_a_fence_is_refused_by_its_name() {
    let refusal = DrawingCommandSlice::detail_tool(&detailed(), "Front").err();
    assert!(refusal.unwrap().to_string().contains("Front"));
}
