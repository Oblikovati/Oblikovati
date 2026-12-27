// SPDX-License-Identifier: GPL-2.0-only
//! A user makes and changes views with clicks on the sheet and OK (#4399).

use super::tests::set_field;
use crate::runtime::tests::{
    call_wire,
    sheet_view_tests::{block_drawing, click_sheet, named, show},
    sketch_tool_input_tests::Runtime,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiDrawingSheetAction, GuiShellAction, PropertyPanelEvent};
use serde_json::{Value, json};

fn views(rt: &mut Runtime) -> Vec<Value> {
    let listed = call_wire(rt, METHOD_DRAWING_VIEWS_LIST, json!({}));
    listed["views"].as_array().cloned().unwrap_or_default()
}

fn ok(rt: &mut Runtime) {
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    show(rt);
    show(rt);
}

fn is_open(rt: &Runtime) -> bool {
    rt.shell().property_panel().is_open()
}

#[test]
fn an_auxiliary_view_shows_its_guide_before_it_has_a_location() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.AuxiliaryView").unwrap();
    assert_eq!(rt.status_message(), "Select a parent view");
    click_sheet(&mut rt, [100.0, 150.0]);
    assert!(
        rt.status_message()
            .starts_with("Select a linear model edge")
    );
    assert!(rt.shown_sheet_tool().marks.is_empty());
    // The right edge of the view, thus the new view is at its side.
    click_sheet(&mut rt, [120.0, 150.0]);
    assert_eq!(rt.status_message(), "Select the view location");
    let shown = rt.shown_sheet_tool();
    assert_eq!((shown.preview.len(), shown.marks.len()), (1, 1));
    assert!(shown.follows_pointer);
    click_sheet(&mut rt, [200.0, 150.0]);
    assert_eq!(views(&mut rt).len(), 2, "{}", rt.status_message());
    assert!(rt.shown_sheet_tool().preview.is_empty());
}

#[test]
fn a_base_view_in_a_new_drawing_shows_the_part_that_was_in_front() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    let part = json!({"type": "drawing", "name": "second"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    show(&mut rt);
    rt.start_command("Drawing.BaseView").unwrap();
    set_field(&mut rt, "orientation", PanelValue::Choice("Top".into()));
    set_field(
        &mut rt,
        "style",
        PanelValue::Choice("Hidden Line Removed".into()),
    );
    assert_eq!(
        rt.shown_sheet_tool().preview.len(),
        2,
        "the mark of one place"
    );
    assert!(is_open(&rt) && views(&mut rt).is_empty());
    ok(&mut rt);
    assert!(!is_open(&rt), "{}", rt.status_message());
    let added = views(&mut rt);
    assert_eq!(added.len(), 1);
    assert_eq!(added[0]["orientation"], "top");
    let sheet = rt.active_sheet().expect("a sheet");
    assert!(sheet.defects.is_empty(), "{:?}", sheet.defects);
    assert_eq!(sheet.curves.len(), 4, "the outline of the block from above");
    assert!(rt.shown_sheet_tool().preview.is_empty());
    rt.start_command("Edit.Undo").unwrap();
    assert!(views(&mut rt).is_empty());
}

#[test]
fn a_section_and_a_projected_view_come_from_clicks() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.ProjectedView").unwrap();
    click_sheet(&mut rt, [300.0, 250.0]);
    assert_eq!(rt.status_message(), "Parent View: click a view");
    for at in [[100.0, 150.0], [200.0, 152.0]] {
        click_sheet(&mut rt, at);
    }
    ok(&mut rt);
    rt.start_command("Drawing.SectionView").unwrap();
    for at in [[100.0, 150.0], [100.0, 130.0], [100.0, 170.0]] {
        click_sheet(&mut rt, at);
        assert!(!is_open(&rt), "the panel would cover the parent");
    }
    assert!(rt.status_message().ends_with("choose Continue"));
    assert!(rt.finish_sheet_points());
    show(&mut rt);
    assert!(is_open(&rt) && rt.status_message() == "Select view location");
    assert_eq!(rt.shown_sheet_tool().marks.len(), 1, "a preview");
    click_sheet(&mut rt, [300.0, 140.0]);
    assert!(!is_open(&rt), "the location is the last click");
    show(&mut rt);
    let status = rt.status_message().to_owned();
    let added = views(&mut rt);
    let kinds: Vec<_> = added.iter().map(|view| &view["type"]).collect();
    assert_eq!(kinds, ["base", "projected", "section"], "{status}");
    for view in &added {
        let y = view["centerYmm"].as_f64().unwrap();
        // tol:test — the clicks are pixels, but the views are in line exactly.
        assert!((y - 150.0).abs() < 1e-9, "{view}");
    }
    let sheet = rt.active_sheet().expect("a sheet");
    assert!(sheet.defects.is_empty(), "{:?}", sheet.defects);
    assert!(
        named(&rt, "SECTION A-A").is_some(),
        "the browser shows the letter of the section"
    );
}

