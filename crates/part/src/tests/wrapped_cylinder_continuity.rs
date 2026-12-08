// SPDX-License-Identifier: GPL-2.0-only
//! Seam-crossing ray-hit continuity and stale support refusal tests (#4187).
use super::*;
#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;

#[test]
fn wrapped_cylinder_ray_hit_preserves_seam_continuity_and_stale_support_is_refused() {
    let (mut history, guid, cyl_feature, face_ref, _) = build_named_cylinder_part();
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .unwrap();
    let body = eval.body(cyl_feature).unwrap();
    let info = inspect_named_cylinder_face_with_policy(
        body,
        &history,
        guid,
        face_ref.key(),
        0.0,
        test_policy(),
    )
    .unwrap()
    .expect("cylindrical support info");

    let (p_neg, n_neg) = info.evaluate_developed(-1.0, 10.0);
    let ray_neg = [
        [
            p_neg[0] + n_neg[0] * 5.0,
            p_neg[1] + n_neg[1] * 5.0,
            p_neg[2],
        ],
        [-n_neg[0], -n_neg[1], 0.0],
    ];
    let hit0 = info.ray_hit_developed(ray_neg, Some(-1.0)).unwrap();
    assert!((hit0[0] - (-1.0)).abs() < 1e-6 && (hit0[1] - 10.0).abs() < 1e-6);

    let (p_pos, n_pos) = info.evaluate_developed(1.0, 11.0);
    let ray_pos = [
        [
            p_pos[0] + n_pos[0] * 5.0,
            p_pos[1] + n_pos[1] * 5.0,
            p_pos[2],
        ],
        [-n_pos[0], -n_pos[1], 0.0],
    ];
    let hit1 = info.ray_hit_developed(ray_pos, Some(hit0[0])).unwrap();
    assert!((hit1[0] - 1.0).abs() < 1e-6 && (hit1[1] - 11.0).abs() < 1e-6);

    let (sketch, selection) =
        add_wrapped_rect_sketch(&mut history, face_ref, 0.0, [-1.0, 1.0], [5.0, 8.0]);
    let boss_def = SketchPrismDefinition::new(
        sketch,
        selection,
        [
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
            DatumLength::Constant(1.0),
        ],
    )
    .unwrap();
    let token = history.begin("Stale Support").unwrap();
    let boss_feature = history
        .edit::<_, String>(&token, |candidate, reservations| {
            candidate
                .work_geometry
                .set_suppressed(cyl_feature, true)
                .map_err(|e| e.to_string())?;
            candidate
                .create_sketch_prism("StaleBoss", boss_def, reservations)
                .map_err(|e| e.to_string())
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, guid, test_policy());
    let eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .unwrap();
    assert!(
        eval.body(boss_feature).is_none(),
        "wrapped boss on suppressed/stale cylinder support must be refused"
    );
}
