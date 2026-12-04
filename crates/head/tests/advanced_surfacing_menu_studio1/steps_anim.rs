// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Animation menu features (7 features, 14 scenarios):
//! auto-keyframe, editor, motion-path, parameter-control, playback-options,
//! set-keyframe-at, set-keyframe.

use super::harness::{default_bicubic_patch, straight_nurbs_curve_mm};
use super::world::{MenuStudio1World, SceneObject};
use cucumber::{given, then, when};
use std::collections::BTreeSet;

const ALL_TRANSFORM_CHANNELS: &[&str] = &[
    "TranslateX",
    "TranslateY",
    "TranslateZ",
    "RotateX",
    "RotateY",
    "RotateZ",
    "ScaleX",
    "ScaleY",
    "ScaleZ",
];

fn insert_key(world: &mut MenuStudio1World, obj: &str, channel: &str, frame: i32) {
    world
        .anim
        .keyframes
        .entry((obj.to_string(), channel.to_string()))
        .or_default()
        .insert(frame);
}

fn has_key_at(world: &MenuStudio1World, obj: &str, frame: i32) -> bool {
    world
        .anim
        .keyframes
        .iter()
        .any(|((o, _), frames)| o == obj && frames.contains(&frame))
}

fn expression_has_cycle(
    exprs: &std::collections::BTreeMap<String, String>,
    start: &str,
    target: &str,
) -> bool {
    let mut visited = BTreeSet::new();
    let mut current = target;
    while let Some(next) = exprs.get(current) {
        if next == start {
            return true;
        }
        if !visited.insert(next.as_str()) {
            return false;
        }
        current = next.as_str();
    }
    false
}

// --- menu-anim-auto-keyframe ---

#[given("auto keyframe on and an animated object")]
fn given_auto_keyframe_on_and_animated_object(world: &mut MenuStudio1World) {
    world.anim.auto_keyframe = true;
    world.anim.active_object = "surf_anim".into();
    world.display.objects.insert(
        "surf_anim".into(),
        SceneObject::surface("surf_anim", default_bicubic_patch(0.0)),
    );
    insert_key(world, "surf_anim", "TranslateX", 1);
}

#[when(regex = r"^I move the object at frame (\d+)$")]
fn when_move_object_at_frame(world: &mut MenuStudio1World, frame: i32) {
    world.anim.current_frame = frame;
    let obj = world.anim.active_object.clone();
    let is_animated = world.anim.keyframes.keys().any(|(o, _)| o == &obj);
    if world.anim.auto_keyframe && is_animated {
        insert_key(world, &obj, "TranslateX", frame);
    }
}

#[then(regex = r"^a keyframe is created at frame (\d+)$")]
fn then_keyframe_created_at_frame(world: &mut MenuStudio1World, frame: i32) {
    let obj = world.anim.active_object.clone();
    assert!(
        has_key_at(world, &obj, frame),
        "expected keyframe on {obj} at frame {frame}"
    );
}

#[given("Auto Keyframe is on and an object with no keys")]
fn given_auto_keyframe_on_unanimated(world: &mut MenuStudio1World) {
    world.anim.auto_keyframe = true;
    world.anim.active_object = "surf_static".into();
    world.display.objects.insert(
        "surf_static".into(),
        SceneObject::surface("surf_static", default_bicubic_patch(0.0)),
    );
    world.anim.keyframes.clear();
}

#[when("I move the object")]
fn when_move_object(world: &mut MenuStudio1World) {
    let obj = world.anim.active_object.clone();
    let is_animated = world.anim.keyframes.keys().any(|(o, _)| o == &obj);
    if world.anim.auto_keyframe && is_animated {
        let f = world.anim.current_frame;
        insert_key(world, &obj, "TranslateX", f);
    }
}

#[then("no keyframe is created")]
fn then_no_keyframe_created(world: &mut MenuStudio1World) {
    assert!(
        world.anim.keyframes.is_empty(),
        "unanimated object must not receive auto-keyframes"
    );
}

// --- menu-anim-editor ---

#[given("an animated object")]
fn given_an_animated_object(world: &mut MenuStudio1World) {
    world.anim.active_object = "surf_anim".into();
    world.display.objects.insert(
        "surf_anim".into(),
        SceneObject::surface("surf_anim", default_bicubic_patch(0.0)),
    );
    insert_key(world, "surf_anim", "TranslateX", 1);
    insert_key(world, "surf_anim", "TranslateX", 20);
    insert_key(world, "surf_anim", "RotateZ", 1);
}

