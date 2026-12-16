// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for ISO metric and ANSI imperial thread resolution in `wire_threads_model`.

use super::*;

#[test]
fn resolves_all_ansi_designations_from_table_query() {
    for entry in ANSI_SIZES {
        let query = serde_json::json!({ "threadType": "ANSI", "nominalSize": entry.name });
        let table_json = handle_thread_table_query(&query.to_string()).expect("tableQuery");
        let table: ThreadTableQueryResult =
            serde_json::from_str(&table_json).expect("decode tableQuery");
        let designations = table.designations.expect("ANSI designations");
        assert!(!designations.is_empty());
        for desig in designations {
            let req = serde_json::json!({ "designation": desig, "class": "2A" });
            let resolved_json = handle_thread_resolve(&req.to_string())
                .unwrap_or_else(|e| panic!("resolve {desig:?} failed: {e}"));
            let info: ThreadInfoResult =
                serde_json::from_str(&resolved_json).expect("decode resolve");
            assert!(!info.metric, "{desig} must resolve as imperial");
            assert_eq!(info.thread_type, "ANSI");
            assert_eq!(info.nominal_size, entry.name);
            assert!(info.major_diameter > 0.0 && info.pitch > 0.0);
            assert!(info.minor_diameter < info.major_diameter);
        }
    }
}

#[test]
fn resolves_quarter_twenty_unc_exact_dimensions() {
    let req = serde_json::json!({ "designation": "1/4-20 UNC", "class": "2A" });
    let json = handle_thread_resolve(&req.to_string()).expect("resolve 1/4-20 UNC");
    let info: ThreadInfoResult = serde_json::from_str(&json).expect("decode");
    assert!(!info.metric);
    assert_eq!(info.thread_type, "ANSI");
    assert!((info.major_diameter - 6.35).abs() < 1e-6);
    assert!((info.pitch - 1.27).abs() < 1e-6);
}

#[test]
fn resolves_iso_metric_designation() {
    let req = serde_json::json!({ "designation": "M8x1.25", "class": "6g" });
    let json = handle_thread_resolve(&req.to_string()).expect("resolve M8x1.25");
    let info: ThreadInfoResult = serde_json::from_str(&json).expect("decode");
    assert!(info.metric);
    assert_eq!(info.thread_type, "ISO");
    assert!((info.major_diameter - 8.0).abs() < 1e-6);
    assert!((info.pitch - 1.25).abs() < 1e-6);
}
