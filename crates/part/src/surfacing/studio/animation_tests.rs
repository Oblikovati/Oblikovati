// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn auto_keyframe_only_keys_already_animated_objects() {
    let mut anim = StudioAnimationState {
        auto_keyframe: true,
        active_object: "surf_1".into(),
        ..Default::default()
    };
    assert!(!anim.move_active_object_at(10));
    assert!(anim.keyframes.is_empty());

    anim.insert_key("surf_1", "TranslateX", 1);
    assert!(anim.move_active_object_at(10));
    assert!(anim.has_key_at("surf_1", 10));
}

#[test]
fn channel_expression_rejects_cycles() {
    let mut anim = StudioAnimationState::default();
    assert!(anim.set_channel_expression("A", "B").is_ok());
    assert!(anim.set_channel_expression("B", "A").is_err());
    assert!(anim.expression_refused);
    assert!(anim.cycle_report.as_deref().unwrap().contains("cycle"));
}

#[test]
fn strided_frame_range_inserts_expected_frames() {
    let mut anim = StudioAnimationState {
        active_object: "obj".into(),
        ..Default::default()
    };
    anim.set_keyframe_range(1, 10, 3).unwrap();
    let frames = anim
        .keyframes
        .get(&("obj".into(), "TranslateX".into()))
        .unwrap();
    let expected: BTreeSet<i32> = [1, 4, 7, 10].into_iter().collect();
    assert_eq!(frames, &expected);
}
