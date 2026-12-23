// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral unit tests for general table layout/types/CRUD, custom tables, parts lists, and revisions.
use super::general_table::{
    DrawingGeneralTableDefinition, TableColumnUnitFormat, TableDataSource, TableDirection,
    TableHeadingPlacement, TableJustification, TableRowDefinition, TableSortKey,
    TableWrapDirection,
};
use super::general_table_types::{
    TableDecimalMarker, TableLengthUnit, TableNumberFormat, TableUnitType,
};
use super::{DrawingAnnotationDefinition, DrawingDocument, DrawingRevisionRow};
use super::{
    parts_list::{DrawingPartsListRow, DrawingPartsListSource},
    table::DrawingTableLabel,
};

fn assert_pt_near(actual: [f64; 2], expected: [f64; 2]) {
    assert!((actual[0] - expected[0]).abs() < 1e-6);
    assert!((actual[1] - expected[1]).abs() < 1e-6);
}

fn texts(labels: &[DrawingTableLabel]) -> Vec<&str> {
    labels.iter().map(|label| label.text.as_str()).collect()
}

struct StubBom(Result<Vec<DrawingPartsListRow>, String>);

impl DrawingPartsListSource for StubBom {
    fn parts_list_rows(&self, _model_reference: &str) -> Result<Vec<DrawingPartsListRow>, String> {
        self.0.clone()
    }
}

fn populated_table(rows: &[&[&str]]) -> DrawingGeneralTableDefinition {
    let cols = rows.first().map_or(2, |r| r.len());
    let mut table = DrawingGeneralTableDefinition::empty("T1", [20.0, 200.0], cols, 0);
    table.rows = rows
        .iter()
        .map(|cells| TableRowDefinition {
            cells: cells.iter().map(|s| (*s).into()).collect(),
            visible: true,
            wrap_at_row: false,
            source_derived: false,
            source_key: None,
            static_value: false,
        })
        .collect();
    table
}

fn bom_row(item: u32, pn: &str, desc: &str, quantity: u32) -> DrawingPartsListRow {
    DrawingPartsListRow {
        item,
        part_number: pn.into(),
        description: desc.into(),
        quantity,
    }
}

fn rev_row(rev: &str, date: &str, desc: &str) -> DrawingRevisionRow {
    DrawingRevisionRow {
        revision: rev.into(),
        date: date.into(),
        description: desc.into(),
    }
}

#[test]
fn general_table_types_labels_unit_format_transitions_and_serde() {
    assert_eq!(
        TableDirection::ALL.map(TableDirection::label),
        ["Top-Down", "Bottom-Up"]
    );
    assert_eq!(
        TableHeadingPlacement::ALL
            .map(TableHeadingPlacement::label)
            .join(","),
        "Top,Bottom,No Heading"
    );
    assert_eq!(
        TableWrapDirection::ALL.map(TableWrapDirection::label),
        ["Left", "Right"]
    );
    assert_eq!(
        TableJustification::ALL.map(TableJustification::label),
        ["Left", "Center", "Right"]
    );
    assert_eq!(
        TableUnitType::ALL.map(TableUnitType::label).join(","),
        "Length,Angularity,Volume,Mass,Unitless"
    );
    assert_eq!(
        TableNumberFormat::ALL
            .map(TableNumberFormat::label)
            .join(","),
        "Fraction Not Stacked,Fraction Horizontal,Fraction Diagonal,Decimal"
    );
    assert_eq!(
        TableLengthUnit::ALL.map(TableLengthUnit::label).join(","),
        "inches,millimeters,centimeters,meters,feet,yards,miles,microns"
    );
    assert_eq!(
        TableDecimalMarker::ALL.map(TableDecimalMarker::label),
        ["Period (.)", "Comma (,)"]
    );

    let mut fmt = TableColumnUnitFormat::default();
    assert!(fmt.format_enabled() && !fmt.fractional_scale_enabled());

    fmt.set_format(TableNumberFormat::FractionDiagonal);
    assert!(fmt.fractional_scale_enabled() && fmt.precision == "1/16");
    fmt.precision = "1/32".into();
    fmt.set_format(TableNumberFormat::FractionHorizontal);
    assert_eq!(fmt.precision, "1/32"); // preserves valid fractional precision

    fmt.set_units(TableLengthUnit::Feet);
    assert!(fmt.format_enabled());
    fmt.set_units(TableLengthUnit::Millimeters);
    assert!(!fmt.format_enabled() && !fmt.fractional_scale_enabled());
    assert_eq!(fmt.format, TableNumberFormat::Decimal);
    assert_eq!(fmt.precision, "0.12");

    fmt.unit_type = TableUnitType::Mass;
    fmt.units = TableLengthUnit::Inches;
    assert!(!fmt.format_enabled());
    fmt.precision = "custom".into();
    fmt.set_format(TableNumberFormat::Decimal);
    assert_eq!(fmt.precision, "0.12");

    // Serde defaults and round-trip.
    let minimal = r#"{"name":"T","originMm":[0,0],"columns":[{"id":0,"heading":"H"}]}"#;
    let parsed: DrawingGeneralTableDefinition = serde_json::from_str(minimal).unwrap();
    assert_eq!(parsed.title, "TABLE");
    assert_eq!(parsed.auto_wrap_count, 20);
    assert_eq!(parsed.columns[0].width_mm, 28.0);
    let back: DrawingGeneralTableDefinition =
        serde_json::from_str(&serde_json::to_string(&parsed).unwrap()).unwrap();
    assert_eq!(back, parsed);
}

