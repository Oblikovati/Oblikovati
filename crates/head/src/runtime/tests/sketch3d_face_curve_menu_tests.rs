// SPDX-License-Identifier: GPL-2.0-only
//! The message about equal points, and the browser row of a curve on a face with its menu.

use super::super::part_panel_picks_tests::{click_at, runtime_over_box};
use super::{picks, start};
use crate::runtime::DesktopRuntime;
use oblikovati_gui::{GuiBrowserChoice, GuiBrowserCurveOnFace, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Curve on Face with a click at each position; the last one is a double-click.
fn draw(places: &[[f64; 2]]) -> Runtime {
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.CurveOnFace");
    for at in places {
        // Only the last click comes soon after the one before it.
        rt.frame.spatial_tools.face_curve_press = Default::default();
        click_at(&mut rt, *at);
    }
    click_at(&mut rt, places[places.len() - 1]);
    rt
}

fn row(rt: &mut Runtime) -> GuiBrowserCurveOnFace {
    // A frame reads the document again before it draws the browser.
    rt.refresh_document_projection();
    let browser = rt.build_frame_commands().browser.expect("browser");
    browser.curves_on_face[0].clone()
}

/// The number of strokes in the new picture at the cursor; `None` when the picture did not change.
fn new_preview(rt: &mut Runtime) -> Option<usize> {
    rt.refresh_face_curve_preview();
    let update = rt.take_sketch_preview()?;
    let color = Default::default();
    let strokes = update.map(|it| it.sample_preview(0.01, &color).expect("strokes").len());
    Some(strokes.unwrap_or_default())
}

#[test]
fn the_view_shows_the_clicked_points_and_the_curve_until_the_command_makes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.CurveOnFace");
    assert_eq!(new_preview(&mut rt), None);
    click_at(&mut rt, [0.5, 0.25]);
    assert_eq!(new_preview(&mut rt), Some(1), "one mark");
    assert_eq!(new_preview(&mut rt), None, "no change");
    rt.frame.spatial_tools.face_curve_press = Default::default();
    click_at(&mut rt, [1.0, 0.75]);
    assert_eq!(new_preview(&mut rt), Some(3), "two marks and the curve");
    click_at(&mut rt, [1.0, 0.75]);
    assert_eq!(new_preview(&mut rt), Some(0), "the sketch has the curve");
}

/// The frames handled the second press late, and the curve got a second equal point (#4430).
#[test]
fn a_fast_double_click_ends_the_curve_in_slow_frames() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.CurveOnFace");
    click_at(&mut rt, [0.5, 0.25]);
    rt.frame.spatial_tools.face_curve_press = Default::default();
    click_at(&mut rt, [1.0, 0.75]);
    let press = &mut rt.frame.spatial_tools.face_curve_press;
    press.age(std::time::Duration::from_secs(2));
    press.note_clock(true);
    click_at(&mut rt, [1.0, 0.75]);
    assert_eq!(row(&mut rt).ordinal, 1, "{}", rt.status_message());
}

#[test]
fn equal_points_in_sequence_open_a_message_and_the_command_starts_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = draw(&[[0.5, 0.25], [1.0, 0.75], [1.0, 0.75]]);
    let notice = rt.frame.sheet_notice.clone().expect("message");
    assert_eq!(
        (notice.title, notice.answer),
        ("Create Curve on Face", "Cancel")
    );
    assert!(notice.text.contains("two adjoining points were the same"));
    assert!(picks(&rt, "points").is_empty());
    assert!(rt.close_sheet_notice());
    assert!(rt.active_sketch3d_panel().is_some());
    let first = "Select first point on face or vertex on face";
    assert_eq!(rt.status_message(), first);
}

#[test]
fn the_row_of_a_curve_on_a_face_selects_it_for_the_commands_of_its_menu() {
    let _lease = crate::test_context::acquire();
    let mut rt = draw(&[[0.5, 0.25], [1.0, 0.75], [1.5, 0.25]]);
    rt.cancel_sketch3d_panel();
    let curve = row(&mut rt);
    assert!(curve.ordinal == 1 && !curve.selected && !curve.closed);
    let document = rt.workspace().active_document_id().expect("part").raw();
    let choice = GuiBrowserChoice::SpatialCurve(curve.id);
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    assert!(row(&mut rt).selected);
    for command in ["Sketch3D.CloseSpline", "Sketch3D.BreakLink"] {
        rt.handle_shell_action(&GuiShellAction::Command(command));
    }
    let changed = row(&mut rt);
    assert!(
        changed.closed && changed.link_broken,
        "{}",
        rt.status_message()
    );
}
