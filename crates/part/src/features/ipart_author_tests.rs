// SPDX-License-Identifier: GPL-2.0-only
//! The member table drives the part (#4424).
use super::test_args_fixture::{Fixture, fixture};
use crate::{
    PartDocument,
    ipart_author::draft::{OTHER, PROPERTIES, SUPPRESSION},
};
use oblikovati_api::types::VariantValue;
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec as Control, PanelValue, ToolStepOutcome,
};
use oblikovati_foundation::{DESIGN_TRACKING, DOCUMENT_SUMMARY, Document, FeatureReadKey};
use serde_json::json;

const PRESSED: PanelValue = PanelValue::Toggle(true);

fn chosen(text: &str) -> PanelValue {
    PanelValue::Choice(text.into())
}

fn typed(text: &str) -> PanelValue {
    PanelValue::Text(text.into())
}

/// A box of 10 x 10 mm with the height in the parameter of its extrusion.
fn part() -> Fixture {
    let mut part = fixture();
    part.doc.add_user_parameter("base", "10 mm").unwrap();
    part.add(
        "extrude",
        json!({ "sketchIndex": 0, "distance": "2 * base" }),
    );
    part
}

/// The parameter that drives the height of the box.
fn height(part: &PartDocument) -> (u64, String) {
    let extrusion = part.features().features().last().unwrap();
    let reads = extrusion.definition().reads();
    let mut keys = reads.keys().iter();
    let id = keys.find_map(|key| match key {
        FeatureReadKey::Parameter(id) => Some(*id),
        _ => None,
    });
    let id = id.expect("a parameter");
    (id, part.parameters().get(id).unwrap().name.clone())
}

/// A text of the properties of the document.
fn property(part: &PartDocument, set: &str, name: &str) -> String {
    let properties = &part.base().metadata().properties;
    let found = properties.get(set, name).expect(name);
    match &found.value {
        VariantValue::String(text) => text.clone(),
        other => panic!("{other:?}: expected a text"),
    }
}

fn edit(tool: &mut dyn InteractiveTool, edits: &[(&str, PanelValue)]) {
    for (field, value) in edits {
        let step = tool.on_panel_edit(field, value.clone());
        assert!(
            matches!(step, ToolStepOutcome::Continue { .. }),
            "{field}: {step:?}"
        );
    }
}

fn refusal(tool: &mut dyn InteractiveTool, field: &str, value: PanelValue) -> String {
    match tool.on_panel_edit(field, value) {
        ToolStepOutcome::Rejected { reason } => reason,
        other => panic!("{field}: expected a refusal, got {other:?}"),
    }
}

/// The titles and the shown values of the member table.
fn shown_table(tool: &dyn InteractiveTool) -> (Vec<String>, Vec<Vec<String>>) {
    let spec = tool.panel_spec();
    let mut controls = spec
        .sections
        .into_iter()
        .flat_map(|section| section.controls);
    let table = controls.find_map(|control| match control {
        Control::Table { columns, rows, .. } => Some((columns, rows)),
        _ => None,
    });
    let (columns, rows) = table.expect("a table");
    let value = |cell| match cell {
        Control::TextInput { value, .. } => value,
        Control::EnumChoice { selected, .. } => selected,
        other => panic!("{other:?}: expected a cell"),
    };
    let rows = rows.into_iter();
    let rows = rows.map(|(_, cells)| cells.into_iter().map(value).collect());
    (columns, rows.collect())
}

fn choose(tool: &mut dyn InteractiveTool, tab: &str, label: &str) {
    edit(tool, &[("tab", chosen(tab)), ("item", chosen(label))]);
}

