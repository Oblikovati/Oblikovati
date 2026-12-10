// SPDX-License-Identifier: GPL-2.0-only
//! Fast Tier-1 unit tests for `oblikovati-bdd` snapshot verification, provenance, wait, and areas.

use crate::{
    areas::{BddArea, discover_features, resolve_feature_path},
    driver::{LaunchMode, await_automation_addr, effective_child_env},
    input::{InputChannelProvenance, InputProvenanceLedger},
    snapshot::{resolve_root_with, validate_gate_filters, verify_required},
    wait::pump_until,
};
use std::{io::Cursor, path::Path, time::Duration};

#[test]
fn bdd_area_taxonomy_covers_all_six_areas_including_solid_model() {
    assert_eq!(BddArea::ALL.len(), 6);
    for area in BddArea::ALL {
        assert_eq!(BddArea::parse(area.as_str()).unwrap(), area);
        assert!(
            !area.ported_scenarios().is_empty(),
            "area {} must have ported pinned scenarios",
            area.as_str()
        );
    }
    assert!(BddArea::parse("nonexistent").is_err());
}

#[test]
fn strict_pinned_gate_refuses_filters_and_unverified_roots() {
    assert!(validate_gate_filters(true, &[]).is_ok());
    assert!(validate_gate_filters(false, &["OBK_BDD_FEATURE"]).is_ok());
    assert!(validate_gate_filters(true, &["OBK_BDD_FEATURE"]).is_err());
    assert!(validate_gate_filters(true, &["OBK_BDD_DIAGNOSTIC"]).is_err());

    let tmp = tempfile::tempdir().unwrap();
    assert!(verify_required(tmp.path(), true, false).is_ok());
    let err = verify_required(tmp.path(), true, true).unwrap_err();
    assert!(err.contains("expected pinned clean checkout"), "{err}");
}

#[test]
fn pinned_snapshot_restores_and_covers_all_six_areas() {
    let checkout = resolve_root_with(None, true).expect("restore pinned snapshot");
    for area in BddArea::ALL {
        let dir = resolve_feature_path(&checkout, area, None);
        let features = discover_features(&dir).expect("discover pinned features");
        assert!(
            !features.is_empty(),
            "area {} must discover pinned .feature files",
            area.as_str()
        );
    }
}

#[test]
fn acceptance_provenance_rejects_synthetic_and_launch_defaults_to_live_window() {
    let mut ledger = InputProvenanceLedger::new(true);
    ledger
        .record("x11_click", InputChannelProvenance::NativeOsX11XTest)
        .unwrap();
    assert!(ledger.has_native_os_input());
    assert!(
        ledger
            .record("fake", InputChannelProvenance::Synthetic)
            .is_err()
    );
    assert_eq!(LaunchMode::from_env(), LaunchMode::LiveWindowTcp);
}

#[test]
fn pump_until_succeeds_within_budget_and_fails_on_timeout() {
    let ticks = std::cell::Cell::new(0usize);
    let outcome = pump_until(
        "converge",
        5,
        Duration::ZERO,
        |_| {
            ticks.set(ticks.get() + 1);
            Ok(())
        },
        || Ok(ticks.get() >= 3),
    )
    .unwrap();
    assert_eq!(outcome.frames_pumped, 3);

    let err = pump_until("never", 2, Duration::ZERO, |_| Ok(()), || Ok(false)).unwrap_err();
    assert!(err.contains("within 2 frame(s)"), "{err}");
}

#[test]
fn effective_child_env_disables_auto_update_isolates_config_and_honors_overrides() {
    let defaults = effective_child_env(Some(Path::new("/tmp/obk-cfg")), &[]);
    assert_eq!(
        defaults,
        vec![
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE".into(), "1".into()),
            ("OBK_CONFIG_DIR".into(), "/tmp/obk-cfg".into()),
        ]
    );
    let overridden = effective_child_env(
        Some(Path::new("/tmp/obk-cfg")),
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "0"),
            ("OBK_CONFIG_DIR", "/custom/cfg"),
        ],
    );
    assert_eq!(
        overridden,
        vec![
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE".into(), "0".into()),
            ("OBK_CONFIG_DIR".into(), "/custom/cfg".into()),
        ]
    );
}

#[test]
fn await_automation_addr_extracts_address_and_rejects_early_eof() {
    let data = Cursor::new(b"startup log\nOBK_AUTOMATION_ADDR=127.0.0.1:41234\ntrailing\n");
    let (addr, drain) = await_automation_addr(data, Duration::from_secs(2)).unwrap();
    assert_eq!(addr, "127.0.0.1:41234");
    drain.join().unwrap();

    let empty = Cursor::new(b"no addr here\n");
    let err = await_automation_addr(empty, Duration::from_secs(2)).unwrap_err();
    assert!(err.contains("OBK_AUTOMATION_ADDR"), "{err}");
}