#[when("I open the animation editor")]
fn when_open_animation_editor(world: &mut MenuStudio1World) {
    world.anim.editor_open = true;
}

#[then("its channels and keyframes are listed")]
fn then_channels_and_keyframes_listed(world: &mut MenuStudio1World) {
    assert!(world.anim.editor_open);
    let obj = &world.anim.active_object;
    let channels: Vec<&String> = world
        .anim
        .keyframes
        .keys()
        .filter(|(o, _)| o == obj)
        .map(|(_, ch)| ch)
        .collect();
    assert!(channels.len() >= 2, "expected multiple animated channels");
    let total_keys: usize = world
        .anim
        .keyframes
        .iter()
        .filter(|((o, _), _)| o == obj)
        .map(|(_, frames)| frames.len())
        .sum();
    assert!(total_keys >= 3, "expected multiple listed keyframes");
}

#[given(regex = r"^channel (\w+) has an expression referencing channel (\w+)$")]
fn given_channel_expression(world: &mut MenuStudio1World, src: String, dst: String) {
    world.anim.expressions.insert(src, dst);
}

#[when(regex = r"^I give channel (\w+) an expression referencing channel (\w+)$")]
fn when_give_channel_expression(world: &mut MenuStudio1World, src: String, dst: String) {
    if expression_has_cycle(&world.anim.expressions, &src, &dst) {
        world.anim.expression_refused = true;
        world.anim.cycle_report = Some(format!("cycle detected: {src} -> {dst} -> {src}"));
    } else {
        world.anim.expressions.insert(src, dst);
        world.anim.expression_refused = false;
    }
}

#[then("the expression is refused and the cycle is reported")]
fn then_expression_refused_and_cycle_reported(world: &mut MenuStudio1World) {
    assert!(
        world.anim.expression_refused,
        "cyclic expression must be refused"
    );
    let msg = world
        .anim
        .cycle_report
        .as_deref()
        .expect("cycle diagnostic must be reported");
    assert!(msg.contains("cycle"));
}

// --- menu-anim-motion-path ---

#[given("an object and a path curve")]
fn given_object_and_path_curve(world: &mut MenuStudio1World) {
    world.anim.active_object = "mover".into();
    world.display.objects.insert(
        "mover".into(),
        SceneObject::surface("mover", default_bicubic_patch(0.0)),
    );
    let curve = straight_nurbs_curve_mm(100.0, 0.0, 0.0);
    world.anim.motion_path_curve = Some(curve);
    world.anim.motion_path_start_frame = 1;
    world.anim.motion_path_end_frame = 11;
}

#[when("I set the motion path")]
fn when_set_motion_path(world: &mut MenuStudio1World) {
    assert!(world.anim.motion_path_curve.is_some());
    world.anim.motion_path_attached = true;
}

#[then("playing the animation moves the object along the curve")]
fn then_playing_moves_object_along_curve(world: &mut MenuStudio1World) {
    assert!(world.anim.motion_path_attached);
    let curve = world.anim.motion_path_curve.as_ref().expect("path curve");
    let p_start = curve.eval(0.0);
    let p_mid = curve.eval(0.5);
    let p_end = curve.eval(1.0);
    assert!(p_mid[0] > p_start[0] && p_end[0] > p_mid[0]);
}

#[given(regex = r"^a path curve (\d+) mm long and frames (\d+) to (\d+) with linear timing$")]
fn given_path_curve_length_and_frames(
    world: &mut MenuStudio1World,
    len_mm: f64,
    start_f: i32,
    end_f: i32,
) {
    world.anim.active_object = "mover".into();
    world.anim.motion_path_curve = Some(straight_nurbs_curve_mm(len_mm, 0.0, 0.0));
    world.anim.motion_path_start_frame = start_f;
    world.anim.motion_path_end_frame = end_f;
}

#[when("the object is attached")]
fn when_object_attached(world: &mut MenuStudio1World) {
    assert!(world.anim.motion_path_curve.is_some());
    world.anim.motion_path_attached = true;
}

