// SPDX-License-Identifier: GPL-2.0-only
//! OK in a panel changes the drawing, or it says by name what is wrong.

use crate::{
    model::{
        DrawingAnnotationDefinition, DrawingDimensionDefinition, DrawingDimensionKind,
        DrawingDocument, DrawingGeneralTableDefinition, DrawingInspectionShape,
        DrawingToleranceMethod,
    },
    models::DrawingModels,
    slices::DrawingCommandSlice,
};
use oblikovati_command_core::{
    CommandSlice, InteractiveTool, PanelValue, Surface, ToolLaunchMode, ToolPick, ToolStepOutcome,
};

pub(super) fn started(command: &str, clicks: &[[f64; 2]]) -> Box<dyn InteractiveTool> {
    let slice = DrawingCommandSlice::from_command_id(command).unwrap();
    let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Create) else {
        panic!("{command} has a tool");
    };
    for click in clicks {
        tool.on_viewport_pick(ToolPick::Point2D(*click));
    }
    tool
}

pub(super) fn set(tool: &mut Box<dyn InteractiveTool>, field: &str, value: PanelValue) {
    let step = tool.on_panel_edit(field, value);
    assert!(
        matches!(step, ToolStepOutcome::Continue { .. }),
        "{field}: {step:?}"
    );
}

pub(super) fn text(value: &str) -> PanelValue {
    PanelValue::Text(value.into())
}

fn only_table(doc: &DrawingDocument) -> &DrawingGeneralTableDefinition {
    let [DrawingAnnotationDefinition::GeneralTable(table)] = &doc.sheets()[0].annotations[..]
    else {
        panic!("one table, got {:?}", doc.sheets()[0].annotations);
    };
    table
}

#[test]
fn the_table_panel_makes_an_empty_table_at_the_click() {
    let mut doc = DrawingDocument::new();
    let mut tool = started("Drawing.GeneralTable", &[[80.0, 220.0]]);
    set(&mut tool, "columns", PanelValue::Expression("3".into()));
    set(&mut tool, "title", text("CUTS"));
    let done = DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    assert!(done.contains("TABLE"), "{done}");
    let table = only_table(&doc);
    assert_eq!((table.columns.len(), table.rows.len()), (3, 10));
    assert_eq!(
        (table.title.as_str(), table.origin_mm),
        ("CUTS", [80.0, 220.0])
    );
}

#[test]
fn the_table_panel_reads_a_csv_file_with_and_without_headings() {
    // As in the reference application, the first row is not a data row in either case.
    for (headings, first) in [(true, "Item"), (false, "")] {
        let mut doc = DrawingDocument::new();
        let mut tool = started("Drawing.GeneralTable", &[[80.0, 220.0]]);
        set(&mut tool, "source", text("cuts.csv"));
        set(
            &mut tool,
            "first_row_headings",
            PanelValue::Toggle(headings),
        );
        let source = Some("Item,Length\nA,10");
        DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), source).unwrap();
        let table = only_table(&doc);
        assert_eq!(table.columns[0].heading, first);
        assert_eq!(table.rows.len(), 1);
        assert_eq!(table.rows[0].cells, ["A", "10"]);
    }
}

#[test]
fn a_source_replaces_the_numbers_of_columns_and_rows() {
    let shown = |tool: &dyn InteractiveTool| {
        let sections = tool.panel_spec().sections;
        let controls = sections.iter().flat_map(|section| &section.controls);
        controls.map(|it| it.id().to_owned()).collect::<Vec<_>>()
    };
    let mut tool = started("Drawing.GeneralTable", &[]);
    let fields = shown(tool.as_ref());
    assert_eq!(fields[..4], ["source", "select_view", "browse", "columns"]);
    set(&mut tool, "source", text("cuts.csv"));
    let fields = shown(tool.as_ref());
    assert_eq!(fields[3..5], ["first_row_headings", "title"]);
}

