// SPDX-License-Identifier: GPL-2.0-only
use crate::{codec::PartCodec, document::PartDocument, features::test_args_fixture::fixture};
use serde_json::json;

fn part_with_curve() -> (PartDocument, u64) {
    let mut part = fixture();
    let points = [[0.0, 0.0, 0.0], [4.0, 2.0, 0.0], [8.0, 0.0, 0.0]];
    part.add("editPointCurve", json!({ "points": points, "degree": 3 }));
    let id = part.doc.features().features().last().unwrap().id().0;
    (part.doc, id)
}

fn saved(part: &PartDocument) -> String {
    String::from_utf8(PartCodec::save_opd(part).unwrap()).unwrap()
}

fn shown_points(part: &PartDocument, id: u64) -> usize {
    let curves = part.shown_blend_curves(&[id].into()).unwrap();
    curves.points().count()
}

#[test]
fn hidden_points_stay_hidden_in_the_file_until_they_are_shown() {
    let (mut part, id) = part_with_curve();
    assert!(!saved(&part).contains("hiddenBlendPoints"));
    assert_eq!(shown_points(&part, id), 3);
    assert!(!part.toggle_blend_points(id).unwrap());
    let mut opened = PartCodec::load_opd(saved(&part).as_bytes()).unwrap();
    assert_eq!(shown_points(&opened, id), 0);
    assert_eq!(
        opened.blend_curves(&[id].into()).unwrap().points().count(),
        3
    );
    assert!(opened.toggle_blend_points(id).unwrap());
    assert_eq!(shown_points(&opened, id), 3);
    assert!(!saved(&opened).contains("hiddenBlendPoints"));
}

#[test]
fn a_feature_without_blend_points_and_a_wrong_section_are_refused() {
    let (mut part, id) = part_with_curve();
    assert!(part.toggle_blend_points(id + 90).is_err());
    part.toggle_blend_points(id).unwrap();
    let wrong = saved(&part).replace(
        &format!("hiddenBlendPoints:\n- {id}\n"),
        "hiddenBlendPoints:\n- first\n",
    );
    let cause = PartCodec::load_opd(wrong.as_bytes())
        .unwrap_err()
        .to_string();
    assert!(
        cause.contains("hiddenBlendPoints") && cause.contains("first"),
        "{cause}"
    );
}