#[test]
fn a_double_click_on_a_view_edits_it() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.edit_drawing_view("Front").unwrap();
    set_field(&mut rt, "scale", PanelValue::Expression("2:1".into()));
    ok(&mut rt);
    let status = rt.status_message().to_owned();
    let changed = views(&mut rt);
    assert_eq!(
        (changed.len(), &changed[0]["scale"]),
        (1, &json!(2.0)),
        "{status}"
    );
    assert_eq!(rt.active_drawing_panel(), None);
}

#[test]
fn apply_makes_one_view_and_offers_the_next_one() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.BaseView").unwrap();
    rt.handle_property_panel_event(&PropertyPanelEvent::Apply);
    assert_eq!(views(&mut rt).len(), 2);
    assert!(is_open(&rt), "{}", rt.status_message());
}

#[test]
fn the_browser_menu_changes_the_paper_and_opens_a_view() {
    let _lease = crate::test_context::acquire();
    let (mut rt, [_, drawing]) = block_drawing();
    let edit = GuiDrawingSheetAction::EditSheet {
        drawing,
        sheet_index: 0,
    };
    rt.handle_shell_action(&GuiShellAction::DrawingSheet(edit));
    assert!(is_open(&rt), "{}", rt.status_message());
    set_field(&mut rt, "size", PanelValue::Choice("A2".into()));
    ok(&mut rt);
    let sheet = rt.active_sheet().expect("a sheet");
    assert_eq!(sheet.size_mm, [594.0, 420.0]);
    assert_eq!(views(&mut rt).len(), 1);

    let format = GuiDrawingSheetAction::CreateFormat {
        drawing,
        sheet_index: 0,
    };
    rt.handle_shell_action(&GuiShellAction::DrawingSheet(format));
    assert!(is_open(&rt), "{}", rt.status_message());
    set_field(&mut rt, "name", PanelValue::Text("Shop".into()));
    ok(&mut rt);
    let args = json!({"name": "Copy", "format": "Shop"});
    let added = call_wire(&mut rt, METHOD_DRAWING_ADD_SHEET_USING_FORMAT, args);
    assert_eq!(added["sheet"]["size"], "a2");

    let view = "Front".to_owned();
    let edit = GuiDrawingSheetAction::EditView { drawing, view };
    rt.handle_shell_action(&GuiShellAction::DrawingSheet(edit));
    assert_eq!(rt.status_message(), "Editing drawing view Front");
}

/// The views on the screen, which can be more than the views of the drawing.
fn displayed_views(rt: &Runtime) -> Vec<String> {
    let commands = rt.build_frame_commands();
    let mut sheets = commands.drawing_sheets.values();
    let sheet = sheets.next().expect("a sheet").as_ref().expect("a scene");
    sheet.views.iter().map(|(name, _)| name.clone()).collect()
}

/// The user sees a change before OK, and Cancel takes it away without an undo step (#4434).
#[test]
fn the_sheet_shows_the_open_panel_before_ok() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    let before = displayed_views(&rt);
    rt.start_command("Drawing.BaseView").unwrap();
    show(&mut rt);
    show(&mut rt);
    assert_eq!(displayed_views(&rt).len(), before.len() + 1);
    assert_eq!(
        views(&mut rt).len(),
        before.len(),
        "the drawing is the same"
    );
    rt.handle_property_panel_event(&PropertyPanelEvent::Cancel);
    show(&mut rt);
    assert_eq!(displayed_views(&rt), before);
}

