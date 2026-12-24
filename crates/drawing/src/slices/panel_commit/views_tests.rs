// SPDX-License-Identifier: GPL-2.0-only
//! OK in a view panel makes the view that the clicks describe, and Edit changes it.

use super::tests::{set, started, text};
use crate::{
    model::{
        DetailFenceShape, DrawingBaseViewDefinition, DrawingBreakStyle, DrawingDocument,
        SectionDepthMode,
    },
    slices::DrawingCommandSlice,
};
use oblikovati_api::types::{
    BASE_VIEW_LEFT, BASE_VIEW_TOP, DRAFTING_ANSI, FROM_BASE_VIEW_STYLE, SHADED_VIEW_STYLE,
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolPick};

pub(super) fn drawing() -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let mut tool = started("Drawing.BaseView", &[[100.0, 150.0]]);
    set(&mut tool, "name", text("Front"));
    ok(&mut doc, tool.as_ref());
    doc
}

pub(super) fn ok(doc: &mut DrawingDocument, tool: &dyn InteractiveTool) {
    DrawingCommandSlice::commit_panel(doc, tool, None).unwrap();
}

fn refusal(doc: &mut DrawingDocument, tool: &dyn InteractiveTool) -> String {
    let refused = DrawingCommandSlice::commit_panel(doc, tool, None);
    refused.unwrap_err().to_string()
}

/// A tool with a click on the view "Front" and then the clicks.
pub(super) fn on_front(command: &str, clicks: &[[f64; 2]]) -> Box<dyn InteractiveTool> {
    let mut tool = started(command, &[]);
    tool.on_viewport_pick(view("Front"));
    for click in clicks {
        tool.on_viewport_pick(ToolPick::Point2D(*click));
    }
    assert!(
        tool.panel_spec().is_valid(),
        "{:?}",
        tool.panel_spec().validate()
    );
    tool
}

pub(super) fn view(name: &str) -> ToolPick {
    let (id, role) = (name.to_owned(), "view".to_owned());
    ToolPick::Entity { id, role }
}

fn last(doc: &DrawingDocument) -> &DrawingBaseViewDefinition {
    doc.sheets()[0].views.last().unwrap()
}

fn center(view: &DrawingBaseViewDefinition) -> [f64; 2] {
    [view.center_x_mm, view.center_y_mm]
}

fn choice(label: &str) -> PanelValue {
    PanelValue::Choice(label.into())
}

#[test]
fn a_base_view_has_the_values_of_its_panel_at_the_click() {
    let mut doc = DrawingDocument::new();
    let mut tool = started("Drawing.BaseView", &[[80.0, 220.0]]);
    assert!(refusal(&mut doc, tool.as_ref()).contains("referenced document"));
    doc.set_model_reference("block.opd").unwrap();
    set(&mut tool, "orientation", choice("Top"));
    set(&mut tool, "style", choice("Shaded"));
    set(&mut tool, "scale", PanelValue::Expression("1:2".into()));
    ok(&mut doc, tool.as_ref());
    let view = last(&doc);
    assert_eq!(
        (view.orientation, view.style),
        (BASE_VIEW_TOP, SHADED_VIEW_STYLE)
    );
    assert_eq!((view.scale, center(view)), (0.5, [80.0, 220.0]));
    for bad in ["0", "-1", "1:0", "big"] {
        set(&mut tool, "scale", PanelValue::Expression(bad.into()));
        assert!(refusal(&mut doc.clone(), tool.as_ref()).contains(bad));
    }
}

#[test]
fn a_projected_view_is_in_line_with_its_parent() {
    let mut doc = drawing();
    ok(
        &mut doc,
        on_front("Drawing.ProjectedView", &[[200.0, 160.0]]).as_ref(),
    );
    let side = last(&doc);
    assert_eq!(center(side), [200.0, 150.0]);
    // The first angle shows the left side on the right.
    assert_eq!(
        (side.orientation, side.style),
        (BASE_VIEW_LEFT, FROM_BASE_VIEW_STYLE)
    );

    let mut edit = DrawingCommandSlice::view_tool(&doc, 1).unwrap();
    edit.on_viewport_pick(ToolPick::Point2D([110.0, 170.0]));
    ok(&mut doc, edit.as_ref());
    assert_eq!(center(&doc.sheets()[0].views[0]), [110.0, 170.0]);
    assert_eq!(
        center(last(&doc)),
        [200.0, 170.0],
        "it follows only across the line"
    );
}

