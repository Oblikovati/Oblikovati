// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::fixture;
use serde_json::json;

#[test]
fn a_shared_point_is_one_item_of_the_master() {
    let mut part = fixture();
    let own = json!({ "points": [[4, 0, 0], [8, 1, 0]], "degree": 1 });
    let master = part.add("editPointCurve", own)["id"].as_u64().unwrap();
    let follows = json!({
        "points": [[0, 0, 0], [3, 0, 0]], "degree": 1,
        "endSnap": { "target": { "featureId": master }, "at": "start" }
    });
    let follower = part.add("editPointCurve", follows)["id"].as_u64().unwrap();
    let curves = part.doc.blend_curves(&[master, follower].into()).unwrap();
    let items = curves.pick_items();
    let names: Vec<_> = items.iter().map(|(name, _)| name.clone()).collect();
    let wanted = [(master, 0), (master, 1), (follower, 0)].map(|(f, i)| item(f, i));
    assert_eq!(names, wanted);
    for (name, at) in &items {
        assert_eq!(part.doc.blend_point_place(name).unwrap(), Some(*at));
    }
    assert!(part.doc.blend_point_place(&item(master, 9)).is_err());
    assert_eq!(part.doc.blend_point_place("edge:0a").unwrap(), None);
}
