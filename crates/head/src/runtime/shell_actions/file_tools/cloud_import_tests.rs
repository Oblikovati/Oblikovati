// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, runtime_over_box};
use oblikovati_command_core::PanelValue;

#[test]
fn the_largest_number_of_points_can_be_in_millions() {
    assert_eq!(points_of("50 M"), Ok(5e7));
    assert_eq!(points_of("2000"), Ok(2000.0));
    for refused in ["", "0", "51 M", "many"] {
        assert!(points_of(refused).is_err(), "{refused:?}");
    }
}

#[test]
fn the_panel_attaches_the_sampled_points_as_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let scan: String = (0..100).map(|x| format!("{x} 0 0\n")).collect();
    let files = rt.workspace.files_mut();
    files.insert("/scans/large.xyz", scan.into_bytes()).unwrap();
    rt.start_command(COMMAND).unwrap();
    for (field, text) in [
        (FILE_NAME, "/scans/large.xyz"),
        (SAMPLING, "10"),
        (MOST, "0"),
    ] {
        change(&mut rt, field, PanelValue::Text(text.into()));
    }
    assert!(rt.commit_file_panel() && rt.file_panel_is_open());
    change(&mut rt, MOST, PanelValue::Text("1 M".into()));
    assert!(rt.commit_file_panel());
    assert_eq!(rt.status_message(), "Imported Cloud1 with 10 points");
    rt.workspace.undo_step().unwrap();
    assert!(rt.scan_rows(&mut Vec::new()).is_empty());
}
