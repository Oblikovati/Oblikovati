// SPDX-License-Identifier: GPL-2.0-only
//! The finished curve of Helical Curve goes along the clicked axis (#4430).

use super::{super::part_panel_picks_tests::runtime_over_box, start};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn helix_with(fields: &[(&str, PanelValue)]) -> Runtime {
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.HelicalCurve");
    for at in [[1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [1.0, 0.0, 2.0]] {
        rt.handle_sketch3d_viewport_pick("", at).expect("pick");
    }
    for (field, value) in fields {
        let (field_id, value) = ((*field).to_owned(), value.clone());
        let edit = PropertyPanelEvent::FieldChanged { field_id, value };
        rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(edit));
    }
    rt
}

/// The pitch, the turns, and the angle of the cone of the finished helix.
fn finished_sizes(rt: &mut Runtime) -> [f64; 3] {
    rt.commit_sketch3d_panel(false).expect("commit");
    let part = rt.workspace().active_document().and_then(|it| it.as_part());
    let sketches = part.expect("part").document().sketches().spatial_sketches();
    let helix = &sketches[0].helices()[0];
    [
        helix.pitch,
        helix.revolutions,
        helix.taper_radians.to_degrees(),
    ]
}

fn is_near(got: [f64; 3], want: [f64; 3]) -> bool {
    (0..3).all(|at| (got[at] - want[at]).abs() < 1.0e-9) // tol:test
}

/// OK sent only the pitch and the turns, thus the typed height had no effect (#4430).
#[test]
fn the_definition_selects_the_sizes_of_the_finished_helix() {
    let _lease = crate::test_context::acquire();
    let choice = |name: &str| ("mode", PanelValue::Choice(name.into()));
    let height = ("height", PanelValue::Expression("30 mm".into()));
    let turns = ("revolutions", PanelValue::Text("2".into()));
    let mut by_pitch = helix_with(&[choice("Pitch and Height"), height.clone()]);
    let got = finished_sizes(&mut by_pitch);
    assert!(is_near(got, [1.0, 3.0, 0.0]), "got {got:?}");
    drop(by_pitch);
    let mut by_turns = helix_with(&[choice("Revolution and Height"), height, turns]);
    let got = finished_sizes(&mut by_turns);
    assert!(is_near(got, [1.5, 2.0, 0.0]), "got {got:?}");
}

#[test]
fn the_taper_of_the_panel_is_the_angle_of_the_cone() {
    let _lease = crate::test_context::acquire();
    let mut rt = helix_with(&[("taper", PanelValue::Expression("20 deg".into()))]);
    let got = finished_sizes(&mut rt);
    assert!(is_near(got, [1.0, 1.0, 20.0]), "got {got:?}");
}

/// The document cannot keep a flat spiral; a curve 10 m high is not one.
#[test]
fn a_spiral_is_refused_with_its_name() {
    let _lease = crate::test_context::acquire();
    let mut rt = helix_with(&[("mode", PanelValue::Choice("Spiral".into()))]);
    assert!(rt.commit_sketch3d_panel(false).is_none());
    let reason = rt.status_message();
    assert!(reason.contains("spiral"), "{reason:?}");
}

#[test]
fn the_finished_helix_is_on_the_clicked_axis() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.HelicalCurve");
    for at in [[1.0, 0.0, 0.0], [3.0, 0.0, 0.0], [1.0, 0.0, 2.0]] {
        rt.handle_sketch3d_viewport_pick("", at).expect("pick");
    }
    rt.commit_sketch3d_panel(false).expect("commit");
    let part = rt.workspace().active_document().and_then(|it| it.as_part());
    let sketches = part.expect("part").document().sketches().spatial_sketches();
    let helix = &sketches[0].helices()[0];
    assert_eq!(helix.axis_start, [1.0, 0.0, 0.0]);
    assert_eq!(helix.axis_end, [2.0, 0.0, 0.0]);
    assert_eq!(helix.start_point, [1.0, 0.0, 0.5]);
}

fn typed(field: &'static str, text: &str) -> (&'static str, PanelValue) {
    (field, PanelValue::Text(text.into()))
}

/// The panel showed the table and the flat ends, but OK needed the diameter that it did not show,
/// and the ends had no effect (#4405).
#[test]
fn the_finished_helix_has_the_rows_and_the_ends_of_the_panel() {
    let _lease = crate::test_context::acquire();
    let mut rt = helix_with(&[
        ("helixType", PanelValue::Choice("Variable".into())),
        typed("helixAddRow", ""),
        typed("helixRow1_Pitch", "5 mm"),
        typed("helixRow2_Diameter", "30 mm"),
        typed("helixRow3_Pitch", ""),
        ("endCondition", PanelValue::Choice("Flat".into())),
        ("endFlatAngle", PanelValue::Expression("180 deg".into())),
    ]);
    let got = finished_sizes(&mut rt);
    assert!(is_near(got, [0.5, 3.0, 0.0]), "got {got:?}");
    let part = rt.workspace().active_document().and_then(|it| it.as_part());
    let sketches = part.expect("part").document().sketches().spatial_sketches();
    let variation = &sketches[0].helices()[0].variation;
    let rows = variation.rows.iter();
    let rows: Vec<_> = rows
        .map(|it| (it.revolution, it.pitch, it.diameter))
        .collect();
    assert_eq!(rows, [(1.0, 0.5, 1.0), (2.0, 1.0, 3.0), (3.0, 1.0, 1.0)]);
    assert_eq!(variation.start, None);
    let end = variation.end.expect("flat end");
    let degrees = [end.transition_radians, end.flat_radians].map(f64::to_degrees);
    assert!(
        is_near([degrees[0], degrees[1], 0.0], [90.0, 180.0, 0.0]),
        "got {degrees:?}"
    );
}

/// The heights of the rows are in use only for this definition.
#[test]
fn the_heights_of_the_rows_give_the_turns() {
    let _lease = crate::test_context::acquire();
    let mut rt = helix_with(&[
        ("helixType", PanelValue::Choice("Variable".into())),
        ("mode", PanelValue::Choice("Pitch and Height".into())),
        typed("helixRow2_Height", "40 mm"),
    ]);
    let got = finished_sizes(&mut rt);
    assert!(is_near(got, [1.0, 4.0, 0.0]), "got {got:?}");
}
