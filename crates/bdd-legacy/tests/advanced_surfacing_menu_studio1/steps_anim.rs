// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Animation menu features (7 features, 14 scenarios):
//! auto-keyframe, editor, motion-path, parameter-control, playback-options,
//! set-keyframe-at, set-keyframe.

use super::harness::{default_bicubic_patch, straight_nurbs_curve_mm};
use super::world::MenuStudio1World;
use cucumber::{given, then, when};
use oblikovati_model::surfacing::studio::{ALL_TRANSFORM_CHANNELS, StudioSceneObject};
use std::collections::BTreeSet;

// --- menu-anim-auto-keyframe ---

#[given("auto keyframe on and an animated object")]
fn given_auto_keyframe_on_and_animated_object(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.animation.auto_keyframe = true;
    ws.animation.active_object = "surf_anim".into();
    ws.display.objects.insert(
        "surf_anim".into(),
        StudioSceneObject::surface("surf_anim", default_bicubic_patch(0.0)),
    );
    ws.animation.insert_key("surf_anim", "TranslateX", 1);
}

#[when(regex = r"^I move the object at frame (\d+)$")]
fn when_move_object_at_frame(world: &mut MenuStudio1World, frame: i32) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .move_active_object_at(frame);
}

#[then(regex = r"^a keyframe is created at frame (\d+)$")]
fn then_keyframe_created_at_frame(world: &mut MenuStudio1World, frame: i32) {
    let anim = &world.owner.studio_workspace().animation;
    let obj = &anim.active_object;
    assert!(
        anim.has_key_at(obj, frame),
        "expected keyframe on {obj} at frame {frame}"
    );
}

#[given("Auto Keyframe is on and an object with no keys")]
fn given_auto_keyframe_on_unanimated(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.animation.auto_keyframe = true;
    ws.animation.active_object = "surf_static".into();
    ws.display.objects.insert(
        "surf_static".into(),
        StudioSceneObject::surface("surf_static", default_bicubic_patch(0.0)),
    );
    ws.animation.keyframes.clear();
}

#[when("I move the object")]
fn when_move_object(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .move_active_object();
}

#[then("no keyframe is created")]
fn then_no_keyframe_created(world: &mut MenuStudio1World) {
    assert!(
        world
            .owner
            .studio_workspace()
            .animation
            .keyframes
            .is_empty(),
        "unanimated object must not receive auto-keyframes"
    );
}

// --- menu-anim-editor ---

#[given("an animated object")]
fn given_an_animated_object(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.animation.active_object = "surf_anim".into();
    ws.display.objects.insert(
        "surf_anim".into(),
        StudioSceneObject::surface("surf_anim", default_bicubic_patch(0.0)),
    );
    ws.animation.insert_key("surf_anim", "TranslateX", 1);
    ws.animation.insert_key("surf_anim", "TranslateX", 20);
    ws.animation.insert_key("surf_anim", "RotateZ", 1);
}

#[when("I open the animation editor")]
fn when_open_animation_editor(world: &mut MenuStudio1World) {
    let _ = world.owner.studio_workspace_mut().animation.open_editor();
}

#[then("its channels and keyframes are listed")]
fn then_channels_and_keyframes_listed(world: &mut MenuStudio1World) {
    let anim = &world.owner.studio_workspace().animation;
    assert!(anim.editor_open);
    let (channels, total_keys) = anim.active_object_channel_summary();
    assert!(channels >= 2, "expected multiple animated channels");
    assert!(total_keys >= 3, "expected multiple listed keyframes");
}

#[given(regex = r"^channel (\w+) has an expression referencing channel (\w+)$")]
fn given_channel_expression(world: &mut MenuStudio1World, src: String, dst: String) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .set_channel_expression(&src, &dst)
        .expect("initial acyclic channel expression");
}

#[when(regex = r"^I give channel (\w+) an expression referencing channel (\w+)$")]
fn when_give_channel_expression(world: &mut MenuStudio1World, src: String, dst: String) {
    let _ = world
        .owner
        .studio_workspace_mut()
        .animation
        .set_channel_expression(&src, &dst);
}

#[then("the expression is refused and the cycle is reported")]
fn then_expression_refused_and_cycle_reported(world: &mut MenuStudio1World) {
    let anim = &world.owner.studio_workspace().animation;
    assert!(anim.expression_refused, "cyclic expression must be refused");
    let msg = anim
        .cycle_report
        .as_deref()
        .expect("cycle diagnostic must be reported");
    assert!(msg.contains("cycle"));
}

// --- menu-anim-motion-path ---

#[given("an object and a path curve")]
fn given_object_and_path_curve(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.animation.active_object = "mover".into();
    ws.display.objects.insert(
        "mover".into(),
        StudioSceneObject::surface("mover", default_bicubic_patch(0.0)),
    );
    ws.animation.motion_path_curve = Some(straight_nurbs_curve_mm(100.0, 0.0, 0.0));
    ws.animation.motion_path_start_frame = 1;
    ws.animation.motion_path_end_frame = 11;
}