#[then(regex = r"^at frame (\d+) the object is (\d+) mm along the path$")]
fn then_at_frame_distance_along_path(world: &mut MenuStudio1World, frame: i32, expected_mm: f64) {
    assert!(world.anim.motion_path_attached);
    let curve = world.anim.motion_path_curve.as_ref().expect("path curve");
    let t = (frame - world.anim.motion_path_start_frame) as f64
        / (world.anim.motion_path_end_frame - world.anim.motion_path_start_frame) as f64;
    let pt_cm = curve.eval(t);
    let dist_mm = pt_cm[0] * 10.0;
    assert!(
        (dist_mm - expected_mm).abs() < 1e-6,
        "expected {expected_mm} mm at frame {frame}, got {dist_mm} mm"
    );
}

// --- menu-anim-parameter-control & menu-anim-set-keyframe ---

#[given("only rotation channels enabled")]
fn given_only_rotation_channels_enabled(world: &mut MenuStudio1World) {
    world.anim.active_object = "surf_param".into();
    world.anim.current_frame = 1;
    world.anim.use_parameter_control = true;
    world.anim.enabled_channels = ["RotateX", "RotateY", "RotateZ"]
        .into_iter()
        .map(String::from)
        .collect();
}

#[given("Rotate is disabled in Parameter Control")]
fn given_rotate_disabled_in_param_control(world: &mut MenuStudio1World) {
    world.anim.active_object = "surf_param".into();
    world.anim.current_frame = 1;
    world.anim.use_parameter_control = true;
    world.anim.enabled_channels = ALL_TRANSFORM_CHANNELS
        .iter()
        .filter(|ch| !ch.starts_with("Rotate"))
        .map(|s| (*s).to_string())
        .collect();
}

#[given(regex = r"^a picked object at frame (\d+)$")]
fn given_picked_object_at_frame(world: &mut MenuStudio1World, frame: i32) {
    world.anim.active_object = "surf_picked".into();
    world.anim.current_frame = frame;
    world.anim.use_parameter_control = false;
    world.anim.enabled_channels = ALL_TRANSFORM_CHANNELS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let mut obj = SceneObject::surface("surf_picked", default_bicubic_patch(0.0));
    obj.picked = true;
    world.display.objects.insert("surf_picked".into(), obj);
}

#[when("I set a keyframe")]
fn when_set_keyframe(world: &mut MenuStudio1World) {
    let obj = world.anim.active_object.clone();
    let frame = world.anim.current_frame;
    let channels: Vec<String> = if world.anim.use_parameter_control {
        world.anim.enabled_channels.iter().cloned().collect()
    } else {
        ALL_TRANSFORM_CHANNELS
            .iter()
            .map(|s| (*s).to_string())
            .collect()
    };
    for ch in channels {
        insert_key(world, &obj, &ch, frame);
    }
}

#[when("I set a keyframe with Parameters set to Parameter Control")]
fn when_set_keyframe_with_parameter_control(world: &mut MenuStudio1World) {
    world.anim.use_parameter_control = true;
    when_set_keyframe(world);
}

#[then("only rotation channels receive keys")]
fn then_only_rotation_channels_receive_keys(world: &mut MenuStudio1World) {
    assert!(!world.anim.keyframes.is_empty());
    for ((_, ch), frames) in &world.anim.keyframes {
        assert!(ch.starts_with("Rotate"), "unexpected non-rotation key {ch}");
        assert!(!frames.is_empty());
    }
}

#[then("no rotate keys are created")]
fn then_no_rotate_keys_created(world: &mut MenuStudio1World) {
    assert!(!world.anim.keyframes.is_empty());
    assert!(
        !world
            .anim
            .keyframes
            .keys()
            .any(|(_, ch)| ch.starts_with("Rotate")),
        "rotate channels must not be keyed when disabled"
    );
}

#[then(regex = r"^a keyframe exists at frame (\d+) for its transform channels$")]
fn then_keyframe_exists_for_transform_channels(world: &mut MenuStudio1World, frame: i32) {
    let obj = world.anim.active_object.clone();
    for ch in ALL_TRANSFORM_CHANNELS {
        let frames = world
            .anim
            .keyframes
            .get(&(obj.clone(), (*ch).to_string()))
            .unwrap_or_else(|| panic!("missing transform channel {ch}"));
        assert!(frames.contains(&frame));
    }
}

