// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `OBK_BDD_REPORTS` directory claiming, multi-target merging, source-change
//! invalidation, and cross-platform shifted ASCII keyboard script generation (#4301).

use crate::{
    areas::BddArea,
    finalize_area_reports,
    input_actions::{KEYSYM_SHIFT_L, ascii_to_keysym},
    input_platform_scripts::{
        macos_scripts::macos_key_combo_script, win32_scripts::win32_key_combo_script,
    },
    report::{
        BddRunReport, BddRunReportInput, CheckoutRevisionState, claim_report_dir,
        merge_cucumber_json_file, merge_junit_xml_file, write_bdd_run_report,
    },
};
use std::path::{Path, PathBuf};

fn sample_report(passed: usize) -> BddRunReport {
    BddRunReport::new(BddRunReportInput {
        area: BddArea::Drawing,
        feature_path: Path::new("sheets/sheets.feature"),
        scenario_filter: None,
        passed_steps: passed,
        failed_steps: 0,
        skipped_steps: 0,
        parsing_errors: 0,
        binary_path: Path::new("oblikovati"),
        provenance_entries: Vec::new(),
    })
}

#[test]
fn claim_report_dir_refuses_occupied_prior_dir_and_allows_same_run_targets() {
    let occupied = tempfile::tempdir().unwrap();
    std::fs::write(occupied.path().join("stale.json"), "{}").unwrap();
    let err = claim_report_dir(occupied.path()).unwrap_err();
    assert!(err.contains("already occupied"), "{err}");

    let fresh = tempfile::tempdir().unwrap();
    let dir = fresh.path().join("run-1");
    claim_report_dir(&dir).expect("first claim succeeds");
    std::fs::write(dir.join("cucumber.json"), "[]").unwrap();
    claim_report_dir(&dir).expect("second target in same process reuses claimed dir");
}

#[test]
fn report_mergers_preserve_all_targets_across_cucumber_junit_and_summary() {
    let tmp = tempfile::tempdir().unwrap();
    let reports = tmp.path().join("reports");
    claim_report_dir(&reports).unwrap();

    let j1 = tmp.path().join("c1.json");
    let j2 = tmp.path().join("c2.json");
    std::fs::write(&j1, r#"[{"id":"f1"}]"#).unwrap();
    std::fs::write(&j2, r#"[{"id":"f2"}]"#).unwrap();
    merge_cucumber_json_file(&reports, &j1).unwrap();
    merge_cucumber_json_file(&reports, &j2).unwrap();
    let merged_json: Vec<serde_json::Value> =
        serde_json::from_str(&std::fs::read_to_string(reports.join("cucumber.json")).unwrap())
            .unwrap();
    assert_eq!(merged_json.len(), 2);

    let x1 = tmp.path().join("j1.xml");
    let x2 = tmp.path().join("j2.xml");
    std::fs::write(&x1, "<testsuites><testsuite name=\"a\"/></testsuites>").unwrap();
    std::fs::write(&x2, "<testsuites><testsuite name=\"b\"/></testsuites>").unwrap();
    merge_junit_xml_file(&reports, &x1).unwrap();
    merge_junit_xml_file(&reports, &x2).unwrap();
    let merged_xml = std::fs::read_to_string(reports.join("junit.xml")).unwrap();
    assert!(merged_xml.contains("name=\"a\"") && merged_xml.contains("name=\"b\""));

    write_bdd_run_report(&reports, &sample_report(4)).unwrap();
    write_bdd_run_report(&reports, &sample_report(6)).unwrap();
    let summary: BddRunReport = serde_json::from_str(
        &std::fs::read_to_string(reports.join("drawing-run-summary.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(summary.passed_steps, 10);
}

#[test]
fn finalize_area_reports_invalidates_run_when_source_revision_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let reports = tmp.path().join("reports");
    let before = CheckoutRevisionState {
        root: PathBuf::from("/scenario"),
        commit: Some("aaaa".into()),
        dirty: Some(false),
    };
    let after = CheckoutRevisionState {
        root: PathBuf::from("/scenario"),
        commit: Some("bbbb".into()),
        dirty: Some(true),
    };
    let err = finalize_area_reports(Some(&reports), &sample_report(2), &before, &after)
        .expect_err("source change must fail the run");
    assert!(err.contains("changed during run"), "{err}");
    let rev: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(reports.join("source-revision.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(rev["source_changed"], true);
}

#[test]
fn win32_and_macos_type_text_support_paths_and_all_shifted_ascii_symbols() {
    let win_path = r"C:\foo\bar_1.csv";
    for ch in win_path.chars() {
        let (sym, shifted) = ascii_to_keysym(ch).unwrap();
        let mods: &[u32] = if shifted { &[KEYSYM_SHIFT_L] } else { &[] };
        let script =
            win32_key_combo_script(mods, sym).unwrap_or_else(|e| panic!("win32 char {ch:?}: {e}"));
        if matches!(ch, 'C' | ':' | '_') {
            assert!(
                script.contains("keybd_event(16,0,0") && script.contains("keybd_event(16,0,2"),
                "expected Shift down/up for {ch:?}: {script}"
            );
        }
    }
    let mac_path = "/tmp/a_b:c.csv";
    for ch in mac_path.chars() {
        let (sym, shifted) = ascii_to_keysym(ch).unwrap();
        let mods: &[u32] = if shifted { &[KEYSYM_SHIFT_L] } else { &[] };
        let script =
            macos_key_combo_script(mods, sym).unwrap_or_else(|e| panic!("macos char {ch:?}: {e}"));
        if matches!(ch, '_' | ':') {
            assert!(
                script.contains("CGEventSetFlags(d,131072)"),
                "expected Shift flag for {ch:?}: {script}"
            );
        }
    }
    for ch in "!@#$%^&*()_+{}|:\"<>?~".chars() {
        let (sym, shifted) = ascii_to_keysym(ch).unwrap();
        assert!(shifted, "expected shifted=true for {ch:?}");
        assert!(win32_key_combo_script(&[KEYSYM_SHIFT_L], sym).is_ok());
        assert!(macos_key_combo_script(&[KEYSYM_SHIFT_L], sym).is_ok());
    }
}
