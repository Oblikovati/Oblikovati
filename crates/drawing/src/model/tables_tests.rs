// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral unit tests for general table layout/types/CRUD, custom tables, parts lists, and revisions.
use super::general_table::DrawingGeneralTableDefinition;
use super::{DrawingAnnotationDefinition, DrawingDocument, DrawingRevisionRow, TableFirstRow};
use super::{parts_list::DrawingPartsListRow, table::DrawingTableLabel};

fn assert_pt_near(actual: [f64; 2], expected: [f64; 2]) {
    assert!((actual[0] - expected[0]).abs() < 1e-6);
    assert!((actual[1] - expected[1]).abs() < 1e-6);
}

fn texts(labels: &[DrawingTableLabel]) -> Vec<&str> {
    labels.iter().map(|label| label.text.as_str()).collect()
}

fn bom_row(item: i64, pn: &str, desc: &str, quantity: i64) -> DrawingPartsListRow {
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
fn a_general_table_file_can_omit_the_values_that_have_a_default() {
    let minimal = r#"{"name":"T","originMm":[0,0],"columns":[{"id":0,"heading":"H"}]}"#;
    let parsed: DrawingGeneralTableDefinition = serde_json::from_str(minimal).unwrap();
    assert_eq!(parsed.title, "TABLE");
    assert_eq!(parsed.auto_wrap_count, 20);
    assert_eq!(parsed.columns[0].width_mm, 28.0);
    let format = &parsed.columns[0].unit_format;
    assert!(format.format_enabled() && !format.fractional_scale_enabled());
    assert_eq!(format.precision, "0.12");
    let back = serde_json::from_str(&serde_json::to_string(&parsed).unwrap());
    assert_eq!(parsed, back.unwrap());
}

#[test]
fn a_general_table_needs_a_name_a_place_columns_and_positive_sizes() {
    let table = DrawingGeneralTableDefinition::empty("G", [10.0, 20.0], 0, 1);
    assert_eq!(table.columns.len(), 1);
    assert!(table.source_filename().is_none() && table.csv_path().is_none());
    assert_eq!(table.browser_label(), "G");
    table.validate().unwrap();
    type Fault = fn(&mut DrawingGeneralTableDefinition);
    let faults: [(Fault, &str); 5] = [
        (|table| table.name = "  ".into(), "name"),
        (|table| table.origin_mm[0] = f64::NAN, "origin"),
        (|table| table.columns.clear(), "columns"),
        (|table| table.line_spacing = 0.0, "line spacing"),
        (
            |table| table.columns[0].width_mm = -2.0,
            "width of column 1",
        ),
    ];
    for (fault, expected) in faults {
        let mut faulty = table.clone();
        fault(&mut faulty);
        let refused = faulty.validate().unwrap_err().to_string();
        assert!(refused.contains(expected), "{refused}");
    }
}

#[test]
fn an_update_from_a_csv_file_changes_all_tables_of_that_file() {
    let mut doc = DrawingDocument::new();
    assert!(doc.general_tables_on_sheet(9).is_empty());
    assert_eq!(doc.next_general_table_name(9, "T"), "T");
    let (path, csv) = ("/data/parts.csv", "K,V\nX,1\nY,2\n");
    let origin = [10.0, 100.0];
    let table =
        DrawingGeneralTableDefinition::from_csv("", origin, path, csv, TableFirstRow::Headings)
            .unwrap();
    assert_eq!(table.source_filename().as_deref(), Some("parts.csv"));
    assert_eq!(table.browser_label(), " (parts.csv)");
    for name in ["TABLE", "TABLE:2"] {
        assert_eq!(doc.add_general_table(0, table.clone()).unwrap(), name);
    }
    let newer = "K,V\nX,99\nY,20\n";
    let mut update = |path: &str| doc.update_general_tables_for_csv(0, path, newer).unwrap();
    assert_eq!(update("/data/other.csv"), 0);
    assert_eq!((update(path), update(path)), (2, 0));
    let mut edited = doc.general_table(0, "TABLE").unwrap().clone();
    assert_eq!(edited.rows[1].cells, ["Y", "20"]);

    edited.title = "UPDATED".into();
    doc.update_general_table(0, edited).unwrap();
    assert_eq!(doc.general_table(0, "TABLE").unwrap().title, "UPDATED");
    let missing = DrawingGeneralTableDefinition::empty("MISSING", [0.0, 0.0], 1, 0);
    assert!(doc.update_general_table(0, missing).is_err());
    assert!(
        DrawingGeneralTableDefinition::from_csv("E", origin, "e.csv", "", TableFirstRow::Headings)
            .is_err()
    );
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
fn a_parts_list_needs_a_model_and_shows_the_rows_of_the_bom() {
    let mut doc = DrawingDocument::new();
    let bom = [
        bom_row(1, "BRK-01", "Bracket", 2),
        bom_row(2, "BLT-M6", "Hex Bolt", 4),
    ];
    let pl = DrawingAnnotationDefinition::parts_list("BOM:1", [20.0, 220.0]).unwrap();
    assert!(pl.requires_model());
    assert!(DrawingAnnotationDefinition::parts_list("", [0.0, 0.0]).is_err());
    assert!(DrawingAnnotationDefinition::parts_list("Bad", [f64::INFINITY, 0.0]).is_err());

    assert!(doc.add_annotation_definition(0, pl.clone()).is_err());
    doc.set_model_reference("asm.oba").unwrap();
    doc.add_annotation_definition(0, pl.clone()).unwrap();
    assert!(doc.set_model_reference("").is_err());

    let pres = pl.parts_list_presentation(&bom).unwrap();
    assert_eq!((pres.row_count, pres.lines.len()), (2, 9));
    let expected = "ITEM,PART NUMBER,DESCRIPTION,QTY,1,BRK-01,Bracket,2,2,BLT-M6,Hex Bolt,4";
    assert_eq!(texts(&pres.labels).join(","), expected);
    let note = doc.add_note("Note", [5.0, 5.0], "hi", [0.0, 0.0]).unwrap();
    assert!(note.parts_list_presentation(&bom).is_none());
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
