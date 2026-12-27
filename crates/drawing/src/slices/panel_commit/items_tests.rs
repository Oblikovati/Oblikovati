// SPDX-License-Identifier: GPL-2.0-only
//! The browser opens and deletes the changes of a view (#4434).

use super::{
    tests::{set, started},
    views_tests::{drawing, last, ok, on_front, refusal, view},
};
use crate::{
    model::{
        DrawingBreakOrientation, DrawingBreakOutDepthMode, DrawingBreakStyle, DrawingCropBoundary,
        DrawingDocument,
    },
    slices::DrawingCommandSlice,
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolPick};
use oblikovati_foundation::SheetSketchShape as Shape;

fn choice(name: &str) -> PanelValue {
    PanelValue::Choice(name.into())
}

fn broken() -> DrawingDocument {
    let mut doc = drawing();
    let ends = [[90.0, 150.0], [110.0, 150.0]];
    ok(&mut doc, on_front("Drawing.BreakView", &ends).as_ref());
    doc
}

#[test]
fn the_panel_of_a_break_has_its_values_and_changes_only_it() {
    let mut doc = broken();
    let before = doc.sheets()[0].views[0].breaks.clone();
    let mut tool = DrawingCommandSlice::item_tool(&doc, "Front", "Break1").unwrap();
    ok(&mut doc, tool.as_ref());
    assert_eq!(
        doc.sheets()[0].views[0].breaks,
        before,
        "OK without a change"
    );
    set(&mut tool, "break_style", choice("Rectangular"));
    set(&mut tool, "orientation", choice("Vertical"));
    ok(&mut doc, tool.as_ref());
    let [changed] = doc.sheets()[0].views[0].breaks.as_slice() else {
        panic!("expected one break");
    };
    assert_eq!(changed.name, "Break1");
    assert_eq!(changed.style, DrawingBreakStyle::Rectangular);
    assert_eq!(changed.orientation, DrawingBreakOrientation::Vertical);
}

#[test]
fn a_deleted_break_is_gone_and_an_unknown_one_is_refused_by_name() {
    let mut doc = broken();
    DrawingCommandSlice::delete_item(&mut doc, "Front", "Break1").unwrap();
    assert!(doc.sheets()[0].views[0].breaks.is_empty());
    let refused = DrawingCommandSlice::delete_item(&mut doc, "Front", "Break1").unwrap_err();
    assert!(refused.to_string().contains("\"Break1\""), "{refused}");
}

#[test]
fn the_guide_follows_the_pointer_and_keeps_the_first_end() {
    let corners = [[60.0, 140.0], [140.0, 160.0]];
    let mut tool = started("Drawing.BreakView", &[]);
    tool.on_viewport_pick(view("Front"));
    let guide = |tool: &dyn InteractiveTool| {
        DrawingCommandSlice::break_guide(tool, corners, [95.0, 150.0]).unwrap()
    };
    let one = guide(tool.as_ref());
    assert_eq!(one.len(), 1);
    assert_eq!(one[0][0], [95.0, 138.0], "2 mm outside of the view");
    tool.on_viewport_pick(ToolPick::Point2D([80.0, 150.0]));
    let two = guide(tool.as_ref());
    assert_eq!([two[0][0][0], two[1][0][0]], [80.0, 95.0]);
    set(&mut tool, "orientation", choice("Vertical"));
    assert_eq!(guide(tool.as_ref())[1][0], [58.0, 150.0], "a level line");
}

/// A sketch on a view with one shape.
fn sketched(doc: &mut DrawingDocument, view: &str, shape: Shape, points: [[f64; 2]; 2]) -> String {
    let name = DrawingCommandSlice::start_sketch(doc, view).unwrap();
    DrawingCommandSlice::draw_in_sketch(doc, (view, &name), shape, points).unwrap();
    name
}

fn picked(role: &str, id: String) -> ToolPick {
    let role = role.to_owned();
    ToolPick::Entity { id, role }
}

fn with_projected() -> (DrawingDocument, String) {
    let mut doc = drawing();
    let place = [[200.0, 150.0]];
    ok(&mut doc, on_front("Drawing.ProjectedView", &place).as_ref());
    let side = last(&doc).name.clone();
    (doc, side)
}

#[test]
fn a_closed_sketch_crops_its_view_and_an_open_one_is_refused() {
    let mut doc = drawing();
    let line = sketched(
        &mut doc,
        "Front",
        Shape::Line,
        [[90.0, 150.0], [95.0, 150.0]],
    );
    let refused = DrawingCommandSlice::crop_with_sketch(&mut doc, "Front", &line).unwrap_err();
    assert!(refused.to_string().contains("closed profile"), "{refused}");
    let circle = sketched(
        &mut doc,
        "Front",
        Shape::Circle,
        [[104.0, 150.0], [104.0, 153.0]],
    );
    DrawingCommandSlice::crop_with_sketch(&mut doc, "Front", &circle).unwrap();
    let crop = doc.sheets()[0].views[0].crop.clone().unwrap();
    let center_mm = [4.0, 0.0];
    let radius_mm = 3.0;
    let expected = DrawingCropBoundary::Circular {
        center_mm,
        radius_mm,
    };
    assert_eq!(
        (crop.boundary, crop.source_sketch),
        (expected, Some(circle))
    );
    let no_size = [[90.0, 150.0], [90.0, 155.0]];
    let place = ("Front", line.as_str());
    let refused = DrawingCommandSlice::draw_in_sketch(&mut doc, place, Shape::Rectangle, no_size);
    assert!(
        refused
            .unwrap_err()
            .to_string()
            .contains("two different points")
    );
}

