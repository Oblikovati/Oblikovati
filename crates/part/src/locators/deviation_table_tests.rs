// SPDX-License-Identifier: GPL-2.0-only
use super::{deviation_display_tests::measured, tests::Model};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use serde_json::json;

const CURVES: &str = "Inspect.CurveDeviation";
const NONE: &str = "\u{2014}";
type Field = (String, PanelValue);

fn choice(field: &str, text: &str) -> Field {
    (field.into(), PanelValue::Choice(text.into()))
}

fn number(field: &str, text: &str) -> Field {
    (field.into(), PanelValue::Expression(text.into()))
}

fn press(field: &str) -> Field {
    (field.into(), PanelValue::Toggle(true))
}

fn panel(model: &mut Model, fields: &[Field]) -> PropertyPanelSpec {
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let table = evaluated.deviation_table(&model.doc);
    table.panel("Inspect.DeviationTable", fields)
}

/// The texts of each row, and the cells that are red.
fn shown(model: &mut Model, fields: &[Field]) -> (Vec<Vec<String>>, Vec<String>) {
    let panel = panel(model, fields);
    let PanelControlSpec::Table { rows, .. } = &panel.sections[0].controls[0] else {
        panic!("expected a table, got {panel:?}");
    };
    let text = |cell: &PanelControlSpec| match cell {
        PanelControlSpec::Note { text, .. } => text.clone(),
        other => panic!("expected a text, got {other:?}"),
    };
    let rows = rows
        .iter()
        .map(|(_, cells)| cells.iter().map(text).collect());
    (rows.collect(), panel.refused_fields.into_iter().collect())
}

fn rows(model: &mut Model, fields: &[Field]) -> Vec<Vec<String>> {
    shown(model, fields).0
}

/// With a second locator from a line to a longer one that is 0.005 mm or less beside it.
fn with_a_good_pair() -> Model {
    let mut model = measured();
    let mut anchors = Vec::new();
    for (length, end, click) in [(5.0, 3.0, 2.0), (10.0, 3.0005, 8.0)] {
        let line = json!({ "shape": "line", "points": [[0, 3, 0], [length, end, 0]] });
        model.add("keypointCurve", &line);
        anchors.extend(model.clicks(CURVES, &[[click, 3.0]]).unwrap());
    }
    let down = super::tests::DOWN;
    model.doc.add_locator(CURVES, &anchors, &[], down).unwrap();
    model
}

#[test]
fn the_table_has_the_values_that_the_view_does_not_show() {
    let (found, red) = shown(&mut measured(), &[]);
    assert_eq!(found.len(), 1);
    let [name, tool, least, most, mean, unit, status] = &found[0][..] else {
        panic!("{found:?}");
    };
    assert_eq!([name, tool], ["CurveDeviation1", "Curve Deviation"]);
    assert_eq!([least, unit, status], ["0", "mm", "G0 fail"]);
    assert_eq!(red.len(), 1, "only the status is red: {red:?}");
    assert!(red[0].ends_with("/Status"));
    let [most, mean] = [most, mean].map(|text| text.parse::<f64>().unwrap());
    assert!(
        (most - 2.0).abs() < 1e-2 && (mean - 1.0).abs() < 1e-2,
        "{most} {mean}"
    );
}

#[test]
fn the_table_follows_the_geometry_and_tells_a_missing_value() {
    let mut model = measured();
    let longer = json!({ "shape": "line", "points": [[0, 0, 0], [10, 0.4, 0]] });
    model.edit(&longer);
    let most: f64 = rows(&mut model, &[])[0][3].parse().unwrap();
    assert!((most - 4.0).abs() < 2e-2, "{most}");
    let id = model.doc.features().features().last().unwrap().id();
    model.call("features.delete", &json!({ "id": id.0 }));
    let (found, red) = shown(&mut model, &[]);
    assert_eq!(found[0][2..6], [NONE; 4]);
    assert!(found[0][6].contains("not in the model"), "{found:?}");
    assert_eq!(red.len(), 1);
    let samples = rows(&mut model, &[choice("show", "Samples")]);
    assert_eq!((samples.len(), &samples[0][10]), (1, &found[0][6]));
}

#[test]
fn a_document_without_a_deviation_has_no_table() {
    let line = json!({ "shape": "line", "points": [[0, 0, 0], [10, 0, 0]] });
    let mut model = Model::with("keypointCurve", &line);
    model.measure("Inspect.MeasureDistance", &[[0.0, 0.0], [10.0, 0.0]], &[]);
    let panel = panel(&mut model, &[]);
    let PanelControlSpec::Note { text, .. } = &panel.sections[0].controls[0] else {
        panic!("{panel:?}");
    };
    assert_eq!(text, "No deviation locators");
}

