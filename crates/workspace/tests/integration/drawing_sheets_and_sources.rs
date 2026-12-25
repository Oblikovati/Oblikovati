// SPDX-License-Identifier: GPL-2.0-only
//! Sheets, breaks, letters, stepped sections, and tables of a file through the wire (#4427, #4399).

use crate::{
    drawing_dimensions_follow::{block, front_view},
    host_caller::{call, call_err},
    mass_rollup_host::create_document,
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// Do `check` with a new workspace that has the file "cuts.csv".
fn with_host(check: impl FnOnce(&dyn Caller)) {
    let mut files = MemoryDocumentFiles::default();
    let rows = b"Item,Length\nRail,40\n".to_vec();
    files.insert("cuts.csv", rows).unwrap();
    let mut workspace = Workspace::new(files);
    let mut guids = SeqGuids::default();
    check(&WorkspaceHost::new(&mut workspace, &mut guids, "test"));
}

fn sheet_names(host: &dyn Caller) -> Vec<String> {
    let list = call(host, METHOD_DRAWING_LIST_SHEETS, json!({}));
    let sheets = list["sheets"].as_array().unwrap().iter();
    let name = |sheet: &Value| sheet["name"].as_str().unwrap().to_owned();
    sheets.map(name).collect()
}

fn views(host: &dyn Caller) -> usize {
    let list = call(host, METHOD_DRAWING_VIEWS_LIST, json!({}));
    list["views"].as_array().map_or(0, Vec::len)
}

#[test]
fn a_copied_sheet_goes_into_another_drawing_and_one_undo_removes_it() {
    with_host(|host| {
        block(host);
        front_view(host);
        let missing = call_err(host, METHOD_DRAWING_COPY_SHEET, json!({"sheet": "nope"}));
        assert!(missing.contains("nope"), "{missing}");
        let nothing = call_err(host, METHOD_DRAWING_PASTE_SHEET, json!({}));
        assert!(nothing.contains("expected a copied sheet"), "{nothing}");
        let before = sheet_names(host);
        let copied = call(host, METHOD_DRAWING_COPY_SHEET, json!({}));
        assert_eq!(copied["sheet"]["name"], before[0].as_str());
        assert_eq!(
            sheet_names(host),
            before,
            "a copy does not change the drawing"
        );

        create_document(host, "drawing", "Second");
        let pasted = call(host, METHOD_DRAWING_PASTE_SHEET, json!({}));
        let name = pasted["sheet"]["name"].as_str().unwrap();
        assert_eq!(sheet_names(host).last().map(String::as_str), Some(name));
        call(host, METHOD_DRAWING_SET_ACTIVE_SHEET, json!({"name": name}));
        assert_eq!(views(host), 1);
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        assert_eq!(sheet_names(host).len(), 1);
    });
}

#[test]
fn an_edit_changes_only_the_given_fields_of_a_sheet() {
    with_host(|host| {
        create_document(host, "drawing", "Papers");
        call(
            host,
            METHOD_DRAWING_ADD_SHEET,
            json!({"name": "Second", "size": "a4"}),
        );
        let edit = |request| call(host, METHOD_DRAWING_EDIT_SHEET, request)["sheet"].clone();
        let renamed = edit(json!({"name": "Details"}));
        assert_eq!([&renamed["name"], &renamed["size"]], ["Details", "a4"]);
        let custom =
            edit(json!({"sheet": "Details", "size": "custom", "widthMm": 500., "heightMm": 200.}));
        assert_eq!([&custom["widthMm"], &custom["heightMm"]], [500., 200.]);
        let wider = edit(json!({"widthMm": 600.}));
        assert_eq!([&wider["widthMm"], &wider["heightMm"]], [600., 200.]);
        let paper = edit(json!({"size": "a3", "orientation": "landscape"}));
        assert_eq!([&paper["widthMm"], &paper["heightMm"]], [420., 297.]);

        let first = sheet_names(host)[0].clone();
        for (request, expected) in [
            (json!({"name": first}), "unique"),
            (json!({"widthMm": 10.}), "only with the size"),
            (json!({"size": "a99"}), "a99"),
            (json!({"sheet": "nope", "name": "x"}), "nope"),
        ] {
            let refused = call_err(host, METHOD_DRAWING_EDIT_SHEET, request);
            assert!(refused.contains(expected), "{refused}");
        }
    });
}

#[test]
fn a_view_tells_its_breaks_and_a_break_can_go_away() {
    with_host(|host| {
        block(host);
        front_view(host);
        let gap = json!({"parentView": "Front", "gapStartMm": -5., "gapEndMm": 5.});
        let broken = call(host, METHOD_DRAWING_VIEWS_ADD_BREAK, gap)["view"].clone();
        let name = broken["breakNames"][0].clone();
        assert!(name.is_string(), "{broken}");
        let wrong = json!({"view": "Front", "break": "nope"});
        let refused = call_err(host, METHOD_DRAWING_VIEWS_DELETE_BREAK, wrong);
        assert!(refused.contains("nope"), "{refused}");
        let request = json!({"view": "Front", "break": name});
        let whole = call(host, METHOD_DRAWING_VIEWS_DELETE_BREAK, request);
        assert!(whole["view"].get("breakNames").is_none(), "{whole}");
    });
}

fn section(points: Value) -> Value {
    json!({
        "parentView": "Front", "x1": 0., "y1": 0., "x2": 0., "y2": 0.,
        "centerXmm": 100., "centerYmm": 200., "fullDepth": true, "points": points
    })
}

#[test]
fn a_stepped_section_has_a_letter_and_refuses_lines_that_it_cannot_show_flat() {
    with_host(|host| {
        block(host);
        front_view(host);
        let stepped = json!([[70., 95.], [100., 95.], [100., 105.], [130., 105.]]);
        let shown = call(host, METHOD_DRAWING_VIEWS_ADD_SECTION, section(stepped));
        assert_eq!(shown["view"]["letter"], "A");
        assert!(
            shown["view"]["visibleCount"].as_i64().unwrap() > 0,
            "{shown}"
        );
        for (points, expected) in [
            (json!([[70., 95.]]), "two or more points"),
            (json!([[70., 95.], [70., 95.]]), "points that are apart"),
            (
                json!([[70., 95.], [100., 95.], [120., 105.]]),
                "parallel or at a right angle",
            ),
            (json!([[70., 95.], [100., 95.], [80., 95.]]), "turns back"),
        ] {
            let refused = call_err(host, METHOD_DRAWING_VIEWS_ADD_SECTION, section(points));
            assert!(refused.contains(expected), "{refused}");
        }
        assert_eq!(views(host), 2);
    });
}

#[test]
fn a_custom_table_takes_its_rows_from_a_file_of_the_host() {
    with_host(|host| {
        create_document(host, "drawing", "Cuts");
        let table = |path: &str| {
            json!({
                "xmm": 20., "ymm": 200., "headers": null, "title": "CUTS",
                "source": {"path": path, "firstRowHeaders": true}
            })
        };
        let method = METHOD_DRAWING_ANNOTATIONS_ADD_CUSTOM_TABLE;
        let refused = call_err(host, method, table("missing.csv"));
        assert!(refused.contains("missing.csv"), "{refused}");
        let added = call(host, method, table("cuts.csv"));
        assert_eq!(added["annotation"]["rowCount"], 1);
        let own = json!({"xmm": 20., "ymm": 100., "headers": ["Zone"]});
        assert_eq!(call(host, method, own)["annotation"]["kind"], "customTable");
        let list = call(host, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
        assert_eq!(list["annotations"].as_array().unwrap().len(), 2);
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        call(host, METHOD_TRANSACTION_UNDO, json!({}));
        let list = call(host, METHOD_DRAWING_ANNOTATIONS_LIST, json!({}));
        assert!(list["annotations"].as_array().is_none_or(Vec::is_empty));
    });
}