#[test]
fn a_break_out_waits_for_the_field_of_its_depth_type() {
    let (mut doc, side) = with_projected();
    let circle = [[100.0, 150.0], [104.0, 153.0]];
    let profile = sketched(&mut doc, "Front", Shape::Circle, circle);
    let mut tool = started("Drawing.BreakOutView", &[]);
    tool.on_viewport_pick(view("Front"));
    tool.on_viewport_pick(picked("sketch", format!("Front/{profile}")));
    assert!(!tool.panel_spec().is_valid(), "no depth point");
    set(&mut tool, "depth", choice("To Hole"));
    tool.on_viewport_pick(picked("hole", format!("{side}/203,150")));
    assert!(tool.panel_spec().is_valid());
    ok(&mut doc, tool.as_ref());
    let spec = doc.sheets()[0].views[0].break_outs[0].clone();
    assert_eq!(spec.depth_mode, DrawingBreakOutDepthMode::ToHole);
    assert_eq!(
        (spec.depth_view, spec.depth_point_mm),
        (Some(side), Some([3.0, 0.0]))
    );
}

#[test]
fn the_panel_of_a_break_out_changes_its_depth_type() {
    let mut doc = drawing();
    let circle = [[100.0, 150.0], [104.0, 153.0]];
    let profile = sketched(&mut doc, "Front", Shape::Circle, circle);
    let mut tool = started("Drawing.BreakOutView", &[]);
    tool.on_viewport_pick(view("Front"));
    tool.on_viewport_pick(picked("sketch", format!("Front/{profile}")));
    set(&mut tool, "depth", choice("Through Part"));
    tool.on_viewport_pick(view("Front"));
    ok(&mut doc, tool.as_ref());
    let before = doc.sheets()[0].views[0].break_outs.clone();
    let mut tool = DrawingCommandSlice::item_tool(&doc, "Front", "Break Out1").unwrap();
    ok(&mut doc, tool.as_ref());
    assert_eq!(
        doc.sheets()[0].views[0].break_outs,
        before,
        "OK without a change"
    );
    set(&mut tool, "depth", choice("From Point"));
    assert!(!tool.panel_spec().is_valid(), "no depth point yet");
    tool.on_viewport_pick(ToolPick::Point2D([101.0, 151.0]));
    set(&mut tool, "depth_mm", PanelValue::Expression("4".into()));
    ok(&mut doc, tool.as_ref());
    let changed = &doc.sheets()[0].views[0].break_outs[0];
    assert_eq!(
        (changed.depth_mm, changed.depth_point_mm),
        (4.0, Some([1.0, 1.0]))
    );
}

#[test]
fn a_slice_needs_a_sketch_with_one_line_in_a_related_view() {
    let (mut doc, side) = with_projected();
    let upright = [[200.0, 130.0], [200.0, 170.0]];
    let own = sketched(
        &mut doc,
        "Front",
        Shape::Line,
        [[90.0, 150.0], [95.0, 150.0]],
    );
    let line = sketched(&mut doc, &side, Shape::Line, upright);
    let circle = sketched(&mut doc, &side, Shape::Circle, upright);
    let tool = |sketch: String| {
        let mut tool = started("Drawing.SliceView", &[]);
        tool.on_viewport_pick(view("Front"));
        assert!(!tool.panel_spec().is_valid(), "no sketch");
        tool.on_viewport_pick(picked("sketch", sketch));
        tool
    };
    let other = tool(format!("Front/{own}"));
    assert!(refusal(&mut doc, other.as_ref()).contains("in line with"));
    let round = tool(format!("{side}/{circle}"));
    assert!(refusal(&mut doc, round.as_ref()).contains("one line"));
    ok(&mut doc, tool(format!("{side}/{line}")).as_ref());
    let slice = &doc.sheets()[0].views[0].slices[0];
    assert_eq!(slice.slice_line_mm, [[0.0, -20.0], [0.0, 20.0]]);
    assert_eq!(slice.source_view, side);
}

#[test]
fn the_panel_of_an_overlay_keeps_its_display_and_its_layer() {
    let mut doc = drawing();
    let mut tool = on_front("Drawing.OverlayView", &[]);
    ok(&mut doc, tool.as_ref());
    set(&mut tool, "tangent", PanelValue::Toggle(true));
    let name = doc.sheets()[0].views[0].overlays[0].name.clone();
    let mut tool = DrawingCommandSlice::item_tool(&doc, "Front", &name).unwrap();
    let before = doc.sheets()[0].views[0].overlays.clone();
    assert_eq!(before[0].rendered_label(), "[Primary]");
    ok(&mut doc, tool.as_ref());
    assert_eq!(
        doc.sheets()[0].views[0].overlays,
        before,
        "OK without a change"
    );
    set(&mut tool, "tangent", PanelValue::Toggle(true));
    set(&mut tool, "foreshortened", PanelValue::Toggle(true));
    set(&mut tool, "label", PanelValue::Toggle(false));
    set(&mut tool, "layer", choice("As Parts"));
    ok(&mut doc, tool.as_ref());
    let changed = &doc.sheets()[0].views[0].overlays[0];
    assert!(changed.tangent_edges && changed.foreshortened);
    assert_eq!(
        (changed.layer.label(), changed.rendered_label()),
        ("As Parts", String::new())
    );
}
