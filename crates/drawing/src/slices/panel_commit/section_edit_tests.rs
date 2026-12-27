// SPDX-License-Identifier: GPL-2.0-only
//! The menu of a cutting line: which line is under the pointer, and the windows of the section
//! (#4434).

use super::tests::{set, started, text};
use crate::{
    model::{
        DrawingDocument, DrawingSectionPropertiesEdit, DrawingSectionSpec, SectionArrowheadStyle,
        SectionDepthMode,
    },
    slices::DrawingCommandSlice,
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolPick};

/// A view with its middle at 100,150 and the section "A" through it.
fn sectioned(bends: &str) -> DrawingDocument {
    let mut doc = DrawingDocument::new();
    doc.set_model_reference("block.opd").unwrap();
    let mut base = started("Drawing.BaseView", &[[100.0, 150.0]]);
    set(&mut base, "name", text("Front"));
    ok(&mut doc, base.as_ref());
    let mut section = started("Drawing.SectionView", &[]);
    let (id, role) = ("Front".to_owned(), "view".to_owned());
    section.on_viewport_pick(ToolPick::Entity { id, role });
    for click in [[100.0, 120.0], [100.0, 180.0], [200.0, 150.0]] {
        section.on_viewport_pick(ToolPick::Point2D(click));
    }
    set(&mut section, "bends", text(bends));
    ok(&mut doc, section.as_ref());
    doc
}

fn ok(doc: &mut DrawingDocument, tool: &dyn InteractiveTool) {
    DrawingCommandSlice::commit_panel(doc, tool, None).unwrap();
}

fn section(doc: &DrawingDocument) -> &DrawingSectionSpec {
    let view = doc.sheets()[0].views.last().unwrap();
    view.section.as_ref().unwrap()
}

fn name(doc: &DrawingDocument) -> String {
    doc.sheets()[0].views.last().unwrap().name.clone()
}

fn choice(label: &str) -> PanelValue {
    PanelValue::Choice(label.into())
}

#[test]
fn a_click_finds_only_the_visible_parts_of_the_line() {
    let mut doc = sectioned("");
    let is_line = |doc: &DrawingDocument, at| doc.section_with_line_at(at, 1.0).is_some();
    assert!(is_line(&doc, [100.5, 150.0]));
    assert!(!is_line(&doc, [80.0, 150.0]));
    let look = section(&doc).arrow_direction();
    let arrow = [100.0 + 5.0 * look[0], 120.0 + 5.0 * look[1]];
    assert!(is_line(&doc, arrow), "an arrow is a part of the line");
    let edit = DrawingSectionPropertiesEdit {
        show_entire_line: Some(false),
        ..Default::default()
    };
    let view = name(&doc);
    doc.edit_section_properties(0, &view, edit).unwrap();
    assert!(!is_line(&doc, [100.5, 150.0]), "the middle is hidden");
    assert!(is_line(&doc, [100.0, 123.0]), "the ends stay");
}

#[test]
fn further_clicks_bend_the_line() {
    let doc = sectioned("120,180;120,200");
    let line = [[0.0, -30.0], [0.0, 30.0], [20.0, 30.0], [20.0, 50.0]];
    assert_eq!(section(&doc).line_points_mm, line);
    let mut tool = started("Drawing.SectionView", &[[100.0, 120.0], [100.0, 180.0]]);
    set(&mut tool, "bends", text("120;180"));
    assert!(DrawingCommandSlice::commit_panel(&mut doc.clone(), tool.as_ref(), None).is_err());
}

#[test]
fn the_window_of_a_section_changes_its_depth_and_its_slice() {
    let mut doc = sectioned("");
    let view = name(&doc);
    let mut tool = DrawingCommandSlice::section_tool(&doc, &view).unwrap();
    let panel = tool.panel_spec();
    assert_eq!(panel.title, "Edit Section Properties");
    assert!(panel.is_valid(), "{:?}", panel.validate());
    set(&mut tool, "depth", choice("Distance"));
    set(&mut tool, "depth_mm", PanelValue::Expression("7".into()));
    set(&mut tool, "include_slice", PanelValue::Toggle(true));
    ok(&mut doc, tool.as_ref());
    let changed = section(&doc);
    assert_eq!(
        (changed.depth_mode, changed.depth_distance_mm),
        (SectionDepthMode::Distance, 7.0)
    );
    assert!(changed.include_slice && !changed.slice_whole_part);
    assert!(DrawingCommandSlice::section_tool(&doc, "Front").is_err());
}

#[test]
fn each_end_of_the_line_has_its_own_arrowhead() {
    let mut doc = sectioned("");
    let view = name(&doc);
    for (is_first, style) in [(true, "Open"), (false, "Circle")] {
        let mut tool = DrawingCommandSlice::arrowhead_tool(&doc, &view, is_first).unwrap();
        assert_eq!(tool.panel_spec().title, "Change Arrowhead");
        set(&mut tool, "arrowhead", choice(style));
        ok(&mut doc, tool.as_ref());
    }
    let changed = section(&doc);
    let styles = [changed.first_arrowhead, changed.second_arrowhead];
    assert_eq!(
        styles,
        [SectionArrowheadStyle::Open, SectionArrowheadStyle::Circle]
    );
}