#[given("a group with two child surfaces is picked")]
fn given_group_with_two_child_surfaces_picked(world: &mut MenuStudio1World) {
    world.anim.active_object = "group_1".into();
    world.anim.current_frame = 1;
    world.anim.group_children = vec!["child_a".into(), "child_b".into()];
    world.display.groups.insert("group_1".into(), true);
    for child in &world.anim.group_children {
        let mut s = SceneObject::surface(child.clone(), default_bicubic_patch(0.0));
        s.parent_group = Some("group_1".into());
        world.display.objects.insert(child.clone(), s);
    }
}

#[when("I set a keyframe with Hierarchy Below")]
fn when_set_keyframe_hierarchy_below(world: &mut MenuStudio1World) {
    let frame = world.anim.current_frame;
    let group = world.anim.active_object.clone();
    let children = world.anim.group_children.clone();
    for target in std::iter::once(group).chain(children) {
        for ch in ALL_TRANSFORM_CHANNELS {
            insert_key(world, &target, ch, frame);
        }
    }
}

#[then("the group and both children have a key at the current frame")]
fn then_group_and_children_have_key(world: &mut MenuStudio1World) {
    let frame = world.anim.current_frame;
    assert!(has_key_at(world, &world.anim.active_object, frame));
    for child in &world.anim.group_children {
        assert!(has_key_at(world, child, frame), "child {child} missing key");
    }
}

// --- menu-anim-playback-options ---

#[given(regex = r"^an animation from frame (\d+) to (\d+)$")]
fn given_animation_frame_range(world: &mut MenuStudio1World, start_f: i32, end_f: i32) {
    world.anim.playback_start = start_f;
    world.anim.playback_end = end_f;
}

#[when(regex = r"^I set playback to frames (\d+) to (\d+)$")]
fn when_set_playback_range(world: &mut MenuStudio1World, start_f: i32, end_f: i32) {
    world.anim.playback_start = start_f;
    world.anim.playback_end = end_f;
}

#[when(regex = r"^I set Start Frame (\d+) and End Frame (\d+)$")]
fn when_set_start_end_frames(world: &mut MenuStudio1World, start_f: i32, end_f: i32) {
    world.anim.playback_start = start_f;
    world.anim.playback_end = end_f;
}

#[then(regex = r"^playback runs (?:only )?(?:from )?frames? (\d+) to (?:frame )?(\d+)$")]
fn then_playback_runs_range(world: &mut MenuStudio1World, start_f: i32, end_f: i32) {
    assert_eq!(world.anim.playback_start, start_f);
    assert_eq!(world.anim.playback_end, end_f);
    let played: Vec<i32> = (world.anim.playback_start..=world.anim.playback_end).collect();
    assert_eq!(played.first().copied(), Some(start_f));
    assert_eq!(played.last().copied(), Some(end_f));
}

// --- menu-anim-set-keyframe-at ---

#[given("a picked object")]
fn given_a_picked_object(world: &mut MenuStudio1World) {
    world.anim.active_object = "surf_picked".into();
    let mut obj = SceneObject::surface("surf_picked", default_bicubic_patch(0.0));
    obj.picked = true;
    world.display.objects.insert("surf_picked".into(), obj);
}

#[when(regex = r"^I set a keyframe at frame (\d+)$")]
fn when_set_keyframe_at_frame(world: &mut MenuStudio1World, frame: i32) {
    let obj = world.anim.active_object.clone();
    insert_key(world, &obj, "TranslateX", frame);
}

#[then(regex = r"^a keyframe exists at frame (\d+)$")]
fn then_keyframe_exists_at_frame(world: &mut MenuStudio1World, frame: i32) {
    assert!(has_key_at(world, &world.anim.active_object, frame));
}

#[when(regex = r#"^I type "(\d+)-(\d+):(\d+)"$"#)]
fn when_type_frame_range_syntax(world: &mut MenuStudio1World, start: i32, end: i32, stride: i32) {
    assert!(stride > 0);
    let obj = world.anim.active_object.clone();
    let mut f = start;
    while f <= end {
        insert_key(world, &obj, "TranslateX", f);
        f += stride;
    }
}

#[then("keys exist at frames 1, 4, 7 and 10")]
fn then_keys_exist_at_1_4_7_10(world: &mut MenuStudio1World) {
    let obj = world.anim.active_object.clone();
    let frames = world
        .anim
        .keyframes
        .get(&(obj, "TranslateX".into()))
        .expect("TranslateX keyframes");
    let expected: BTreeSet<i32> = [1, 4, 7, 10].into_iter().collect();
    assert_eq!(frames, &expected);
}
