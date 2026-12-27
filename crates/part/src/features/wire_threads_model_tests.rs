// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for ISO metric, ANSI imperial, and JIS Pipe thread resolution in `wire_threads_model`.

use super::*;

#[test]
fn resolves_all_ansi_designations_from_table_query() {
    for entry in ANSI_SIZES {
        verify_ansi_table_entry_round_trip(entry);
    }
}

fn verify_ansi_table_entry_round_trip(entry: &ThreadEntry) {
    let query = serde_json::json!({ "threadType": "ANSI", "nominalSize": entry.name });
    let table_json = handle_thread_table_query(&query.to_string()).expect("tableQuery");
    let table: ThreadTableQueryResult = serde_json::from_str(&table_json).expect("decode");
    let designations = table.designations.expect("ANSI designations");
    assert!(!designations.is_empty());
    for desig in designations {
        verify_resolved_ansi_designation(&desig, entry.name);
    }
}

fn verify_resolved_ansi_designation(desig: &str, expected_nominal: &str) {
    let req = serde_json::json!({ "designation": desig, "class": "2A" });
    let resolved_json = handle_thread_resolve(&req.to_string())
        .unwrap_or_else(|e| panic!("resolve {desig:?} failed: {e}"));
    let info: ThreadInfoResult = serde_json::from_str(&resolved_json).expect("decode resolve");
    assert!(!info.metric, "{desig} must resolve as imperial");
    assert_eq!(info.thread_type, "ANSI");
    assert_eq!(info.nominal_size, expected_nominal);
    assert!(info.major_diameter > 0.0 && info.pitch > 0.0);
    assert!(info.minor_diameter < info.major_diameter);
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

#[test]
fn queries_and_resolves_jis_pipe_thread_13_157_g_quarter() {
    let query = serde_json::json!({ "threadType": "JIS Pipe Threads", "nominalSize": "13.157" });
    let table_json = handle_thread_table_query(&query.to_string()).expect("JIS Pipe tableQuery");
    let table: ThreadTableQueryResult = serde_json::from_str(&table_json).expect("decode");
    assert_eq!(table.designations, Some(vec!["G 1/4".into()]));
    assert_eq!(table.classes, Some(vec!["A".into(), "B".into()]));
    let req = serde_json::json!({ "designation": "G 1/4", "class": "A" });
    let info: ThreadInfoResult =
        serde_json::from_str(&handle_thread_resolve(&req.to_string()).expect("resolve G 1/4"))
            .expect("decode G 1/4");
    assert_eq!(info.nominal_size, "13.157");
    assert!((info.major_diameter - 13.157).abs() < 1e-6);
}

/// The panel of the Thread feature offers all rows of the tables, and no other name (#4424).
#[test]
fn the_thread_panel_offers_the_designations_of_the_tables() {
    let sizes = [METRIC_SIZES, ANSI_SIZES, JIS_PIPE_SIZES].into_iter();
    let mut in_tables = Vec::new();
    for size in sizes.flatten() {
        for pitch in size.pitches {
            in_tables.push(format_designation(size, *pitch));
        }
    }
    assert_eq!(crate::features::thread::DESIGNATIONS, in_tables);
}
