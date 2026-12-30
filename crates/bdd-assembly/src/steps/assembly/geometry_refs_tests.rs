// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn body(keys: &[&str]) -> BodyTopology {
    let face = |key: &&str| TopologyRef {
        key: (*key).to_owned(),
        ..TopologyRef::default()
    };
    BodyTopology {
        faces: Some(keys.iter().map(face).collect()),
        ..BodyTopology::default()
    }
}

#[test]
fn each_entity_keeps_the_number_of_its_body() {
    let bodies = vec![body(&["a", "b"]), body(&["c"])];
    let found = entities(bodies, |body| body.faces.unwrap_or_default());
    let found: Vec<_> = found
        .iter()
        .map(|entity| (entity.body_index, entity.key.as_str()))
        .collect();
    assert_eq!(found, [(0, "a"), (0, "b"), (1, "c")]);
}
