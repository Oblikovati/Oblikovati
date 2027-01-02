// SPDX-License-Identifier: GPL-2.0-only
//! The flat plate on which the tests of the flange tools roll an edge (#4405).
use crate::features::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, chosen, fixture, selected},
};
use oblikovati_command_core::PanelValue;
use serde_json::{Value, json};

pub(super) type Field = (&'static str, PanelValue);

/// The plate from (0, 0, 0) to (6, 6, 0) cm with the normal +Z, and its edge x = 6.
pub(super) fn plate() -> (Fixture, String) {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let edge = part.edge([6.0, 3.0, 0.0]);
    (part, edge)
}

/// The selection of edges with these keys.
pub(super) fn edges<const N: usize>(keys: [&str; N]) -> PanelValue {
    let keys = keys.map(|key| format!("edge:{key}"));
    selected(keys.each_ref().map(String::as_str))
}

/// Draw a line on the plate at this X; gives the selector of the curve.
pub(super) fn line_on(part: &mut Fixture, x: f64) -> String {
    let id = |part: &Fixture| part.doc.features().features().last().unwrap().id().0;
    let plate = format!("body:{}", id(part));
    let points = [0.0, 2.0, 4.0, 6.0].map(|y| format!("{x},{y},1"));
    let points = points.each_ref().map(String::as_str);
    part.panel(Kind::CvCurve, &[("points", selected(points))]);
    let line = format!("feature:{}", id(part));
    let project = [
        ("curve", selected([&line])),
        ("operation", chosen("Project")),
        ("surfaces", selected([&plate])),
    ];
    part.panel(Kind::EditCurve, &project);
    format!("feature:{}", id(part))
}

/// The reference of an edge in the arguments of `features.add`.
pub(super) fn entity(key: &str) -> Value {
    json!([{ "referenceKey": key }])
}

/// Each place is the middle of an edge.
pub(super) fn assert_edges<const N: usize>(part: &mut Fixture, places: [[f64; 3]; N]) {
    for place in places {
        part.edge(place);
    }
}