#[when("I set the motion path")]
fn when_set_motion_path(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .attach_motion_path()
        .expect("attach motion path");
}

#[then("playing the animation moves the object along the curve")]
fn then_playing_moves_object_along_curve(world: &mut MenuStudio1World) {
    let anim = &world.owner.studio_workspace().animation;
    let p_start = anim
        .eval_motion_path_at_frame(anim.motion_path_start_frame)
        .expect("start point");
    let mid_frame = (anim.motion_path_start_frame + anim.motion_path_end_frame) / 2;
    let p_mid = anim
        .eval_motion_path_at_frame(mid_frame)
        .expect("mid point");
    let p_end = anim
        .eval_motion_path_at_frame(anim.motion_path_end_frame)
        .expect("end point");
    assert!(p_mid[0] > p_start[0] && p_end[0] > p_mid[0]);
}

#[given(regex = r"^a path curve (\d+) mm long and frames (\d+) to (\d+) with linear timing$")]
fn given_path_curve_length_and_frames(
    world: &mut MenuStudio1World,
    len_mm: f64,
    start_f: i32,
    end_f: i32,
) {
    let anim = &mut world.owner.studio_workspace_mut().animation;
    anim.active_object = "mover".into();
    anim.motion_path_curve = Some(straight_nurbs_curve_mm(len_mm, 0.0, 0.0));
    anim.motion_path_start_frame = start_f;
    anim.motion_path_end_frame = end_f;
}

#[when("the object is attached")]
fn when_object_attached(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .attach_motion_path()
        .expect("attach object to motion path");
}

#[then(regex = r"^at frame (\d+) the object is (\d+) mm along the path$")]
fn then_at_frame_distance_along_path(world: &mut MenuStudio1World, frame: i32, expected_mm: f64) {
    let pt_cm = world
        .owner
        .studio_workspace()
        .animation
        .eval_motion_path_at_frame(frame)
        .expect("evaluate motion path");
    let dist_mm = pt_cm[0] * 10.0;
    assert!(
        (dist_mm - expected_mm).abs() < 1e-6,
        "expected {expected_mm} mm at frame {frame}, got {dist_mm} mm"
    );
}

// --- menu-anim-parameter-control & menu-anim-set-keyframe ---

#[given("only rotation channels enabled")]
fn given_only_rotation_channels_enabled(world: &mut MenuStudio1World) {
    let anim = &mut world.owner.studio_workspace_mut().animation;
    anim.active_object = "surf_param".into();
    anim.current_frame = 1;
    anim.use_parameter_control = true;
    anim.enabled_channels = ["RotateX", "RotateY", "RotateZ"]
        .into_iter()
        .map(String::from)
        .collect();
}

#[given("Rotate is disabled in Parameter Control")]
fn given_rotate_disabled_in_param_control(world: &mut MenuStudio1World) {
    let anim = &mut world.owner.studio_workspace_mut().animation;
    anim.active_object = "surf_param".into();
    anim.current_frame = 1;
    anim.use_parameter_control = true;
    anim.enabled_channels = ALL_TRANSFORM_CHANNELS
        .iter()
        .filter(|ch| !ch.starts_with("Rotate"))
        .map(|s| (*s).to_string())
        .collect();
}

#[given(regex = r"^a picked object at frame (\d+)$")]
fn given_picked_object_at_frame(world: &mut MenuStudio1World, frame: i32) {
    let ws = world.owner.studio_workspace_mut();
    ws.animation.active_object = "surf_picked".into();
    ws.animation.current_frame = frame;
    ws.animation.use_parameter_control = false;
    ws.animation.enabled_channels = ALL_TRANSFORM_CHANNELS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    let mut obj = StudioSceneObject::surface("surf_picked", default_bicubic_patch(0.0));
    obj.picked = true;
    ws.display.objects.insert("surf_picked".into(), obj);
}

#[when("I set a keyframe")]
fn when_set_keyframe(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .set_keyframe_current();
}

#[when("I set a keyframe with Parameters set to Parameter Control")]
fn when_set_keyframe_with_parameter_control(world: &mut MenuStudio1World) {
    let anim = &mut world.owner.studio_workspace_mut().animation;
    anim.use_parameter_control = true;
    anim.set_keyframe_current();
}

#[then("only rotation channels receive keys")]
fn then_only_rotation_channels_receive_keys(world: &mut MenuStudio1World) {
    let anim = &world.owner.studio_workspace().animation;
    assert!(!anim.keyframes.is_empty());
    for ((_, ch), frames) in &anim.keyframes {
        assert!(ch.starts_with("Rotate"), "unexpected non-rotation key {ch}");
        assert!(!frames.is_empty());
    }
}

#[then("no rotate keys are created")]
fn then_no_rotate_keys_created(world: &mut MenuStudio1World) {
    let anim = &world.owner.studio_workspace().animation;
    assert!(!anim.keyframes.is_empty());
    assert!(
        !anim
            .keyframes
            .keys()
            .any(|(_, ch)| ch.starts_with("Rotate")),
        "rotate channels must not be keyed when disabled"
    );
}

