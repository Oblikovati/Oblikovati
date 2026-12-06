// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn scene_ops_clipboard_duplicate_hierarchy_delete_and_references() {
    let mut scene = StudioSceneState {
        current_frame: 5,
        max_auto_checkpoints: 2,
        ..Default::default()
    };
    assert!(
        !scene.can_copy() && scene.copy_selection() == 0 && scene.request_delete_active().is_err()
    );

    let mut s1 = StudioSurfaceRecord::new(unit_patch());
    s1.is_instance = true;
    s1.master_id = Some("master".into());
    s1.history_inputs.push("crv_1".into());
    scene.surfaces.insert("s1".into(), s1);
    scene
        .surfaces
        .insert("s2".into(), StudioSurfaceRecord::new(unit_patch()));
    scene.curves.insert(
        "crv_1".into(),
        StudioCurveRecord {
            curve: unit_curve(),
            is_cos: false,
            unused: false,
        },
    );

    scene.selection = vec!["s1".into()];
    assert!(scene.can_copy() && scene.copy_selection() == 1);
    assert_eq!(scene.paste_clipboard(), vec!["s1#2".to_string()]);
    assert_eq!(scene.paste_clipboard(), vec!["s1#3".to_string()]);
    scene.clipboard.push(StudioClipboardItem::Curve {
        name: "crv_1".into(),
        curve: StudioCurveRecord {
            curve: unit_curve(),
            is_cos: true,
            unused: true,
        },
    });
    assert!(scene.paste_clipboard().contains(&"crv_1#2".to_string()));
    assert!(scene.paste_clipboard().contains(&"crv_1#3".to_string()));

    scene.create_selection_set("Hero").unwrap();
    assert!(matches!(
        scene.create_selection_set("Hero"),
        Err(StudioError::DuplicateLayerName { .. })
    ));
    assert!(
        scene.prompt_message.is_some() && scene.duplicate_mirror_xz("missing", "m", true).is_err()
    );
    scene.duplicate_mirror_xz("s1", "s1_mir", true).unwrap();
    assert!(
        (scene.surfaces["s1"].patch.eval(0.5, 1.0)[1]
            + scene.surfaces["s1_mir"].patch.eval(0.5, 1.0)[1])
            .abs()
            < 1e-6
    );

    assert!(
        scene
            .duplicate_object_cumulative("missing", 2, [10.0, 0.0, 0.0])
            .is_err()
    );
    let copies = scene
        .duplicate_object_cumulative("s1", 2, [10.0, 20.0, 0.0])
        .unwrap();
    assert_eq!(
        (copies, scene.surfaces["s1_copy_2"].transform_mm),
        (
            vec!["s1_copy_1".to_string(), "s1_copy_2".to_string()],
            [20.0, 40.0, 0.0]
        )
    );
    assert!((scene.surfaces["s1_copy_2"].patch.eval(0.0, 0.0)[0] - 2.0).abs() < 1e-9);

    scene.selection = vec!["s1".into(), "s2".into()];
    assert_eq!(scene.expand_selected_instances(), 1);
    assert!(!scene.surfaces["s1"].is_instance && scene.surfaces["s1"].master_id.is_none());

    scene.group_selection("BodyGrp");
    scene.groups.get_mut("BodyGrp").unwrap().transform_mm = [30.0, 0.0, 0.0];
    assert!(scene.ungroup("BodyGrp", true) && !scene.ungroup("BodyGrp", false));
    assert_eq!(scene.surfaces["s1"].transform_mm[0], 30.0);
    scene.selection = vec!["s2".into()];
    scene.group_selection("NoBakeGrp");
    scene.groups.get_mut("NoBakeGrp").unwrap().transform_mm = [50.0, 0.0, 0.0];
    assert!(scene.ungroup("NoBakeGrp", false) && scene.surfaces["s2"].transform_mm[0] == 30.0);

    scene.groups.insert(
        "OuterEmpty".into(),
        StudioGroupNode {
            children: vec![],
            child_groups: vec!["InnerEmpty".into()],
            transform_mm: [0.0; 3],
        },
    );
    scene
        .groups
        .insert("InnerEmpty".into(), StudioGroupNode::default());
    scene.groups.insert(
        "NonEmpty".into(),
        StudioGroupNode {
            children: vec!["s1".into()],
            child_groups: vec![],
            transform_mm: [0.0; 3],
        },
    );
    assert_eq!(scene.prune_empty_groups(), 2);
    assert!(scene.groups.contains_key("NonEmpty"));

    assert!(
        !scene.delete_curve_breaking_history("no_such_curve")
            && scene.delete_curve_breaking_history("crv_1")
    );
    assert!(scene.surfaces["s1"].history_broken && !scene.surfaces["s2"].history_broken);
    scene.selection = vec!["s1#2".into()];
    assert_eq!(scene.cut_selection().len(), 1);
    assert!(!scene.surfaces.contains_key("s1#2"));

    let mut layers = DisplayLayerManager::new();
    layers.assign_object("s1#3", DEFAULT_LAYER_ID).unwrap();
    scene.selection = vec!["s1#3".into(), "crv_1#2".into()];
    assert!(scene.confirm_delete_active(&mut layers).is_err());
    assert_eq!(scene.request_delete_active().unwrap(), "Delete active?");
    assert_eq!(scene.confirm_delete_active(&mut layers).unwrap(), 2);
    assert!(layers.layer_of_object("s1#3").is_none());

    let ch_tx = StudioAnimChannel {
        object: "hood".into(),
        axis: "translateX".into(),
        keys: vec![(0, 0.0), (10, 100.0)],
        overshoots: false,
    };
    let ch_ty = StudioAnimChannel {
        object: "hood".into(),
        axis: "translateY".into(),
        keys: vec![(0, 5.0), (10, 5.0)],
        overshoots: false,
    };
    let ch_rz = StudioAnimChannel {
        object: "hood".into(),
        axis: "rotateZ".into(),
        keys: vec![(0, 1.0), (10, 1.0)],
        overshoots: true,
    };
    assert!(
        (ch_tx.eval_at(5) - 50.0).abs() < 1e-9
            && (ch_tx.eval_at(0) - 0.0).abs() < 1e-9
            && (ch_tx.eval_at(20) - 100.0).abs() < 1e-9
    );
    assert!(ch_ty.is_static() && !ch_rz.is_static());
    assert!(
        StudioAnimChannel {
            object: "x".into(),
            axis: "a".into(),
            keys: vec![],
            overshoots: false
        }
        .is_static()
    );
    scene.anim_channels = vec![ch_tx, ch_ty, ch_rz];
    scene.delete_animation_channels("hood", Some("translate"));
    assert!((scene.anim_object_x - 50.0).abs() < 1e-9 && scene.anim_channels.len() == 1);
    scene.delete_animation_channels("hood", None);
    assert!(scene.anim_channels.is_empty());

    for (k, path, bytes, assigned) in [
        (
            "sh_keep",
            "/old/dir/tex.png",
            vec![1u8],
            vec!["s1".into(), "s_other".into()],
        ),
        ("sh_drop", "/old/dir/tex.png", vec![2u8], vec!["s2".into()]),
        ("sh_raw1", "/old/raw", vec![3u8], vec![]),
        ("sh_raw2", "/old/raw", vec![4u8], vec![]),
    ] {
        scene.shaders.insert(
            k.into(),
            StudioShaderAsset {
                texture_path: Some(path.into()),
                embedded_bytes: Some(bytes),
                assigned_surfaces: assigned,
            },
        );
    }
    assert_eq!(scene.extract_image_references(), 4);
    assert!(
        scene.exported_files.contains_key("tex_2.png")
            && scene.exported_files.contains_key("raw_2")
    );
    assert_eq!(scene.list_image_references().len(), 4);
    assert_eq!(scene.replace_image_reference_prefix("/old/", "/new/"), 4);

    scene.projections = vec![
        StudioProjectiveTexture {
            surface: "s1".into(),
            parent_shader: "sh_keep".into(),
        },
        StudioProjectiveTexture {
            surface: "s2".into(),
            parent_shader: "sh_drop".into(),
        },
    ];
    scene.delete_projective_textures(true, false);
    assert!(scene.shaders.contains_key("sh_keep") && !scene.shaders.contains_key("sh_drop"));
    scene.projections.push(StudioProjectiveTexture {
        surface: "s_other".into(),
        parent_shader: "sh_keep".into(),
    });
    scene.delete_projective_textures(true, true);
    assert!(!scene.shaders.contains_key("sh_keep"));

    scene.undo_entries = vec![1, 2, 3, 4, 5];
    scene.set_undo_depth(3);
    assert_eq!(scene.undo_entries, vec![3, 4, 5]);
    scene.set_undo_depth(10);
    assert_eq!(scene.undo_entries, vec![3, 4, 5]);

    scene.last_command = Some("Extend".into());
    scene.selection = vec!["s1".into()];
    assert_eq!(scene.reinvoke_last().as_deref(), Some("Extend"));
    assert_eq!(scene.reinvoked_selection, vec!["s1".to_string()]);

    scene.checkpoints.push(StudioCheckpoint {
        name: "Milestone1".into(),
        is_user_named: true,
        surfaces: BTreeMap::new(),
    });
    for n in ["auto1", "auto2", "auto3"] {
        scene.write_auto_checkpoint(n);
    }
    let names: Vec<&str> = scene.checkpoints.iter().map(|c| c.name.as_str()).collect();
    assert_eq!(names, vec!["Milestone1", "auto2", "auto3"]);

    assert!(scene.add_reference("A", "A").is_err());
    scene.add_reference("A", "B").unwrap();
    scene.add_reference("B", "C").unwrap();
    assert!(scene.would_create_reference_cycle("C", "A") && scene.add_reference("C", "A").is_err());
    assert!(scene.warning_message.is_some() && !scene.would_create_reference_cycle("A", "D"));
}