#[test]
fn each_member_has_its_own_height_and_the_active_one_drives_the_part() {
    let mut part = part();
    let (id, name) = height(&part.doc);
    let label = format!(
        "{} {name}",
        part.doc.features().features().last().unwrap().name()
    );
    let mut tool = part.doc.ipart_author();
    edit(
        tool.as_mut(),
        &[
            ("item", chosen(&label)),
            ("add", PRESSED),
            ("row/1", chosen("Insert Row")),
            ("cell/2/0", typed("50 mm")),
        ],
    );
    let (columns, rows) = shown_table(tool.as_ref());
    assert_eq!(columns, ["Member", "Part Number", name.as_str()]);
    let row = |number: &str, value: &str| {
        let name = format!("Arguments-{number}");
        vec![name.clone(), name, value.to_owned()]
    };
    assert_eq!(rows, [row("01", "2 * base"), row("02", "50 mm")]);
    part.doc.adopt_ipart_table(&tool.commit_values()).unwrap();
    part.assert_volume(2.0);

    part.doc.activate_ipart_member(2).unwrap();
    part.assert_volume(5.0);
    let number = property(&part.doc, DESIGN_TRACKING, "Part Number");
    assert_eq!(number, "Arguments-02");

    // A change of the parameter belongs to the active member and stays in its row.
    let mut sheet = part.doc.parameters().clone();
    sheet.set_source(id, "30 mm").unwrap();
    part.doc.replace_parameters(sheet).unwrap();
    part.doc.activate_ipart_member(1).unwrap();
    part.assert_volume(2.0);
    part.doc.activate_ipart_member(2).unwrap();
    part.assert_volume(3.0);
}

#[test]
fn a_member_can_suppress_a_feature_and_the_suppress_command_changes_its_row() {
    let mut part = part();
    let feature = part.doc.features().features().last().unwrap().id();
    let name = part
        .doc
        .features()
        .features()
        .last()
        .unwrap()
        .name()
        .to_owned();
    let mut tool = part.doc.ipart_author();
    choose(tool.as_mut(), SUPPRESSION, &name);
    edit(
        tool.as_mut(),
        &[
            ("add", PRESSED),
            ("row/1", chosen("Insert Row")),
            ("cell/2/0", chosen("Suppress")),
        ],
    );
    part.doc.adopt_ipart_table(&tool.commit_values()).unwrap();
    assert!(!part.doc.feature_suppressed(feature).unwrap());
    part.doc.activate_ipart_member(2).unwrap();
    assert!(part.doc.feature_suppressed(feature).unwrap());

    part.doc.set_suppressed(feature, false).unwrap();
    assert!(!part.doc.feature_suppressed(feature).unwrap());
    let (_, rows) = shown_table(part.doc.ipart_author().as_ref());
    assert_eq!([&rows[0][2], &rows[1][2]], ["Compute", "Compute"]);
}

#[test]
fn a_member_has_properties_and_free_columns() {
    let mut part = part();
    let mut tool = part.doc.ipart_author();
    choose(tool.as_mut(), PROPERTIES, "Category");
    edit(
        tool.as_mut(),
        &[
            ("add", PRESSED),
            ("cell/1/0", typed("Bolt")),
            ("tab", chosen(OTHER)),
            ("add_value", PRESSED),
            ("header", typed("CaptureCode")),
        ],
    );
    let (columns, rows) = shown_table(tool.as_ref());
    assert_eq!(columns[2..], ["Category", "CaptureCode"]);
    assert_eq!(rows[0][2..], ["Bolt", "New Item0"]);
    part.doc.adopt_ipart_table(&tool.commit_values()).unwrap();
    assert_eq!(property(&part.doc, DOCUMENT_SUMMARY, "Category"), "Bolt");

    let mut tool = part.doc.ipart_author();
    edit(
        tool.as_mut(),
        &[("tab", chosen(OTHER)), ("remove", PRESSED)],
    );
    assert_eq!(shown_table(tool.as_ref()).0[2..], ["Category"]);
}