#[then(regex = r"^a keyframe exists at frame (\d+) for its transform channels$")]
fn then_keyframe_exists_for_transform_channels(world: &mut MenuStudio1World, frame: i32) {
    let anim = &world.owner.studio_workspace().animation;
    let obj = anim.active_object.clone();
    for ch in ALL_TRANSFORM_CHANNELS {
        let frames = anim
            .keyframes
            .get(&(obj.clone(), (*ch).to_string()))
            .unwrap_or_else(|| panic!("missing transform channel {ch}"));
        assert!(frames.contains(&frame));
    }
}

#[given("a group with two child surfaces is picked")]
fn given_group_with_two_child_surfaces_picked(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.animation.active_object = "group_1".into();
    ws.animation.current_frame = 1;
    ws.animation.group_children = vec!["child_a".into(), "child_b".into()];
    ws.display.groups.insert("group_1".into(), true);
    for child in &ws.animation.group_children {
        let mut s = StudioSceneObject::surface(child.clone(), default_bicubic_patch(0.0));
        s.parent_group = Some("group_1".into());
        ws.display.objects.insert(child.clone(), s);
    }
}

#[when("I set a keyframe with Hierarchy Below")]
fn when_set_keyframe_hierarchy_below(world: &mut MenuStudio1World) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .set_keyframe_hierarchy_below();
}

#[then("the group and both children have a key at the current frame")]
fn then_group_and_children_have_key(world: &mut MenuStudio1World) {
    let anim = &world.owner.studio_workspace().animation;
    let frame = anim.current_frame;
    assert!(anim.has_key_at(&anim.active_object, frame));
    for child in &anim.group_children {
        assert!(anim.has_key_at(child, frame), "child {child} missing key");
    }
}

// --- menu-anim-playback-options ---

#[given(regex = r"^an animation from frame (\d+) to (\d+)$")]
fn given_animation_frame_range(world: &mut MenuStudio1World, start_f: i32, end_f: i32) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .set_playback_range(start_f, end_f);
}

#[when(regex = r"^I set playback to frames (\d+) to (\d+)$")]
fn when_set_playback_range(world: &mut MenuStudio1World, start_f: i32, end_f: i32) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .set_playback_range(start_f, end_f);
}

#[when(regex = r"^I set Start Frame (\d+) and End Frame (\d+)$")]
fn when_set_start_end_frames(world: &mut MenuStudio1World, start_f: i32, end_f: i32) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .set_playback_range(start_f, end_f);
}

#[then(regex = r"^playback runs (?:only )?(?:from )?frames? (\d+) to (?:frame )?(\d+)$")]
fn then_playback_runs_range(world: &mut MenuStudio1World, start_f: i32, end_f: i32) {
    let anim = &world.owner.studio_workspace().animation;
    assert_eq!(anim.playback_start, start_f);
    assert_eq!(anim.playback_end, end_f);
    let played = anim.playback_frames();
    assert_eq!(played.first().copied(), Some(start_f));
    assert_eq!(played.last().copied(), Some(end_f));
}

// --- menu-anim-set-keyframe-at ---

#[given("a picked object")]
fn given_a_picked_object(world: &mut MenuStudio1World) {
    let ws = world.owner.studio_workspace_mut();
    ws.animation.active_object = "surf_picked".into();
    let mut obj = StudioSceneObject::surface("surf_picked", default_bicubic_patch(0.0));
    obj.picked = true;
    ws.display.objects.insert("surf_picked".into(), obj);
}

#[when(regex = r"^I set a keyframe at frame (\d+)$")]
fn when_set_keyframe_at_frame(world: &mut MenuStudio1World, frame: i32) {
    let anim = &mut world.owner.studio_workspace_mut().animation;
    let obj = anim.active_object.clone();
    anim.insert_key(&obj, "TranslateX", frame);
}

#[then(regex = r"^a keyframe exists at frame (\d+)$")]
fn then_keyframe_exists_at_frame(world: &mut MenuStudio1World, frame: i32) {
    let anim = &world.owner.studio_workspace().animation;
    assert!(anim.has_key_at(&anim.active_object, frame));
}

#[when(regex = r#"^I type "(\d+)-(\d+):(\d+)"$"#)]
fn when_type_frame_range_syntax(world: &mut MenuStudio1World, start: i32, end: i32, stride: i32) {
    world
        .owner
        .studio_workspace_mut()
        .animation
        .set_keyframe_range(start, end, stride)
        .expect("valid strided frame range");
}

#[then("keys exist at frames 1, 4, 7 and 10")]
fn then_keys_exist_at_1_4_7_10(world: &mut MenuStudio1World) {
    let anim = &world.owner.studio_workspace().animation;
    let obj = anim.active_object.clone();
    let frames = anim
        .keyframes
        .get(&(obj, "TranslateX".into()))
        .expect("TranslateX keyframes");
    let expected: BTreeSet<i32> = [1, 4, 7, 10].into_iter().collect();
    assert_eq!(frames, &expected);
}
