// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the reference of an isoparametric curve (#4405).
use super::*;

#[test]
fn a_reference_returns_from_its_text() {
    for text in ["iso:u:0.3:0a1b", "iso:v:0.9:ff"] {
        assert_eq!(IsoCurve::parse(text).unwrap().unwrap().to_string(), text);
    }
    assert_eq!(IsoCurve::parse("edge:0a1b"), None);
}

#[test]
fn a_wrong_reference_is_refused_with_its_text() {
    for text in [
        "iso:w:0.3:0a",
        "iso:u:1:0a",
        "iso:u:NaN:0a",
        "iso:u:0.3:",
        "iso:u",
    ] {
        let error = IsoCurve::parse(text).unwrap().unwrap_err();
        assert!(error.contains(text), "{error}");
    }
}

#[test]
fn a_place_near_an_edge_selects_the_first_inner_curve() {
    let steps = [0.0, 0.29, 0.52, 1.0].map(IsoCurve::nearest_step);
    assert_eq!(steps, [0.1, 0.3, 0.5, 0.9]);
}