#[test]
fn new_rows_get_their_names_from_the_options() {
    let part = part();
    let mut tool = part.doc.ipart_author();
    edit(
        tool.as_mut(),
        &[
            ("options", PRESSED),
            ("name_prefix", typed("Bolt")),
            ("name_digits", typed("3")),
            ("number_start", typed("10")),
        ],
    );
    assert!(matches!(tool.on_enter(), ToolStepOutcome::Continue { .. }));
    edit(
        tool.as_mut(),
        &[
            ("row/1", chosen("Insert Row")),
            ("cell/1/name", typed("First")),
        ],
    );
    let (_, rows) = shown_table(tool.as_ref());
    assert_eq!(rows[0][0], "First");
    assert_eq!(rows[1], ["Bolt-002", "Arguments-11"]);
    edit(tool.as_mut(), &[("row/2", chosen("Delete Row"))]);
    let one = refusal(tool.as_mut(), "row/1", chosen("Delete Row"));
    assert!(one.contains("more than one member"), "{one}");
}

#[test]
fn cancel_in_the_options_gives_the_table_again_without_the_new_names() {
    let part = part();
    let mut tool = part.doc.ipart_author();
    let names = [("options", PRESSED), ("name_prefix", typed("Bolt"))];
    edit(tool.as_mut(), &names);
    assert_eq!(tool.panel_spec().title, "iPart Author: Options");
    assert!(matches!(tool.on_escape(), ToolStepOutcome::Continue { .. }));
    edit(tool.as_mut(), &[("row/1", chosen("Insert Row"))]);
    let (_, rows) = shown_table(tool.as_ref());
    assert!(!rows[1][0].starts_with("Bolt"), "{rows:?}");
    assert!(matches!(
        tool.on_escape(),
        ToolStepOutcome::Cancelled { .. }
    ));
}

#[test]
fn a_wrong_value_of_any_member_keeps_the_table_open_and_names_the_cell() {
    let mut part = part();
    let mut tool = part.doc.ipart_author();
    edit(
        tool.as_mut(),
        &[
            ("add", PRESSED),
            ("row/1", chosen("Insert Row")),
            ("cell/2/0", typed("50 apples")),
        ],
    );
    let ToolStepOutcome::Rejected { reason } = tool.on_enter() else {
        panic!("a member without a height must not be stored");
    };
    assert!(reason.contains("Arguments-02"), "{reason}");
    assert!(reason.contains("50 apples"), "{reason}");
    for (field, value, expected) in [
        ("tab", chosen("Threads"), "Suppression"),
        ("cell/9/0", typed("1 mm"), "expected a member"),
        ("cell/1/7", typed("1 mm"), "expected a member"),
        ("add", PRESSED, "not in the table"),
        ("volume", typed("1"), "expected"),
    ] {
        let reason = refusal(tool.as_mut(), field, value);
        assert!(reason.contains(expected), "{field}: {reason}");
    }
    edit(tool.as_mut(), &[("options", PRESSED)]);
    for (field, value, expected) in [
        ("name_digits", "many", "expected a whole number"),
        ("volume", "1", "expected a field"),
    ] {
        let reason = refusal(tool.as_mut(), field, typed(value));
        assert!(reason.contains(expected), "{field}: {reason}");
    }
    let nothing = part.doc.adopt_ipart_table(&Default::default()).unwrap_err();
    assert!(nothing.to_string().contains("expected the member table"));
}

#[test]
fn a_column_goes_away_with_its_feature() {
    let mut part = part();
    let feature = part.doc.features().features().last().unwrap().id();
    let name = part.doc.features().get(feature).unwrap().name().to_owned();
    let mut tool = part.doc.ipart_author();
    choose(tool.as_mut(), SUPPRESSION, &name);
    edit(tool.as_mut(), &[("add", PRESSED)]);
    part.doc.adopt_ipart_table(&tool.commit_values()).unwrap();
    part.doc.delete_feature(feature).unwrap();
    assert_eq!(shown_table(part.doc.ipart_author().as_ref()).0.len(), 2);
    part.doc.activate_ipart_member(1).unwrap();
    assert!(part.doc.ipart_factory().unwrap().columns.is_empty());
}
