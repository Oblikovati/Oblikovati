// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::{call_wire, part_panel_picks_tests::runtime_over_box};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use serde_json::json;

#[test]
fn the_middle_of_a_chain_has_one_input_and_one_dependent() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    for _ in 0..2 {
        let last = rt.listed_bodies().unwrap().pop().unwrap();
        let faces = last.face_keys.unwrap_or_default();
        let args = json!({"surfaceKeys": [faces[0]], "distance": "10 mm"});
        let request = json!({"kind": "surfaceOffset", "args": args});
        call_wire(&mut rt, METHOD_FEATURES_ADD, request);
    }
    let document = rt.workspace.active_document().unwrap();
    let features = document.as_part().unwrap().document().features().features();
    let ids: Vec<_> = features
        .iter()
        .map(|it| DatumFeatureId(it.id().0))
        .collect();
    let related = |selected: &[DatumFeatureId]| {
        let GuiRelatedFeatures { inputs, dependents } = rt.related_features(selected);
        [inputs, dependents]
    };
    assert_eq!(related(&ids[1..2]), [vec![ids[0]], vec![ids[2]]]);
    assert_eq!(related(&ids[..2]), [vec![], vec![ids[2]]]);
    assert_eq!(related(&[]), [vec![], vec![]]);
}