#[test]
fn the_menu_of_a_cutting_line_changes_the_section() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.SectionView").unwrap();
    for at in [[100.0, 150.0], [100.0, 130.0], [100.0, 170.0]] {
        click_sheet(&mut rt, at);
    }
    rt.finish_sheet_points();
    click_sheet(&mut rt, [300.0, 150.0]);
    let section = views(&mut rt)[1].clone();
    let view = section["name"].as_str().unwrap().to_owned();
    let drawing = rt.active_drawing().unwrap();
    let mut run = |action| {
        rt.run_section_action(&action).unwrap();
        show(&mut rt);
    };
    run(GuiDrawingSheetAction::ReverseSection {
        drawing,
        view: view.clone(),
    });
    let entire = false;
    run(GuiDrawingSheetAction::ShowSectionLine {
        drawing,
        view: view.clone(),
        entire,
    });
    run(GuiDrawingSheetAction::EditSection {
        drawing,
        view: view.clone(),
    });
    assert_eq!(views(&mut rt)[1]["sectionReverse"], true);
    let near = |rt: &Runtime, y| rt.workspace.section_line_near([100.0, y], 1.0).is_some();
    assert!(near(&rt, 133.0) && !near(&rt, 150.0));
    set_field(&mut rt, "depth", PanelValue::Choice("Distance".into()));
    ok(&mut rt);
    assert_eq!(views(&mut rt)[1]["sectionDepthMm"], 10.0);
}

#[test]
fn the_cutting_line_opens_as_a_sketch_and_gets_a_leg() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.SectionView").unwrap();
    for at in [[100.0, 150.0], [100.0, 130.0], [100.0, 170.0]] {
        click_sheet(&mut rt, at);
    }
    rt.finish_sheet_points();
    click_sheet(&mut rt, [300.0, 150.0]);
    let view = views(&mut rt)[1]["name"].as_str().unwrap().to_owned();
    let points = |rt: &Runtime| rt.workspace.section_line_sketch(&view).unwrap().2;
    let before = points(&rt);
    let drawing = rt.active_drawing().unwrap();
    let edit = GuiDrawingSheetAction::EditSectionLine {
        drawing,
        view: view.clone(),
    };
    rt.run_section_action(&edit).unwrap();
    assert!(rt.status_message().contains("Drawing Sketch"));
    assert_eq!(rt.open_sketch_lines(), std::slice::from_ref(&before));
    let last = *before.last().unwrap();
    for (command, count) in [("Drawing.SketchCircle", 0), ("Drawing.SketchLine", 1)] {
        rt.start_command(command).unwrap();
        for at in [last, [120.0, last[1]]] {
            click_sheet(&mut rt, at);
        }
        assert_eq!(points(&rt).len(), before.len() + count, "{command}");
    }
    rt.start_command("Drawing.FinishSketch").unwrap();
    assert!(rt.open_sketch_lines().is_empty());
}

#[test]
fn the_menu_of_a_fence_opens_the_window_of_its_detail() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = block_drawing();
    rt.start_command("Drawing.DetailView").unwrap();
    assert_eq!(rt.status_message(), "Select a view");
    let clicks = [[90.0, 143.0], [101.0, 151.0], [109.0, 151.0]];
    let guides = ["fence center", "end point", "view location"];
    for (at, guide) in clicks.into_iter().zip(guides) {
        click_sheet(&mut rt, at);
        let status = rt.status_message();
        assert!(status.contains(guide), "{guide}: {status}");
    }
    click_sheet(&mut rt, [250.0, 150.0]);
    let all = views(&mut rt);
    let view = all[1]["name"].as_str().unwrap().to_owned();
    let found = rt.workspace.detail_fence_near([93.0, 151.0], 1.0);
    assert_eq!(found, Some(view.as_str()));
    let drawing = rt.active_drawing().unwrap();
    let edit = GuiDrawingSheetAction::EditDetail { drawing, view };
    rt.run_section_action(&edit).unwrap();
    show(&mut rt);
    let lines = |rt: &Runtime| rt.active_sheet().unwrap().strokes.len();
    let before = lines(&rt);
    set_field(&mut rt, "connection_line", PanelValue::Toggle(true));
    ok(&mut rt);
    assert_eq!(lines(&rt), before + 1, "{}", rt.status_message());
}