#[test]
fn general_table_ops_validation_sorting_column_moves_and_doc_crud() {
    let mut empty = DrawingGeneralTableDefinition::empty("G", [10.0, 20.0], 0, 1);
    assert_eq!(empty.columns.len(), 1);
    assert!(empty.source_filename().is_none() && empty.csv_path().is_none());
    assert_eq!(empty.browser_label(), "G");
    assert!(!empty.is_csv_out_of_date() && !empty.apply_csv_update("A\n1\n"));

    empty.rotate_by(-90);
    assert_eq!(empty.rotation_deg, 270);
    empty.rotate_by(90);
    assert_eq!(empty.rotation_deg, 0);

    // Validation errors: blank name, non-finite origin, empty columns.
    let mut bad_name = empty.clone();
    bad_name.name = "  ".into();
    let mut bad_origin = empty.clone();
    bad_origin.origin_mm = [f64::NAN, 0.0];
    let mut bad_cols = empty;
    bad_cols.columns.clear();
    assert!(bad_name.validate().is_err());
    assert!(bad_origin.validate().is_err());
    assert!(bad_cols.validate().is_err());

    // Column moves with short row padding, row insert/remove, and numeric/tie-breaker sort.
    let mut t = populated_table(&[&["B", "10"], &["A", "2"], &["A", "10"], &["B"]]);
    assert!(!t.move_column_up(0) && !t.move_column_down(1) && t.move_column_down(0));
    assert_eq!(t.columns[0].heading, "Column 2");
    assert_eq!(t.rows[3].cells, ["", "B"]); // resized before swap
    assert!(t.move_column_up(1) && t.columns[0].heading == "Column 1");

    t.sort_rows(&[]); // no-op
    let keys = [
        TableSortKey {
            column_index: 0,
            ascending: true,
        },
        TableSortKey {
            column_index: 1,
            ascending: false,
        },
    ];
    t.sort_rows(&keys);
    let ordered: Vec<&[String]> = t.rows.iter().map(|r| r.cells.as_slice()).collect();
    assert_eq!(ordered[0], ["A", "10"]);
    assert_eq!(ordered[1], ["A", "2"]);
    assert_eq!(ordered[2], ["B", "10"]);
    assert_eq!(ordered[3], ["B", ""]);

    t.rows[0].source_derived = true;
    assert!(!t.remove_row(0) && !t.remove_row(99) && t.remove_row(3));
    t.insert_row_after(99);
    assert_eq!(t.rows.len(), 4);

    // Document CRUD & CSV update reconciliation.
    let mut doc = DrawingDocument::new();
    assert!(doc.general_tables_on_sheet(9).is_empty());
    assert_eq!(doc.next_general_table_name(9, "T"), "T");

    let csv_path = "/tmp/nonexistent-parts-table.csv";
    let mut csv_tbl = DrawingGeneralTableDefinition::from_csv(
        "",
        [10.0, 100.0],
        csv_path,
        "K,V\nX,1\nY,2\n",
        true,
    )
    .unwrap();
    assert_eq!(
        csv_tbl.source_filename().as_deref(),
        Some("nonexistent-parts-table.csv")
    );
    assert_eq!(csv_tbl.browser_label(), " (nonexistent-parts-table.csv)");
    assert!(!csv_tbl.is_csv_out_of_date() && !csv_tbl.apply_csv_update("   \n"));
    assert!(!csv_tbl.apply_csv_update("K,V\nX,1\nY,2\n")); // unchanged
    csv_tbl.rows[0].static_value = true; // protects row 0 from overwrite

    assert_eq!(doc.add_general_table(0, csv_tbl.clone()).unwrap(), "TABLE");
    assert_eq!(doc.add_general_table(0, csv_tbl).unwrap(), "TABLE:2");
    assert_eq!(doc.general_tables_on_sheet(0).len(), 2);

    assert_eq!(
        doc.update_general_tables_for_csv(0, csv_path, "K,V\nX,99\nY,20\n")
            .unwrap(),
        2
    );
    let mut edited = doc.general_table(0, "TABLE").unwrap().clone();
    assert_eq!(edited.rows[0].cells, ["X", "1"]); // static_value preserved
    assert_eq!(edited.rows[1].cells, ["Y", "20"]);
    assert_eq!(
        doc.update_general_tables_for_csv(0, "/other.csv", "K,V\nZ,3\n")
            .unwrap(),
        0
    );

    edited.title = "UPDATED".into();
    doc.update_general_table(0, edited).unwrap();
    assert_eq!(doc.general_table(0, "TABLE").unwrap().title, "UPDATED");
    let missing = DrawingGeneralTableDefinition::empty("MISSING", [0.0, 0.0], 1, 0);
    assert!(doc.update_general_table(0, missing).is_err());

    assert!(doc.delete_general_table(0, "TABLE").unwrap());
    assert!(!doc.delete_general_table(0, "TABLE").unwrap());
    assert!(DrawingGeneralTableDefinition::from_csv("E", [0.0, 0.0], "e.csv", "", true).is_err());
    assert!(matches!(
        doc.general_table(0, "TABLE:2").unwrap().source,
        TableDataSource::Csv { .. }
    ));
}

