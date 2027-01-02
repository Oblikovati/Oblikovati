// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use serde_json::json;

#[test]
fn a_request_changes_only_the_options_that_it_has() {
    let before = StitchOptions {
        keep_originals: true,
        ..StitchOptions::default()
    };
    let args = json!({ "detachPeriodic": true, "useDocumentTolerance": null });
    let options = with_options(&args, before).unwrap();
    assert!(options.detach_periodic && options.keep_originals);
    assert!(!options.use_document_tolerance && !options.detach_single_curve_edges);
}

#[test]
fn an_option_that_is_not_true_or_false_is_refused_with_its_name() {
    let args = json!({ "detachSingleCurveEdges": "yes" });
    let error = with_options(&args, StitchOptions::default()).unwrap_err();
    let error = error.to_string();
    assert!(error.contains("detachSingleCurveEdges \"yes\""), "{error}");
}

#[test]
fn all_four_options_have_a_name() {
    for key in ["useDocumentTolerance", "detachPeriodic", "keepOriginals"] {
        assert!(is_option(key), "{key}");
    }
    assert!(is_option("detachSingleCurveEdges") && !is_option("tolerance"));
}

#[test]
fn the_document_tolerance_permits_no_second_one() {
    let document = StitchOptions {
        use_document_tolerance: true,
        ..StitchOptions::default()
    };
    assert!(require_one_tolerance(document, " ").is_ok());
    assert!(require_one_tolerance(StitchOptions::default(), "1 mm").is_ok());
    let error = require_one_tolerance(document, "1 mm").unwrap_err();
    assert!(error.to_string().contains("useDocumentTolerance true"));
}