#[test]
fn the_table_panel_refuses_a_count_that_is_not_a_table() {
    for count in ["0", "2.5", "many", "1000000"] {
        let mut doc = DrawingDocument::new();
        let mut tool = started("Drawing.GeneralTable", &[[80.0, 220.0]]);
        set(&mut tool, "columns", PanelValue::Expression(count.into()));
        let refused = DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None);
        let refused = refused.unwrap_err().to_string();
        assert!(
            refused.contains(count) && refused.contains("columns"),
            "{refused}"
        );
        assert!(doc.sheets()[0].annotations.is_empty());
    }
}

pub(super) fn drawing_with_a_dimension(name: &str) -> DrawingDocument {
    let (a, b) = ([0.0, 0.0], [25.0, 0.0]);
    let kind = DrawingDimensionKind::LinearHorizontal;
    let dimension = DrawingDimensionDefinition::new(name, "Front", kind, a, b, [12.5, 8.0], 25.0);
    let mut doc = DrawingDocument::new();
    doc.add_drawing_dimension(0, dimension).unwrap();
    doc
}

#[test]
fn the_dimension_panel_shows_and_changes_the_dimension() {
    let mut doc = drawing_with_a_dimension("WIDTH");
    let mut tool =
        DrawingCommandSlice::dimension_tool(&doc, &DrawingModels::default(), "WIDTH").unwrap();
    assert_eq!(tool.panel_spec().title, "Edit Dimension");
    let before = doc.dimensions_on_sheet(0)[0].clone();
    let mut unchanged = before.clone();
    unchanged.precision = Some(2);
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    assert_eq!(
        *doc.dimensions_on_sheet(0)[0],
        unchanged,
        "OK without a change"
    );

    set(&mut tool, "text", text("2X <<>> TYP"));
    set(
        &mut tool,
        "tolerance",
        PanelValue::Choice("Symmetric".into()),
    );
    set(&mut tool, "upper", PanelValue::Expression("0.05".into()));
    set(&mut tool, "inspected", PanelValue::Toggle(true));
    set(&mut tool, "shape", PanelValue::Choice("Rounded".into()));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    let after = doc.dimensions_on_sheet(0)[0];
    assert_eq!(after.text_template, "2X <<>> TYP");
    assert_eq!(after.tolerance_method, DrawingToleranceMethod::Symmetric);
    assert_eq!(after.upper_tolerance, 0.05);
    assert_eq!(after.inspection_shape, DrawingInspectionShape::Rounded);

    set(&mut tool, "text", text("no value"));
    let refused = DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None);
    assert!(refused.unwrap_err().to_string().contains("no value"));
}

#[test]
fn a_dimension_shows_a_fit_and_its_own_text() {
    let mut doc = drawing_with_a_dimension("WIDTH");
    let mut tool =
        DrawingCommandSlice::dimension_tool(&doc, &DrawingModels::default(), "WIDTH").unwrap();
    let is_enabled = |tool: &dyn InteractiveTool, field: &str| {
        !tool.panel_spec().disabled_fields.contains(field)
    };
    assert!(!is_enabled(tool.as_ref(), "hole") && !is_enabled(tool.as_ref(), "override"));
    tool.on_panel_edit(
        "tolerance",
        PanelValue::Choice("Limits/Fits - Show tolerance".into()),
    );
    tool.on_panel_edit("hole", PanelValue::Choice("H8".into()));
    tool.on_panel_edit("first_inside", PanelValue::Toggle(false));
    tool.on_panel_edit("overridden", PanelValue::Toggle(true));
    assert!(is_enabled(tool.as_ref(), "hole") && is_enabled(tool.as_ref(), "override"));
    assert!(!is_enabled(tool.as_ref(), "upper"));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    let dimension = doc.dimensions_on_sheet(0)[0];
    assert_eq!(dimension.hole_fit, "H8");
    assert!(!dimension.first_arrowhead_inside && dimension.override_displayed_value);
    assert!(!dimension.displayed_value_override.is_empty());
}