#[test]
fn a_section_view_has_the_line_the_depth_and_the_direction() {
    let mut doc = drawing();
    let clicks = [[100.0, 130.0], [100.0, 170.0], [200.0, 140.0]];
    let mut tool = on_front("Drawing.SectionView", &clicks);
    set(&mut tool, "depth", choice("Distance"));
    set(&mut tool, "depth_mm", PanelValue::Expression("4".into()));
    set(&mut tool, "reverse", PanelValue::Toggle(true));
    set(&mut tool, "name", text("K"));
    ok(&mut doc, tool.as_ref());
    let view = last(&doc);
    let section = view.section.as_ref().unwrap();
    assert_eq!(section.line_points_mm, [[0.0, -20.0], [0.0, 20.0]]);
    assert_eq!(
        (section.depth_mode, section.depth_distance_mm),
        (SectionDepthMode::Distance, 4.0)
    );
    assert!(section.reversed && section.identifier == "K");
    assert_eq!(center(view), [200.0, 150.0]);

    set(&mut tool, "name", text(""));
    set(&mut tool, "line", choice("Half"));
    ok(&mut doc, tool.as_ref());
    assert_eq!(last(&doc).section_type.as_deref(), Some("half"));
}

#[test]
fn a_stepped_section_keeps_its_line_when_the_user_edits_it() {
    let mut doc = drawing();
    let clicks = [[95.0, 130.0], [105.0, 170.0], [200.0, 150.0]];
    let mut tool = on_front("Drawing.SectionView", &clicks);
    set(&mut tool, "line", choice("Stepped"));
    ok(&mut doc, tool.as_ref());
    let line = [[-5.0, -20.0], [-5.0, 0.0], [5.0, 0.0], [5.0, 20.0]];
    let shown = |doc: &DrawingDocument| last(doc).section.clone().unwrap().line_points_mm;
    assert_eq!(shown(&doc), line);
    let mut edit = DrawingCommandSlice::view_tool(&doc, 2).unwrap();
    set(&mut edit, "reverse", PanelValue::Toggle(true));
    ok(&mut doc, edit.as_ref());
    assert_eq!(shown(&doc), line);
    let mut edit = DrawingCommandSlice::view_tool(&doc, 2).unwrap();
    set(&mut edit, "line", choice("Full"));
    ok(&mut doc, edit.as_ref());
    assert_eq!(shown(&doc), [line[0], line[3]]);
}

#[test]
fn a_detail_view_has_its_fence_and_two_times_the_scale() {
    let mut doc = drawing();
    let clicks = [[110.0, 155.0], [113.0, 159.0], [250.0, 60.0]];
    let mut tool = on_front("Drawing.DetailView", &clicks);
    ok(&mut doc, tool.as_ref());
    let round = last(&doc).detail.clone().unwrap();
    assert_eq!(
        (round.fence_center_mm, round.fence_extents_mm),
        ([10.0, 5.0], [5.0, 5.0])
    );
    assert_eq!((last(&doc).scale, center(last(&doc))), (2.0, [250.0, 60.0]));
    set(&mut tool, "fence", choice("Rectangular"));
    set(&mut tool, "scale", text("4"));
    ok(&mut doc, tool.as_ref());
    let square = last(&doc).detail.clone().unwrap();
    assert_eq!(square.fence_shape, DetailFenceShape::Rectangular);
    assert_eq!(
        (square.fence_extents_mm, last(&doc).scale),
        ([3.0, 4.0], 4.0)
    );
}

#[test]
fn an_auxiliary_view_looks_from_its_side_in_the_third_angle() {
    let mut doc = drawing();
    doc.set_drafting_standard("ansi").unwrap();
    for (ends, at, toward) in [
        ("80,140;120,140", [100.0, 240.0], [0.0, 0.0, 1.0]),
        ("120,140;80,140", [100.0, 240.0], [0.0, 0.0, 1.0]),
        ("80,140;120,140", [100.0, 60.0], [0.0, 0.0, -1.0]),
    ] {
        let mut tool = started("Drawing.AuxiliaryView", &[]);
        tool.on_viewport_pick(view("Front"));
        let (id, role) = (ends.to_owned(), "line".to_owned());
        tool.on_viewport_pick(ToolPick::Entity { id, role });
        tool.on_viewport_pick(ToolPick::Point2D(at));
        ok(&mut doc, tool.as_ref());
        let frame = last(&doc).auxiliary_frame.unwrap();
        assert_eq!((frame.normal, center(last(&doc))), (toward, at), "{ends}");
        assert_eq!(
            frame.x_direction,
            [-1.0, 0.0, 0.0],
            "{ends}: the saved left side"
        );
    }
}

