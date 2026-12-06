// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn visualization_lighting_shaders_ao_camera_env_and_vr() {
    let mut viz = StudioVisualizationState::default();
    let mut shell = StudioShellState::default();

    viz.ao_stale = true;
    viz.compute_ambient_occlusion().unwrap();
    assert!(!viz.ao_stale && viz.ao_open_luminance > viz.ao_creases_luminance);

    for bad in [0.0, -24.0, f64::NAN] {
        assert!(viz.set_camera_focal_length_mm(bad).is_err());
    }
    viz.set_camera_focal_length_mm(50.0).unwrap();
    let expected_aov = (2.0 * (18.0_f64 / 50.0).atan()).to_degrees();
    assert!((viz.camera_horizontal_aov_deg - expected_aov).abs() < 1e-9);

    assert!(!viz.delete_active_environment(&mut shell));
    let showroom = EnvironmentLightRig::new("Showroom", 1.4, 30.0, [1.0, -1.0, 2.0], 0.4).unwrap();
    viz.set_environment(showroom.clone(), &mut shell);
    assert_eq!(
        (
            viz.active_environment.as_str(),
            shell.light_rig.name.as_str()
        ),
        ("Showroom", "Showroom")
    );
    assert!(viz.delete_active_environment(&mut shell));
    assert_eq!(
        (
            viz.active_environment.as_str(),
            shell.light_rig.name.as_str()
        ),
        ("Default", "Studio Softbox")
    );

    viz.light_source_mode = "Selected Lights".into();
    viz.enable_hardware_shade();
    assert!(viz.hardware_shade_on && viz.using_default_head_light);

    viz.toggle_hidden_line();
    assert!(viz.hidden_line_on && !viz.hidden_line_occluded_edges_drawn);
    viz.toggle_hidden_line();
    assert!(!viz.hidden_line_on && viz.hidden_line_occluded_edges_drawn);

    assert!(!viz.activate_vr() && viz.prompt_message.as_deref().unwrap().contains("VR"));
    viz.vr_headset_connected = true;
    assert!(viz.activate_vr() && viz.vr_active);

    viz.lights = vec![
        StudioSceneLight {
            kind: StudioLightKind::Spot,
            intensity: 1.0,
            selected: true,
        },
        StudioSceneLight {
            kind: StudioLightKind::Spot,
            intensity: 2.5,
            selected: true,
        },
    ];
    viz.open_light_editor();
    assert!(
        viz.light_editor_visible_fields
            .contains(&"Cone Angle".to_string())
    );
    assert_eq!(
        viz.light_editor_mixed_fields
            .get("Intensity")
            .map(String::as_str),
        Some("—")
    );
    viz.set_selected_lights_intensity(3.0);
    assert!((viz.shading_brightness_after - 6.0).abs() < 1e-9);
    viz.open_light_editor();
    assert!(viz.light_editor_mixed_fields.is_empty());

    viz.create_directional_light(2.0);
    assert!(!viz.using_default_head_light && (viz.shading_brightness_after - 8.0).abs() < 1e-9);
    viz.open_light_editor();
    assert!(
        !viz.light_editor_visible_fields
            .contains(&"Cone Angle".to_string())
    );
    viz.enable_hardware_shade();
    assert!(!viz.using_default_head_light);
    viz.delete_all_lights();
    assert!(viz.lights.is_empty() && viz.using_default_head_light);

    assert_eq!(
        StudioSceneShader::from_preset("D", StudioMaterialPreset::Glass).shading_model,
        StudioShadingModel::Phong
    );
    viz.apply_preset_shader(
        "PaintA",
        StudioMaterialPreset::GlossyCarPaint,
        &["s1".into()],
    );
    viz.apply_preset_shader(
        "PaintB",
        StudioMaterialPreset::Chrome,
        &["s2".into(), "s3".into()],
    );
    viz.reject_curve_shader_assignment();
    assert!(viz.prompt_message.as_deref().unwrap().contains("Curves"));

    let orig_albedo = viz.shaders["PaintB"].props.albedo;
    viz.color_editor_original = Some(orig_albedo);
    viz.set_active_shader_color([0.9, 0.1, 0.2]);
    assert_eq!(viz.shaders["PaintB"].props.albedo, [0.9, 0.1, 0.2]);
    viz.cancel_color_editor();
    assert_eq!(viz.shaders["PaintB"].props.albedo, orig_albedo);

    viz.set_active_shading_model(StudioShadingModel::Lambert);
    assert_eq!(viz.shader_editor_visible_fields.len(), 2);
    viz.set_active_shading_model(StudioShadingModel::Phong);
    assert_eq!(viz.shader_editor_visible_fields.len(), 4);

    assert_eq!(viz.open_shader_lister().len(), 2);
    assert!(
        viz.merge_shaders("PaintA", "Missing").is_err()
            && viz.merge_shaders("Missing", "PaintB").is_err()
    );
    viz.apply_preset_shader("PaintC", StudioMaterialPreset::Clay, &["s4".into()]);
    viz.merge_shaders("PaintA", "PaintC").unwrap();
    assert!(
        viz.shaders["PaintA"].assigned_surfaces.contains("s4")
            && !viz.shaders.contains_key("PaintC")
    );

    viz.active_shader = Some("PaintA".into());
    viz.set_active_texture_repeat(3.2, Some(2.0));
    assert_eq!(
        (viz.texture_tiles_u, viz.shaders["PaintA"].repeat_v),
        (3, 2.0)
    );
    viz.set_active_texture_repeat(0.2, None);
    assert_eq!(
        (viz.texture_tiles_u, viz.shaders["PaintA"].repeat_v),
        (1, 2.0)
    );
}