#[test]
fn a_title_sorts_by_number_and_a_second_click_turns_it() {
    let mut model = with_a_good_pair();
    let names = |model: &mut Model, fields: &[Field]| -> Vec<String> {
        let rows = rows(model, fields).into_iter();
        rows.map(|row| row[0].clone()).collect()
    };
    let both = ["CurveDeviation1", "CurveDeviation2"];
    let click = || choice("deviations", "Max");
    assert_eq!(names(&mut model, &[]), both);
    assert_eq!(names(&mut model, &[click()]), [both[1], both[0]]);
    assert_eq!(names(&mut model, &[click(), click()]), both);
    let statuses = rows(&mut model, &[click()]);
    assert_eq!([&statuses[0][6], &statuses[1][6]], ["OK", "G0 fail"]);
}

#[test]
fn a_click_in_the_table_measures_nothing_again() {
    let mut model = with_a_good_pair();
    let count = |model: &mut Model| {
        let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
        evaluated.locator_cache().measurements()
    };
    rows(&mut model, &[]);
    let before = count(&mut model);
    rows(
        &mut model,
        &[choice("show", "Samples"), choice("deviations", "Gap G0")],
    );
    assert_eq!(count(&mut model), before);
}

#[test]
fn the_filter_keeps_one_type() {
    let mut model = measured();
    assert_eq!(
        rows(&mut model, &[choice("type", "Curve Deviation")]).len(),
        1
    );
    assert!(rows(&mut model, &[choice("type", "Gap Check")]).is_empty());
    assert_eq!(
        rows(
            &mut model,
            &[choice("type", "Gap Check"), choice("type", "All")]
        )
        .len(),
        1
    );
}

#[test]
fn a_band_marks_its_samples_and_clips_the_others() {
    let mut model = measured();
    let samples = choice("show", "Samples");
    let (all, red) = shown(&mut model, std::slice::from_ref(&samples));
    let gap = |row: &Vec<String>| row[7].strip_suffix(" mm").unwrap().parse::<f64>().unwrap();
    let is_ordered = |row: &Vec<String>| (row[4].parse::<f64>().unwrap() - gap(row)).is_finite();
    assert!(
        all.len() > 30 && all.iter().all(is_ordered),
        "{}",
        all.len()
    );
    assert!(red.iter().any(|cell| cell.ends_with("/Gap G0")), "{red:?}");
    let band = [
        samples.clone(),
        number("leastGap", "1"),
        number("mostGap", "1.5"),
        press("clipToBand"),
    ];
    let clipped = rows(&mut model, &band);
    assert!(!clipped.is_empty() && clipped.len() < all.len());
    assert!(
        clipped.iter().all(|row| gap(row) > 1.0 && gap(row) <= 1.5),
        "{clipped:?}"
    );
    let reset: Vec<Field> = band.into_iter().chain([press("resetBand")]).collect();
    assert_eq!(rows(&mut model, &reset), all);
}

#[test]
fn a_file_has_the_units_in_its_titles() {
    let mut model = measured();
    let evaluated = model.eval.evaluate(&mut model.doc).unwrap();
    let table = evaluated.deviation_table(&model.doc);
    let lines = table.lines(&[]);
    assert_eq!(
        lines[0],
        ["Name", "Type", "Min", "Max", "Mean", "Units", "Status"]
    );
    assert_eq!(lines[1][5], "mm");
    let lines = table.lines(&[choice("show", "Samples")]);
    assert_eq!(
        [&*lines[0][1], &*lines[0][7], &*lines[0][9]],
        ["X1 (mm)", "Gap G0 (mm)", "Curvature G2 (%)"]
    );
    assert!(
        lines[1..].iter().all(|line| line[7].parse::<f64>().is_ok()),
        "{:?}",
        lines[1]
    );
}

#[test]
fn a_continuity_has_its_three_differences_at_each_place() {
    let line = |end: [f64; 3]| json!({ "shape": "line", "points": [[5, 0, 0], end] });
    let mut model = Model::with("keypointCurve", &line([0.0, 0.0, 0.0]));
    model.add("keypointCurve", &line([10.0, 1.0, 0.0]));
    model.measure("Inspect.CurveContinuity", &[[4.0, 0.0], [6.0, 0.2]], &[]);
    let (found, _) = shown(&mut model, &[choice("show", "Samples")]);
    assert_eq!(found.len(), 1);
    assert_eq!(
        [&*found[0][1], &*found[0][7], &*found[0][9]],
        ["50", "0 mm", "0.0 %"]
    );
    assert_eq!([&*found[0][8], &*found[0][10]], ["11.31 deg", "G1 fail"]);
}
