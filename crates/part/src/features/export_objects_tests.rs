// SPDX-License-Identifier: GPL-2.0-only
//! The export status of the objects of a part, and what a derived part gets (#4424).
use super::test_args_fixture::{Fixture, OFF, ON, chosen, fixture};
use crate::{PartCodec, PartDocument, export_objects::COMMAND, feature::FeatureId};
use oblikovati_command_core::{InteractiveTool, PanelControlSpec as Control, ToolStepOutcome};
use serde_json::json;

/// Two solids that do not touch: 1 x 1 x 1 cm, and 1 x 1 x 2 cm.
fn part() -> Fixture {
    let mut part = fixture();
    part.doc.add_user_parameter("width", "20 mm").unwrap();
    let small = json!({ "sketchIndex": 0, "distance": "10 mm" });
    part.add("extrude", small);
    let large = json!({
        "sketchIndex": 0, "distance": "20 mm", "operation": "newbody",
    });
    part.add("extrude", large);
    part
}

fn editor(part: &mut Fixture) -> Box<dyn InteractiveTool> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    part.doc.editor(COMMAND, &evaluated).unwrap()
}

/// The key, the name, and the status of one object.
type Row = (String, String, bool);

/// The title of each section with its rows.
fn shown(tool: &dyn InteractiveTool) -> Vec<(String, Vec<Row>)> {
    let sections = tool.panel_spec().sections.into_iter().skip(1);
    let rows = |controls: Vec<Control>| {
        let rows = controls.into_iter().map(|control| match control {
            Control::Toggle { id, label, checked } => (id, label, checked),
            other => panic!("{other:?}: expected a check box"),
        });
        rows.collect()
    };
    sections.map(|it| (it.title, rows(it.controls))).collect()
}

fn accept(part: &mut Fixture, tool: &mut dyn InteractiveTool) {
    let done = tool.on_enter();
    assert!(
        matches!(done, ToolStepOutcome::Committed { .. }),
        "{done:?}"
    );
    let values = tool.commit_values();
    part.doc.adopt_editor(COMMAND, &values).unwrap();
}

#[test]
fn a_new_part_exports_its_solids_only() {
    let mut part = part();
    let shown = shown(editor(&mut part).as_ref());
    let titles: Vec<_> = shown.iter().map(|(title, _)| title.as_str()).collect();
    assert_eq!(titles, ["Solid Bodies", "Sketches", "Parameters"]);
    for (title, rows) in &shown {
        let expected = title == "Solid Bodies";
        assert!(
            rows.iter().all(|row| row.2 == expected),
            "{title}: {rows:?}"
        );
    }
    assert_eq!(shown[0].1.len(), 2);
    let names: Vec<_> = shown[0].1.iter().map(|row| row.1.as_str()).collect();
    assert_eq!(names, ["Solid1", "Solid2"]);
    assert_eq!(shown[1].1[0].1, "Sketch1");
}

#[test]
fn the_order_changes_the_rows_but_not_the_status() {
    let mut part = part();
    part.doc.add_user_parameter("angle", "20 deg").unwrap();
    let mut tool = editor(&mut part);
    let names = |tool: &dyn InteractiveTool| {
        let rows = shown(tool).pop().unwrap().1;
        rows.into_iter().map(|row| row.1).collect::<Vec<_>>()
    };
    assert_eq!(
        names(tool.as_ref()),
        ["width", "d0", "d1", "d2", "d3", "angle"]
    );
    tool.on_panel_edit("sort", chosen("Alphabetical Ascending"));
    let ascending = ["angle", "d0", "d1", "d2", "d3", "width"];
    assert_eq!(names(tool.as_ref()), ascending);
    tool.on_panel_edit("sort", chosen("Alphabetical Descending"));
    let mut descending = ascending;
    descending.reverse();
    assert_eq!(names(tool.as_ref()), descending);
    accept(&mut part, tool.as_mut());
    assert!(part.doc.export_objects().is_empty(), "all have the default");
}

#[test]
fn the_file_keeps_a_changed_status() {
    let mut part = part();
    let mut tool = editor(&mut part);
    let sketch = shown(tool.as_ref())[1].1[0].0.clone();
    tool.on_panel_edit(&sketch, ON);
    accept(&mut part, tool.as_mut());
    let bytes = PartCodec::save_opd(&part.doc).unwrap();
    part.doc = PartCodec::load_opd(&bytes).unwrap();
    let mut tool = editor(&mut part);
    assert!(shown(tool.as_ref())[1].1[0].2);
    tool.on_panel_edit(&sketch, OFF);
    accept(&mut part, tool.as_mut());
    let bytes = PartCodec::save_opd(&part.doc).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(!text.contains("exportObjects"), "the default is not stored");
}

#[test]
fn a_derived_part_gets_only_the_exported_solids() {
    let mut source = part();
    let mut tool = editor(&mut source);
    let solids = shown(tool.as_ref()).remove(0).1;
    let [small, large] = [&solids[0].0, &solids[1].0];
    assert_eq!(derived_volume(&source.doc), Ok(2.0));
    tool.on_panel_edit(large, OFF);
    accept(&mut source, tool.as_mut());
    assert_eq!(derived_volume(&source.doc), Ok(1.0));
    let mut tool = editor(&mut source);
    tool.on_panel_edit(small, OFF);
    accept(&mut source, tool.as_mut());
    let none = derived_volume(&source.doc).unwrap_err();
    assert!(none.contains("0 exported solid bodies"), "{none}");
}

/// The volume in cubic centimeters of a part that is derived from `source`.
fn derived_volume(source: &PartDocument) -> Result<f64, String> {
    let mut part = fixture();
    part.doc.register_derived_source("base.opd", source);
    let made = part.try_add("derive", json!({ "sourcePath": "base.opd" }));
    let made = made.map_err(|cause| cause.to_string())?;
    let evaluated = part
        .eval
        .evaluate(&mut part.doc)
        .map_err(|it| it.to_string())?;
    let failure = evaluated.feature_health_summary(FeatureId(made["id"].as_u64().unwrap()));
    if !failure.is_empty() {
        return Err(failure);
    }
    let volumes = evaluated.all_body_volumes().map_err(|it| it.to_string())?;
    let volume: f64 = volumes.iter().map(|row| row.2).sum();
    Ok((volume * 1e6).round() / 1e6)
}

#[test]
fn an_unknown_object_is_refused() {
    let mut part = part();
    let step = editor(&mut part).on_panel_edit("solid:9", OFF);
    let ToolStepOutcome::Rejected { reason } = step else {
        panic!("{step:?}: expected a refusal");
    };
    assert!(
        reason.contains("expected an object of the part"),
        "{reason}"
    );
    let values = [("body:9".to_owned(), OFF)].into();
    let refused = part.doc.adopt_editor(COMMAND, &values).unwrap_err();
    assert!(refused.to_string().contains("body:9"), "{refused}");
}
