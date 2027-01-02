// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::{
    PartFeatureKind as Kind,
    shown_fields::is_shown as panel_shows,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;

const ON: PanelValue = PanelValue::Toggle(true);
const OFF: PanelValue = PanelValue::Toggle(false);

/// Two squares of 6 x 6 cm with one common edge.
fn two_squares() -> (Fixture, [String; 2]) {
    let mut part = fixture();
    let squares = [part.add_surface(0.0, 0.0), part.add_surface(6.0, 0.0)];
    (part, squares)
}

fn both([first, second]: &[String; 2]) -> PanelValue {
    selected([first, second])
}

fn stitched(part: &Fixture) -> (f64, StitchOptions) {
    let PartFeatureDefinition::Stitch(stitch) = part.last() else {
        panic!("{:?}", part.last());
    };
    (stitch.maximum_tolerance_mm(), stitch.options())
}

/// Whether each body of the part is visible, with the number of its faces.
fn bodies(part: &mut Fixture) -> Vec<(i64, bool)> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let rows = crate::features::PartFeatureSlice::body_rows(&part.doc, &evaluated).unwrap();
    rows.into_iter()
        .map(|row| (row.faces, row.visible))
        .collect()
}

#[test]
fn shell_stitch_starts_with_all_options_and_hides_the_originals() {
    let (mut part, squares) = two_squares();
    part.panel(Kind::ShellStitch, &[("surfaces", both(&squares))]);
    let all = StitchOptions {
        use_document_tolerance: true,
        detach_periodic: true,
        detach_single_curve_edges: true,
        keep_originals: true,
    };
    assert_eq!(stitched(&part), (0.01, all));
    assert_eq!(bodies(&mut part), [(1, false), (1, false), (2, true)]);
    assert_eq!(part.shown(DOCUMENT_TOLERANCE), ON);
}

#[test]
fn stitch_surface_starts_without_the_options_and_takes_its_inputs() {
    let (mut part, squares) = two_squares();
    part.panel(Kind::Stitch, &[("surfaces", both(&squares))]);
    assert_eq!(stitched(&part), (0.1, StitchOptions::default()));
    assert_eq!(bodies(&mut part), [(2, true)]);
    assert_eq!(part.shown(KEEP_ORIGINALS), OFF);
}

#[test]
fn a_shell_stitch_has_its_own_tolerance_when_the_document_gives_none() {
    let (mut part, squares) = two_squares();
    let values = [
        ("surfaces", both(&squares)),
        (DOCUMENT_TOLERANCE, OFF),
        (KEEP_ORIGINALS, OFF),
        ("tolerance", typed("0.2 mm")),
    ];
    part.panel(Kind::ShellStitch, &values);
    let (tolerance, options) = stitched(&part);
    assert!((tolerance - 0.2).abs() < 1e-9 && !options.use_document_tolerance);
    assert_eq!(bodies(&mut part), [(2, true)]);
}

#[test]
fn a_panel_shows_the_tolerance_only_when_the_document_gives_none() {
    let shows =
        |command: &str, values: &InitialPanelValues| panel_shows(command, "tolerance", values);
    let untouched = InitialPanelValues::new();
    assert!(shows(COMMAND, &untouched) && !shows(SHELL_COMMAND, &untouched));
    let on = panel_map([(DOCUMENT_TOLERANCE, ON)]);
    let off = panel_map([(DOCUMENT_TOLERANCE, OFF)]);
    assert!(!shows(COMMAND, &on) && shows(SHELL_COMMAND, &off));
}

fn edit(part: &mut Fixture, args: &Value) -> Result<Value, String> {
    let id = part.doc.features().features().last().unwrap().id().0;
    part.request(METHOD_FEATURES_EDIT, &json!({ "id": id, "args": args }))
}

#[test]
fn an_edit_changes_the_options_and_refuses_two_tolerances() {
    let (mut part, squares) = two_squares();
    part.panel(Kind::Stitch, &[("surfaces", both(&squares))]);
    let document = json!({ "useDocumentTolerance": true, "keepOriginals": true });
    edit(&mut part, &document).unwrap();
    assert!((stitched(&part).0 - 0.01).abs() < 1e-9);
    assert_eq!(bodies(&mut part).len(), 3);
    let error = edit(&mut part, &json!({ "tolerance": "0.3 mm" })).unwrap_err();
    assert!(error.contains("useDocumentTolerance"), "{error}");
    edit(&mut part, &json!({ "useDocumentTolerance": false })).unwrap();
    assert!((stitched(&part).0 - 0.1).abs() < 1e-9);
}

#[test]
fn a_stitch_without_kept_originals_has_none() {
    let (mut part, squares) = two_squares();
    part.panel(Kind::Stitch, &[("surfaces", both(&squares))]);
    let id = part.doc.features().features().last().unwrap().id();
    assert!(kept_originals(&part.doc, id).is_empty());
}

/// The number of faces and of edges after a stitch of a tube with a square.
fn stitched_tube(options: &Value) -> [usize; 2] {
    let mut part = fixture();
    let square = part.add_surface(20.0, 0.0);
    let tube = json!({ "shape": "cylinder", "radius": "20 mm", "height": "40 mm" });
    part.add("surfacePrimitive", tube);
    let tube = part.doc.features().features().last().unwrap().id().0;
    let mut args = json!({ "surfaces": [square, format!("body:{tube}")] });
    let options = options.as_object().unwrap().clone();
    args.as_object_mut().unwrap().extend(options);
    part.add("stitch", args);
    let faces = bodies(&mut part).into_iter();
    let faces = faces.map(|(faces, _)| faces as usize);
    [faces.sum(), part.edges().len()]
}

#[test]
fn a_request_divides_a_closed_surface_and_its_closed_edges() {
    assert_eq!(stitched_tube(&json!({})), [2, 7]);
    assert_eq!(stitched_tube(&json!({ "detachPeriodic": true })), [3, 10]);
    assert_eq!(
        stitched_tube(&json!({ "detachSingleCurveEdges": true })),
        [2, 9]
    );
}
