// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn scene_pick_engine_cv_grow_shrink_and_curve_chain() {
    let mut engine = SurfacingPickEngine::default();
    assert_eq!(engine.visible_bounds(), None);

    let p1 = primitive_plane([1.0, 2.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).unwrap();
    let mut s1 = SurfacingSceneObject::surface("hood_left", p1);
    s1.depth = 50.0;
    s1.shader = Some("CarPaint".into());
    s1.layer = "Body".into();
    let mut s2 = SurfacingSceneObject::typed("hood_right", SurfacingObjectKind::Surface);
    s2.depth = 20.0;
    s2.group = Some("FrontGrp".into());
    s2.layer = "Locked".into();
    let mut ref_obj = SurfacingSceneObject::typed("scan_ref", SurfacingObjectKind::PointCloud);
    ref_obj.depth = 10.0;
    ref_obj.visible = false;
    ref_obj.referenced = true;
    let mut light_obj = SurfacingSceneObject::typed("key_light", SurfacingObjectKind::Light);
    light_obj.depth = 500.0;
    light_obj.referenced = true;

    for obj in [s1, s2, ref_obj, light_obj] {
        engine.add_object(obj);
    }
    engine
        .group_shaders
        .insert("FrontGrp".into(), "CarPaint".into());
    engine
        .selection_sets
        .insert("SetA".into(), vec!["hood_left".into(), "key_light".into()]);

    assert_eq!(
        engine.visible_bounds().unwrap(),
        ([0.0, 0.0, 0.0], [10.0, 10.0, 0.0])
    );
    assert!(engine.any_clipped_beyond(400.0) && !engine.any_clipped_beyond(600.0));

    let mut layers = DisplayLayerManager::new();
    let body_id = layers.create_layer("Body", [0.2, 0.5, 0.8, 1.0]).unwrap();
    let lock_id = layers.create_layer("Locked", [0.5, 0.5, 0.5, 1.0]).unwrap();
    layers.assign_object("hood_left", body_id).unwrap();
    layers.assign_object("hood_right", lock_id).unwrap();
    layers
        .set_pick_state(lock_id, LayerPickState::Inactive)
        .unwrap();

    engine.pick_all_visible(&layers);
    assert!(
        engine.picked_objects.contains("hood_left") && engine.picked_objects.contains("key_light")
    );
    assert!(
        !engine.picked_objects.contains("hood_right")
            && !engine.picked_objects.contains("scan_ref")
    );
    assert!(engine.has_picked_referenced_object());

    engine.pick_by_wildcard("hood*");
    assert_eq!(engine.picked_objects.len(), 2);
    assert!(!engine.has_picked_referenced_object());

    engine.clear_picks();
    engine.pick_by_layer(&layers, "Body");
    assert_eq!(
        engine.picked_objects,
        BTreeSet::from(["hood_left".to_string()])
    );
    engine.clear_picks();
    engine.pick_by_shader("CarPaint");
    assert!(
        engine.picked_objects.contains("hood_left") && engine.picked_objects.contains("hood_right")
    );
    engine.clear_picks();
    engine.pick_selection_set("SetA");
    assert_eq!(
        (
            engine.picked_objects.len(),
            engine.selection_sets_containing("hood_left")
        ),
        (2, vec!["SetA".to_string()])
    );
    engine.pick_visible_frontmost();
    assert_eq!(
        engine.picked_objects,
        BTreeSet::from(["hood_right".to_string()])
    );
    engine.pick_where(|o| o.kind == SurfacingObjectKind::Light);
    assert_eq!(
        engine.picked_objects,
        BTreeSet::from(["key_light".to_string()])
    );
    engine.clear_scene();
    assert!(engine.objects.is_empty() && engine.picked_objects.is_empty());

    let seed = BTreeSet::from([(0usize, 0usize)]);
    assert_eq!(grow_cv_selection(&seed, (4, 4), false).len(), 4);
    let grown_p = grow_cv_selection(&seed, (4, 4), true);
    assert!(grown_p.contains(&(3, 0)) && grown_p.contains(&(3, 1)));
    let block = grow_cv_selection(&BTreeSet::from([(2, 2)]), (5, 5), false);
    assert_eq!(shrink_cv_selection(&block), BTreeSet::from([(2, 2)]));
    assert!(shrink_cv_selection(&seed).is_empty());

    let curves = vec![
        line_curve([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        line_curve([1.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
        line_curve([2.5, 0.0, 0.0], [3.5, 0.0, 0.0]),
    ];
    assert_eq!(
        pick_curve_chain(&curves, 0, 0.0, 0.1),
        BTreeSet::from([0, 1])
    );
    assert_eq!(pick_curve_chain(&curves, 0, 0.5, 0.1), BTreeSet::from([0]));
    assert!(pick_curve_chain(&curves, 9, 0.0, 0.1).is_empty());
}

#[test]
fn animation_and_camera_bookmarks_named_views_turntable_and_errors() {
    assert_eq!(ALL_TRANSFORM_CHANNELS.len(), 9);
    let mut anim = StudioAnimationState {
        active_object: "door".into(),
        current_frame: 10,
        ..Default::default()
    };

    assert!(!anim.move_active_object());
    anim.auto_keyframe = true;
    assert!(!anim.move_active_object_at(12));
    anim.insert_key("door", "TranslateX", 1);
    assert!(anim.is_object_animated("door") && anim.has_key_at("door", 1));
    assert!(anim.move_active_object_at(15) && anim.has_key_at("door", 15));
    assert_eq!(anim.open_editor(), (1, 2));
    assert!(anim.editor_open);

    anim.set_channel_expression("A", "B").unwrap();
    anim.set_channel_expression("B", "C").unwrap();
    assert!(
        anim.set_channel_expression("A", "A").is_err()
            && anim.expression_refused
            && anim.cycle_report.is_some()
    );
    assert!(anim.set_channel_expression("C", "A").is_err());
    anim.set_channel_expression("D", "B").unwrap();
    assert!(!anim.expression_refused && anim.cycle_report.is_none());

    assert!(anim.attach_motion_path().is_err() && anim.eval_motion_path_at_frame(5).is_err());
    anim.motion_path_curve = Some(line_curve([0.0; 3], [10.0, 0.0, 0.0]));
    anim.attach_motion_path().unwrap();
    anim.motion_path_start_frame = 10;
    anim.motion_path_end_frame = 10;
    assert!(anim.eval_motion_path_at_frame(10).is_err());
    anim.motion_path_end_frame = 20;
    assert_eq!(anim.eval_motion_path_at_frame(15).unwrap(), [5.0, 0.0, 0.0]);
    assert_eq!(anim.eval_motion_path_at_frame(0).unwrap(), [0.0; 3]);
    assert_eq!(
        anim.eval_motion_path_at_frame(99).unwrap(),
        [10.0, 0.0, 0.0]
    );

    anim.use_parameter_control = true;
    anim.enabled_channels.insert("RotateZ".into());
    anim.current_frame = 25;
    anim.set_keyframe_current();
    assert!(anim.keyframes[&("door".into(), "RotateZ".into())].contains(&25));
    anim.use_parameter_control = false;
    anim.current_frame = 30;
    anim.set_keyframe_current();
    assert_eq!(anim.active_object_channel_summary().0, 9);

    anim.group_children = vec!["handle".into(), "mirror".into()];
    anim.current_frame = 40;
    anim.set_keyframe_hierarchy_below();
    assert!(anim.has_key_at("handle", 40) && anim.has_key_at("mirror", 40));

    anim.set_playback_range(5, 8);
    assert_eq!(anim.playback_frames(), vec![5, 6, 7, 8]);
    anim.set_playback_range(10, 5);
    assert!(anim.playback_frames().is_empty());
    assert!(anim.set_keyframe_range(0, 10, 0).is_err());
    anim.set_keyframe_range(0, 10, 5).unwrap();
    assert!(anim.keyframes[&("door".into(), "TranslateX".into())].contains(&5));

    assert!(matches!(
        CameraBookmark::new("  ", [1.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0], 45.0),
        Err(StudioError::EmptyName { .. })
    ));
    assert!(matches!(
        CameraBookmark::new("N", [f64::NAN, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0], 45.0),
        Err(StudioError::InvalidParameter { name: "eye", .. })
    ));
    assert!(matches!(
        CameraBookmark::new("S", [1.0; 3], [1.0; 3], [0.0, 0.0, 1.0], 45.0),
        Err(StudioError::InvalidCamera { .. })
    ));
    assert!(matches!(
        CameraBookmark::new("U", [1.0, 0.0, 0.0], [0.0; 3], [0.0; 3], 45.0),
        Err(StudioError::InvalidCamera { .. })
    ));
    assert!(matches!(
        CameraBookmark::new("F", [1.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 1.0], 180.0),
        Err(StudioError::InvalidCamera { .. })
    ));

    let cam_a = CameraBookmark::with_projection(
        "A",
        [0.0, -10.0, 0.0],
        [0.0; 3],
        [0.0, 0.0, 1.0],
        30.0,
        ORTHOGRAPHIC_PROJECTION,
    )
    .unwrap();
    let cam_b = CameraBookmark::with_projection(
        "B",
        [10.0, 0.0, 0.0],
        [0.0; 3],
        [0.0, 0.0, -1.0],
        60.0,
        PERSPECTIVE_PROJECTION,
    )
    .unwrap();
    let mut mgr = BookmarkManager::new();
    assert!(mgr.is_empty());
    mgr.save(cam_a.clone()).unwrap();
    mgr.save(cam_b).unwrap();
    assert!(!mgr.is_empty() && mgr.len() == 2);

    let mid = mgr.interpolate("A", "B", 0.5).unwrap();
    assert_eq!((mid.up, mid.projection), (cam_a.up, PERSPECTIVE_PROJECTION));
    assert_eq!(
        mgr.interpolate("A", "B", 0.25).unwrap().projection,
        ORTHOGRAPHIC_PROJECTION
    );
    assert!(
        mgr.interpolate("Missing", "B", 0.5).is_err()
            && mgr.interpolate("A", "Missing", 0.5).is_err()
            && mgr.interpolate("A", "B", -0.1).is_err()
    );

    let mut views = NamedViews::default();
    mgr.sync_to_named_views(&mut views).unwrap();
    assert_eq!(
        BookmarkManager::from_named_views(&views).unwrap().names(),
        vec!["A", "B"]
    );
    assert!(
        interpolate_named_views(&views, "Missing", "B", 0.5).is_err()
            && interpolate_named_views(&views, "A", "Missing", 0.5).is_err()
    );
    assert_eq!(
        interpolate_named_views(&views, "A", "B", 0.5)
            .unwrap()
            .projection,
        PERSPECTIVE_PROJECTION
    );

    let bad_nv = NamedViewCamera {
        eye: [0.0; 3],
        target: [0.0; 3],
        up: [0.0, 0.0, 1.0],
        fov: 0.5,
        projection: PERSPECTIVE_PROJECTION,
    };
    assert!(CameraBookmark::from_named_view("Bad", bad_nv).is_err());
    assert!(TurntableAnimationSpec::new([0.0; 3], [0.0; 3], 2.0, 30.0, 1.0).is_err());
    assert!(TurntableAnimationSpec::new([0.0; 3], [0.0, 0.0, 1.0], 0.0, 30.0, 1.0).is_err());
    assert!(TurntableAnimationSpec::new([0.0; 3], [0.0, 0.0, 1.0], 2.0, 0.0, 1.0).is_err());
    assert!(TurntableAnimationSpec::new([0.0; 3], [0.0, 0.0, 1.0], 2.0, 30.0, f64::NAN).is_err());

    let mut spec = TurntableAnimationSpec::new([0.0; 3], [0.0, 0.0, 1.0], 0.01, 1.0, -1.0).unwrap();
    assert_eq!(spec.total_frames(), 1);
    assert!(
        spec.sample_turntable_frame([f64::INFINITY, 0.0, 0.0], 0)
            .is_err()
            && spec.sample_named_view_frame(bad_nv, 0).is_err()
    );
    let valid_nv = cam_a.to_named_view().unwrap();
    assert!(
        vec3::dist(
            spec.sample_named_view_frame(valid_nv, 1).unwrap().eye,
            valid_nv.eye
        ) < 1e-9
    );
    spec.axis = [0.0; 3];
    assert!(spec.sample_turntable_frame([1.0, 0.0, 0.0], 0).is_err());

    for e in [
        StudioError::EmptyName { kind: "k" },
        StudioError::DuplicateLayerName { name: "n".into() },
        StudioError::LayerNotFound { id: 7 },
        StudioError::CannotDeleteDefaultLayer,
        StudioError::InvalidColor { rgba: "x".into() },
        StudioError::BookmarkNotFound { name: "b".into() },
        StudioError::InvalidCamera { reason: "r".into() },
        StudioError::InvalidParameter {
            name: "p",
            detail: "d".into(),
        },
        StudioError::Serialization { detail: "s".into() },
    ] {
        assert!(!e.to_string().is_empty());
    }
}