#[test]
fn layer_workspace_ops_folders_undo_merge_palette_and_filters() {
    let mut layers = DisplayLayerManager::new();
    let mut ws = LayerWorkspaceState::default();

    let l1 = ws.create_auto_layer(&mut layers).unwrap();
    assert_eq!(
        (
            layers.layer(l1).unwrap().name.as_str(),
            layers.active_layer_id()
        ),
        ("L1", l1)
    );
    assert_eq!(ws.ensure_layer(&mut layers, "L1").unwrap(), l1);

    let l_from = ws
        .create_layer_from_objects(&mut layers, "Hood", &["s1".into(), "s2".into()])
        .unwrap();
    assert_eq!(layers.active_layer_id(), l_from);

    assert!(!ws.undo_assign(&mut layers).unwrap());
    let l_dst = ws.ensure_layer(&mut layers, "Fender").unwrap();
    ws.assign_objects_with_undo(&mut layers, &["s1".into()], l_dst)
        .unwrap();
    assert_eq!(layers.layer_of_object("s1").unwrap().id, l_dst);
    assert!(ws.undo_assign(&mut layers).unwrap());
    assert_eq!(layers.layer_of_object("s1").unwrap().id, l_from);

    let l_temp = ws.ensure_layer(&mut layers, "Temp").unwrap();
    layers.assign_object("s_tmp", l_temp).unwrap();
    ws.assign_objects_with_undo(&mut layers, &["s_tmp".into()], l_dst)
        .unwrap();
    layers.delete_layer(l_temp).unwrap();
    assert!(ws.undo_assign(&mut layers).unwrap());
    assert_eq!(
        layers.layer_of_object("s_tmp").unwrap().id,
        DEFAULT_LAYER_ID
    );

    let (dup2, idx2, members) = ws.duplicate_layer_plan(&mut layers, l_from).unwrap();
    assert_eq!((idx2, members.len()), (2, 2));
    layers.assign_object("s_dup", dup2).unwrap();
    let (dup3, idx3, _) = ws.duplicate_layer_plan(&mut layers, l_from).unwrap();
    assert_eq!(idx3, 3);
    assert!(ws.duplicate_layer_plan(&mut layers, 9999).is_err());
    assert_eq!(
        LayerWorkspaceState::resolve_import_layer_name(&layers, "Fresh"),
        "Fresh"
    );
    assert_eq!(
        LayerWorkspaceState::resolve_import_layer_name(&layers, "Hood"),
        "Hood#4"
    );
    assert_eq!(ws.merge_duplicate_layers(&mut layers).unwrap(), 2);
    assert!(layers.layer(dup2).is_none() && layers.layer(dup3).is_none());
    assert_eq!(layers.layer_of_object("s_dup").unwrap().id, l_from);

    ws.select_numbered_range(&mut layers, 5, 2).unwrap();
    assert_eq!(ws.selected_layer_ids.len(), 4);
    ws.set_selected_pick_state(&mut layers, LayerPickState::Reference)
        .unwrap();
    assert!(
        ws.selected_layer_ids
            .iter()
            .all(|&id| layers.layer(id).unwrap().pick_state == LayerPickState::Reference)
    );

    ws.select_layers_of_objects(&layers, &BTreeSet::from(["s1".to_string()]));
    assert_eq!(ws.selected_layer_ids, BTreeSet::from([l_from]));
    ws.individually_hidden.insert("s2".into());
    assert!(ws.is_object_drawn(&layers, "s1") && ws.is_object_pickable(&layers, "s1"));
    assert!(!ws.is_object_drawn(&layers, "s2") && !ws.is_object_pickable(&layers, "s2"));
    let pickable = ws.pickable_objects_in_selected_layers(&layers);
    assert!(pickable.contains("s1") && !pickable.contains("s2"));

    ws.set_explicit_color(&mut layers, l_from, [0.9, 0.1, 0.1, 1.0])
        .unwrap();
    assert!(ws.assign_random_colors(&mut layers).unwrap() >= 1);
    assert_eq!(ws.assign_random_colors(&mut layers).unwrap(), 0);

    ws.hide_unused_layers = true;
    assert!(
        ws.is_layer_visible_in_bar(&layers, DEFAULT_LAYER_ID)
            && ws.is_layer_visible_in_bar(&layers, l_from)
    );
    assert!(
        !ws.is_layer_visible_in_bar(&layers, l_dst) && !ws.is_layer_visible_in_bar(&layers, 9999)
    );

    ws.create_folder("EmptyFolder", None, BTreeSet::new());
    let l_sub = ws
        .create_layer_from_objects(&mut layers, "SubL", &["sub_obj".into()])
        .unwrap();
    ws.create_folder("RootF", None, BTreeSet::from([l_from]));
    ws.create_folder("ChildF", Some("RootF".into()), BTreeSet::from([l_sub]));
    let (removed_layers, removed_folders) = ws.delete_unused(&mut layers).unwrap();
    assert!(removed_layers >= 1 && removed_folders == 1);

    let del_objs = ws.delete_folder_with_contents(&mut layers, "RootF");
    assert!(del_objs.contains(&"sub_obj".to_string()));
    assert!(!ws.folders.contains_key("RootF") && !ws.folders.contains_key("ChildF"));

    let l_del = ws
        .create_layer_from_objects(&mut layers, "ToDel", &["x1".into()])
        .unwrap();
    assert_eq!(
        ws.delete_layer_with_contents(&mut layers, l_del).unwrap(),
        vec!["x1".to_string()]
    );
    assert!(layers.layer_of_object("x1").is_none());
    assert!(matches!(
        ws.delete_layer_with_contents(&mut layers, DEFAULT_LAYER_ID),
        Err(StudioError::CannotDeleteDefaultLayer)
    ));
}