#[test]
fn break_and_break_out_and_slice_change_the_selected_view() {
    let mut doc = drawing();
    ok(
        &mut doc,
        on_front("Drawing.ProjectedView", &[[200.0, 150.0]]).as_ref(),
    );
    let mut tool = on_front("Drawing.BreakView", &[[110.0, 150.0], [95.0, 150.0]]);
    set(&mut tool, "break_style", choice("Rectangular"));
    set(&mut tool, "gap", PanelValue::Expression("3".into()));
    ok(&mut doc, tool.as_ref());
    let mut tool = on_front("Drawing.BreakOutView", &[[100.0, 150.0], [104.0, 153.0]]);
    set(&mut tool, "depth", choice("From Point"));
    ok(&mut doc, tool.as_ref());
    let front = &doc.sheets()[0].views[0];
    let cut = &front.breaks[0];
    assert_eq!(
        (cut.start_offset_mm, cut.end_offset_mm, cut.gap_mm),
        (-5.0, 10.0, 3.0)
    );
    assert_eq!(cut.style, DrawingBreakStyle::Rectangular);
    assert_eq!(front.break_outs[0].depth_mm, 10.0);

    let side = last(&doc).name.clone();
    for (source, is_related) in [("Front", false), (side.as_str(), true)] {
        let mut tool = started("Drawing.SliceView", &[]);
        tool.on_viewport_pick(view("Front"));
        tool.on_viewport_pick(view(source));
        tool.on_viewport_pick(ToolPick::Point2D([200.0, 130.0]));
        tool.on_viewport_pick(ToolPick::Point2D([200.0, 170.0]));
        if !is_related {
            assert!(refusal(&mut doc, tool.as_ref()).contains("in line with"));
            continue;
        }
        ok(&mut doc, tool.as_ref());
        let slice = &doc.sheets()[0].views[0].slices[0];
        assert_eq!(slice.slice_line_mm, [[0.0, -20.0], [0.0, 20.0]]);
        assert_eq!(slice.source_view, side);
    }
}

#[test]
fn ok_without_a_change_keeps_each_view() {
    let mut doc = drawing();
    ok(
        &mut doc,
        on_front("Drawing.ProjectedView", &[[200.0, 150.0]]).as_ref(),
    );
    let line = [[100.0, 130.0], [103.0, 170.0], [30.0, 140.0]];
    ok(&mut doc, on_front("Drawing.SectionView", &line).as_ref());
    let fence = [[110.0, 155.0], [113.0, 159.0], [250.0, 60.0]];
    ok(&mut doc, on_front("Drawing.DetailView", &fence).as_ref());
    let before = doc.sheets()[0].views.clone();
    for ordinal in 1..=before.len() as u64 {
        let tool = DrawingCommandSlice::view_tool(&doc, ordinal).unwrap();
        assert!(tool.panel_spec().is_valid(), "{ordinal}");
        ok(&mut doc, tool.as_ref());
    }
    assert_eq!(doc.sheets()[0].views, before);
    let mut tool = DrawingCommandSlice::view_tool(&doc, 1).unwrap();
    set(&mut tool, "name", text("Other"));
    assert!(refusal(&mut doc, tool.as_ref()).contains("Other"));
}

#[test]
fn center_lines_the_standard_and_the_model_come_from_their_panels() {
    let mut doc = drawing();
    ok(&mut doc, on_front("Drawing.AddCenterline", &[]).as_ref());
    assert_eq!(doc.sheets()[0].annotations.len(), 1);
    let mut tool = started("Drawing.SetStandard", &[]);
    set(&mut tool, "standard", choice("ansi"));
    ok(&mut doc, tool.as_ref());
    assert_eq!(doc.recipe().standard, DRAFTING_ANSI);
    let mut tool = started("Drawing.SetModelReference", &[]);
    assert!(refusal(&mut doc, tool.as_ref()).contains("part or an assembly"));
    set(&mut tool, "model", text("plate.opd"));
    ok(&mut doc, tool.as_ref());
    assert_eq!(doc.model_reference(), "plate.opd");
}

#[test]
fn a_point_is_not_a_view_and_an_overlay_is_refused_by_name() {
    let mut doc = drawing();
    let tool = started("Drawing.ProjectedView", &[[100.0, 150.0], [200.0, 150.0]]);
    assert!(refusal(&mut doc, tool.as_ref()).contains("a click on a view"));
    let tool = on_front("Drawing.OverlayView", &[]);
    assert!(refusal(&mut doc, tool.as_ref()).contains("positional representation"));
}
