// SPDX-License-Identifier: GPL-2.0-only
//! Live black-box self-test for the `#4301` reusable `oblikovati-bdd` harness:
//! real X11 window discovery, XTest click/double-click/right-click/drag/key-tap/type-text,
//! strict acceptance provenance ledger, and `OBK_BDD_REPORTS` summary output.
#![allow(unused_crate_dependencies)]
#![cfg(target_os = "linux")]

use oblikovati_bdd::{
    AppProcess, BddArea, BddRunReport, InputChannelProvenance, InputProvenanceLedger,
    KEYSYM_ESCAPE, LaunchMode, NativeOsInput, resolve_oblikovati_binary, write_bdd_run_report,
};
use std::path::Path;
use tempfile::TempDir;

#[test]
fn live_black_box_bdd_harness_executes_native_x11_pointer_keyboard_and_report_output() {
    let dir = TempDir::new().expect("tempdir");
    let proc = AppProcess::spawn_with_env(
        LaunchMode::from_env(),
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn live oblikovati");
    let win = proc
        .wait_for_os_window(150)
        .expect("mapped live X11 window");
    assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);

    let center = win.center();
    let offset = [center[0].saturating_add(40), center[1].saturating_add(20)];
    let mut ledger = InputProvenanceLedger::new(true);

    NativeOsInput::x11_click(&mut ledger, center).expect("x11_click");
    NativeOsInput::x11_double_click(&mut ledger, center).expect("x11_double_click");
    NativeOsInput::x11_right_click(&mut ledger, center).expect("x11_right_click");
    NativeOsInput::x11_key_tap(&mut ledger, KEYSYM_ESCAPE).expect("x11_key_tap(Escape)");
    NativeOsInput::x11_drag(&mut ledger, center, offset, 4).expect("x11_drag");
    NativeOsInput::x11_type_text(&mut ledger, "E").expect("x11_type_text");
    NativeOsInput::x11_key_tap(&mut ledger, KEYSYM_ESCAPE).expect("x11_key_tap(Escape)");

    ledger
        .verify_acceptance()
        .expect("strict acceptance provenance must pass");
    assert_eq!(ledger.entries().len(), 7);
    assert!(
        ledger
            .entries()
            .iter()
            .all(|e| e.provenance == InputChannelProvenance::NativeOsX11XTest)
    );

    let bin = resolve_oblikovati_binary().expect("resolve oblikovati binary");
    let report = BddRunReport::new(oblikovati_bdd::BddRunReportInput {
        area: BddArea::Drawing,
        feature_path: Path::new("features/drawing/sheets/sheets.feature"),
        scenario_filter: None,
        passed_steps: 7,
        failed_steps: 0,
        skipped_steps: 0,
        parsing_errors: 0,
        binary_path: &bin,
        provenance_entries: ledger.entries().to_vec(),
    });
    let report_path = write_bdd_run_report(dir.path(), &report).expect("write report");
    assert!(report_path.is_file());
    let decoded: BddRunReport =
        serde_json::from_str(&std::fs::read_to_string(&report_path).unwrap()).unwrap();
    assert!(decoded.passed());
    assert_eq!(decoded.provenance_entries.len(), 7);
}