#[test]
fn stage_workspace_pdm_vault_and_external_bridges() {
    let mut stage = StageWorkspaceState::default();
    let blob = StageWorkspaceState::build_blob(
        vec!["hood".into()],
        &DisplayLayerManager::new(),
        &BookmarkManager::new(),
        1,
    )
    .unwrap();
    assert_eq!(blob.version, 1);

    assert_eq!(
        (stage.request_file_new(), stage.request_file_open()),
        (Ok(true), Ok(()))
    );
    assert_eq!(stage.open_file_new_options().len(), 3);

    stage.stages[0].dirty = true;
    assert_eq!(
        stage.request_file_new(),
        Err(StagePromptKind::SaveDiscardCancel)
    );
    assert_eq!(
        stage.request_file_open(),
        Err(StagePromptKind::SaveBeforeOpen)
    );
    assert_eq!(
        stage.save_stage_set_as("car.obkstages"),
        Err(StagePromptKind::SaveUntitledStage)
    );

    stage.save_as("hood_01.wire", blob.clone(), false).unwrap();
    assert!(!stage.stages[0].dirty);
    assert_eq!(
        stage.save_as("hood_01.wire", blob.clone(), false),
        Err(StagePromptKind::ConfirmOverwrite)
    );
    stage.save_as("hood_01.wire", blob.clone(), true).unwrap();

    assert_eq!(stage.next_increment_name("hood_01.wire"), "hood_02.wire");
    stage
        .saved_blobs
        .insert("hood_02.wire".into(), blob.clone());
    assert_eq!(stage.next_increment_name("hood_01.wire"), "hood_03.wire");
    assert_eq!(stage.next_increment_name("fender"), "fender02.wire");

    assert_eq!(stage.add_stage_tab_keep_existing(), 1);
    stage.save_as("hood_03.wire", blob, false).unwrap();
    stage.save_stage_set_as("car.obkstages").unwrap();

    stage.stage_sets.insert(
        "partial.obkstages".into(),
        StageSetManifest {
            members: vec!["hood_01.wire".into(), "missing_door.wire".into()],
        },
    );
    assert!(stage.open_stage_set("nonexistent.obkstages").is_err());
    assert_eq!(stage.open_stage_set("partial.obkstages").unwrap(), 1);
    assert_eq!(stage.missing_stage_members, vec!["missing_door.wire"]);

    let mut pdm = PdmVaultSession::default();
    assert!(pdm.login().is_err() && pdm.go_to_vault().is_err());
    assert!(pdm.open_with_checkout("hood.wire", "alice").is_err() && pdm.check_in().is_err());

    pdm.client_installed = true;
    pdm.login().unwrap();
    assert_eq!(pdm.go_to_vault().unwrap(), "/");
    pdm.active_doc_vault_folder = "/Vehicles/CarA".into();
    assert_eq!(pdm.go_to_vault().unwrap(), "/Vehicles/CarA");

    pdm.select_auth_mode("Enterprise SSO");
    assert!(!pdm.username_enabled && !pdm.password_enabled);
    pdm.select_auth_mode("Vault Account");
    assert!(pdm.username_enabled && pdm.password_enabled);

    assert!(pdm.open_with_checkout("hood.wire", "alice").unwrap());
    assert!(!pdm.open_with_checkout("hood.wire", "bob").unwrap());
    assert!(pdm.opened_read_only && pdm.displayed_lock_owner.as_deref() == Some("alice"));

    pdm.local_edits_present = true;
    pdm.server_drop_on_checkin = true;
    assert!(pdm.check_in().is_err() && pdm.checked_out_file.is_some() && pdm.local_edits_present);
    pdm.server_drop_on_checkin = false;
    assert_eq!(pdm.check_in().unwrap(), 2);
    assert!(pdm.checked_out_file.is_none());

    pdm.checked_out_file = Some("hood.wire".into());
    pdm.local_edits_present = true;
    assert!(pdm.undo_checkout(false).is_err() && pdm.confirm_discard_prompt);
    pdm.undo_checkout(true).unwrap();
    assert!(
        !pdm.local_edits_present && !pdm.confirm_discard_prompt && pdm.local_snapshot_version == 2
    );

    pdm.logout();
    assert!(!pdm.logged_in);
    pdm.login_with_auto_next_session();
    assert!(
        pdm.logged_in
            && pdm.keychain_has_credentials
            && pdm.profile_file_contents.contains("token_ref")
    );
    pdm.clear_saved_credentials();
    assert!(!pdm.keychain_has_credentials);

    let mut bridge = StudioBridgeSession::default();
    assert_eq!(bridge.open_print_dialog(), "File");
    bridge.printer_configured = true;
    assert_eq!(bridge.open_print_dialog(), "Printer");
    assert!(bridge.print_with_preview(false).is_err());
    bridge.print_with_preview(true).unwrap();
    assert!(bridge.print_preview_shown && bridge.print_confirmed_sent);

    assert!(bridge.send_to_animation_app(vec![]).is_err() && bridge.bridge_error_notice.is_some());
    bridge.animation_app_installed = true;
    assert_eq!(
        bridge
            .send_to_animation_app(vec![("s1".into(), "L1".into(), "Paint".into())])
            .unwrap(),
        1
    );
    assert!(bridge.bridge_error_notice.is_none());

    assert!(bridge.send_to_visualization_app(&["V1".into()]).is_err());
    bridge.viz_app_installed = true;
    bridge.send_to_visualization_app(&["V1".into()]).unwrap();
    assert!(bridge.viz_scene_opened && bridge.viz_transferred_variants == vec!["V1"]);

    assert!(bridge.create_shared_view().is_err());
    bridge.share_connector_configured = true;
    assert_eq!(bridge.create_shared_view().unwrap(), None);
    bridge.signed_in_account = true;
    assert!(bridge.create_shared_view().unwrap().is_some());

    assert!(bridge.show_image().is_err());
    bridge.image_path = Some("render.png".into());
    bridge.show_image().unwrap();
    assert!(bridge.image_viewer_open && !bridge.image_checkerboard_visible);
    bridge.image_has_alpha = true;
    bridge.show_image().unwrap();
    assert!(bridge.image_checkerboard_visible);
}