#[test]
fn custom_table_presentation_unique_naming_and_validation() {
    let mut doc = DrawingDocument::new();
    let t1 = doc
        .add_custom_table(
            "Finish",
            [10.0, 100.0],
            vec!["ZONE".into(), "NOTE".into()],
            vec![Some(vec!["A1".into()]), None],
        )
        .unwrap();
    let t2 = doc
        .add_custom_table("Finish", [10.0, 60.0], vec!["COL".into()], vec![])
        .unwrap();
    assert_eq!(t1.name(), "Finish");
    assert_ne!(t2.name(), "Finish");

    let pres = t1.authored_table_presentation().unwrap();
    assert_eq!(pres.row_count, 2);
    assert_eq!(texts(&pres.labels), ["ZONE", "NOTE", "A1", "", "", ""]);
    assert_pt_near(pres.labels[0].center, [28.0, 96.0]);
    assert_pt_near(pres.labels[0].cell_size, [36.0, 8.0]);
    assert_eq!(pres.lines.len(), 7); // 4 horizontal + 3 vertical

    let note = doc.add_note("N", [5.0, 5.0], "hello", [0.0, 0.0]).unwrap();
    assert!(note.authored_table_presentation().is_none());

    for (name, hdrs, rows) in [
        ("Bad1", vec![], vec![]),
        ("Bad2", vec!["A\0B".into()], vec![]),
        ("Bad3", vec!["A".into()], vec![Some(vec!["x\0y".into()])]),
    ] {
        assert!(doc.add_custom_table(name, [0.0, 0.0], hdrs, rows).is_err());
    }
}

