// SPDX-License-Identifier: GPL-2.0-only
use super::super::{SketchToolKind, SketchToolSlice, SketchWireSession};
use oblikovati_command_core::PanelValue;
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

fn values(pairs: &[(&str, &str)]) -> Values {
    let text = |value: &str| PanelValue::Text(value.into());
    let pairs = pairs
        .iter()
        .map(|(id, value)| ((*id).to_owned(), text(value)));
    pairs.collect()
}

fn sizes(names: [&str; 2]) -> Vec<(String, String)> {
    names
        .map(|name| ("1 mm".to_owned(), name.to_owned()))
        .to_vec()
}

fn source(session: &SketchWireSession, values: &Values, made: &[&str]) -> Option<String> {
    let made: Vec<_> = made.iter().map(|&name| name.to_owned()).collect();
    let tool = SketchToolSlice::new(SketchToolKind::Chamfer);
    tool.linked_size(values, (session, 1), &made, "1 mm")
}

#[test]
fn only_a_single_distance_has_a_second_size_that_follows_the_first() {
    let session = SketchWireSession::default();
    let two = values(&[("primary", "1 mm"), ("secondary", "1 mm")]);
    assert_eq!(
        source(&session, &values(&[]), &["d1"]).as_deref(),
        Some("d1")
    );
    assert_eq!(source(&session, &two, &["d1"]), None);
    assert_eq!(source(&session, &values(&[]), &[]), None);
}

#[test]
fn a_new_corner_follows_the_first_one_only_with_the_switch() {
    let mut session = SketchWireSession::default();
    let tool = SketchToolSlice::new(SketchToolKind::Chamfer);
    let equal = values(&[("equal", "on")]);
    session.note_chamfer(1, (&tool, &equal), sizes(["d59", "d60"]));
    session.note_chamfer(1, (&tool, &equal), sizes(["d61", "d62"]));
    assert_eq!(source(&session, &equal, &[]).as_deref(), Some("d59"));
    assert_eq!(source(&session, &values(&[]), &[]), None);
    let longer = tool.linked_size(&equal, (&session, 1), &[], "2 mm");
    assert_eq!(longer, None, "another size starts a new group");
    session.end_chamfer_group();
    assert_eq!(source(&session, &equal, &[]), None);
}
