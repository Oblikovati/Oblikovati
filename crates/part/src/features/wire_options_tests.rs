// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::fixture;
use oblikovati_api::wire::{METHOD_ANALYSIS_CONTINUITY, METHOD_INSPECT_DEVIATION_MAP};
use serde_json::json;

#[test]
fn a_color_option_of_a_deviation_map_is_refused_by_its_name() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    part.add_surface(0.0, 2.0);
    assert!(
        part.request(METHOD_INSPECT_DEVIATION_MAP, &json!({}))
            .is_ok()
    );
    for (args, wanted) in [
        (json!({ "ramp": "rainbow" }), "ramp"),
        (json!({ "acceptable": "1 mm" }), "acceptable"),
        (json!({ "absolute": true }), "absolute"),
        (json!({ "bands": true }), "bands"),
    ] {
        let refused = part
            .request(METHOD_INSPECT_DEVIATION_MAP, &args)
            .unwrap_err();
        assert!(refused.to_string().contains(wanted), "{refused}");
    }
}

#[test]
fn a_limit_for_the_curvature_rate_is_refused_with_its_value() {
    let side = json!({ "bodyIndex": 0 });
    let args = json!({ "a": side, "b": side, "tolerances": { "curvatureRateRel": 0.25 } });
    let refused = fixture()
        .request(METHOD_ANALYSIS_CONTINUITY, &args)
        .unwrap_err();
    assert!(
        refused.to_string().contains("curvatureRateRel 0.25"),
        "{refused}"
    );
    assert!(refuse_rate_ratio(None).is_ok());
}