#[test]
fn parts_list_evaluation_validation_and_model_reference_enforcement() {
    let mut doc = DrawingDocument::new();
    let ok_bom = StubBom(Ok(vec![
        bom_row(1, "BRK-01", "Bracket", 2),
        bom_row(2, "BLT-M6", "Hex Bolt", 4),
    ]));
    let err_bom = StubBom(Err("assembly not loaded".into()));

    assert!(doc.evaluate_parts_lists(0, &ok_bom).unwrap().is_empty());
    assert!(doc.evaluate_parts_lists(5, &ok_bom).is_err());

    let pl = DrawingAnnotationDefinition::parts_list("BOM:1", [20.0, 220.0]).unwrap();
    assert!(pl.requires_model());
    assert!(DrawingAnnotationDefinition::parts_list("", [0.0, 0.0]).is_err());
    assert!(DrawingAnnotationDefinition::parts_list("Bad", [f64::INFINITY, 0.0]).is_err());

    assert!(doc.add_annotation_definition(0, pl.clone()).is_err());
    doc.set_model_reference("asm.oba").unwrap();
    doc.add_annotation_definition(0, pl.clone()).unwrap();
    assert!(doc.set_model_reference("").is_err());

    let pres = pl.evaluate_parts_list("asm.oba", &ok_bom).unwrap();
    assert_eq!((pres.row_count, pres.lines.len()), (2, 9));
    let expected = "ITEM,PART NUMBER,DESCRIPTION,QTY,1,BRK-01,Bracket,2,2,BLT-M6,Hex Bolt,4";
    assert_eq!(texts(&pres.labels).join(","), expected);

    let note = doc.add_note("Note", [5.0, 5.0], "hi", [0.0, 0.0]).unwrap();
    assert!(note.evaluate_parts_list("asm.oba", &ok_bom).is_err());
    assert!(pl.evaluate_parts_list("", &ok_bom).is_err());
    assert!(pl.evaluate_parts_list("asm.oba", &err_bom).is_err());

    let pl2 = DrawingAnnotationDefinition::parts_list("BOM:2", [150.0, 220.0]).unwrap();
    doc.add_annotation_definition(0, pl2).unwrap();
    let evaluated = doc.evaluate_parts_lists(0, &ok_bom).unwrap();
    let names: Vec<&str> = evaluated.iter().map(|(n, _)| n.as_str()).collect();
    assert_eq!(names, ["BOM:1", "BOM:2"]);
    assert!(doc.evaluate_parts_lists(0, &err_bom).is_err());
}

#[test]
fn revision_table_and_revision_tag_presentations_and_validation() {
    let mut doc = DrawingDocument::new();
    let rows = vec![
        rev_row("A", "2026-01-10", "Initial release"),
        rev_row("B", "2026-02-14", "Chamfer updated"),
    ];
    let rev_table = doc
        .add_revision_table("RevTable", [10.0, 260.0], rows)
        .unwrap();
    let pres = rev_table.authored_table_presentation().unwrap();
    assert_eq!((pres.row_count, pres.lines.len()), (2, 8));
    let expected = "REV,DATE,DESCRIPTION,A,2026-01-10,Initial release,B,2026-02-14,Chamfer updated";
    assert_eq!(texts(&pres.labels).join(","), expected);

    assert!(doc.add_revision_table("Empty", [0.0, 0.0], vec![]).is_err());
    assert!(
        doc.add_revision_table("Nul", [0.0, 0.0], vec![rev_row("A", "", "bad\0")])
            .is_err()
    );

    let tag = doc.add_revision_tag("RevTag", [120.0, 80.0], "B").unwrap();
    let tag_pres = tag.revision_tag_presentation().unwrap();
    assert_eq!(tag_pres.text, "B");
    assert_pt_near(tag_pres.text_center_mm, [120.0, 78.0]);
    assert_eq!(
        tag_pres.segments_mm,
        [
            [[120.0, 86.0], [114.0, 74.0]],
            [[114.0, 74.0], [126.0, 74.0]],
            [[126.0, 74.0], [120.0, 86.0]],
        ]
    );
    assert!(rev_table.revision_tag_presentation().is_none());
    assert!(doc.add_revision_tag("EmptyTag", [10.0, 10.0], " ").is_err());
}
