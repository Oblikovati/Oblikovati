// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for Studio layer workspace, scene workspace, export, stage sets, PDM, and bridges.

use super::layer_ops::LayerWorkspaceState;
use super::scene_export::{
    RapidPrototypeExportResult, export_curve_to_svg_beziers, export_mesh_rapid_prototype,
    export_mesh_slc, export_subd_cage_usda, import_subd_cage_usda, patch_unit_normal,
    sample_point_cloud,
};
use super::scene_types::{
    StudioAnimChannel, StudioProjectiveTexture, StudioSceneState, StudioShaderAsset,
    StudioSurfaceRecord,
};
use super::stage_workspace::{
    PdmVaultSession, StagePromptKind, StageSetManifest, StageWorkspaceState, StudioBridgeSession,
};
use super::{DEFAULT_LAYER_ID, DisplayLayerManager, LayerPickState};
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::mesh::TriangleMesh;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::surfacing::subd::{SubdCage, canonical_edge};
use std::collections::BTreeSet;

fn sample_patch(y: f64) -> NurbsSurfacePatch {
    let mut grid = Vec::with_capacity(4);
    for iu in 0..4 {
        let mut row = Vec::with_capacity(4);
        for iv in 0..4 {
            row.push([iu as f64, y, -(iv as f64)]);
        }
        grid.push(row);
    }
    NurbsSurfacePatch::new(
        3,
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        grid,
        None,
    )
    .expect("valid patch")
}

#[test]
fn layer_workspace_merge_undo_assign_and_colors() {
    let mut layers = DisplayLayerManager::new();
    let mut ws = LayerWorkspaceState::default();
    let a = ws.ensure_layer(&mut layers, "A").unwrap();
    let b = ws.ensure_layer(&mut layers, "B").unwrap();
    layers.assign_object("s1", a).unwrap();
    ws.assign_objects_with_undo(&mut layers, &["s1".to_string()], b)
        .unwrap();
    assert_eq!(layers.layer_of_object("s1").unwrap().id, b);
    layers.delete_layer(a).unwrap();
    assert!(ws.undo_assign(&mut layers).unwrap());
    assert_eq!(layers.layer_of_object("s1").unwrap().id, DEFAULT_LAYER_ID);

    let dup2 = ws.ensure_layer(&mut layers, "body#2").unwrap();
    let dup3 = ws.ensure_layer(&mut layers, "body#3").unwrap();
    layers.assign_object("p2", dup2).unwrap();
    layers.assign_object("p3", dup3).unwrap();
    assert_eq!(ws.merge_duplicate_layers(&mut layers).unwrap(), 2);
    let body = layers.layer_by_name("body").expect("merged body layer");
    assert!(body.members.contains("p2") && body.members.contains("p3"));
    let body_id = body.id;

    ws.set_explicit_color(&mut layers, b, [1.0, 0.0, 0.0, 1.0])
        .unwrap();
    let colored = ws.assign_random_colors(&mut layers).unwrap();
    assert!(colored >= 1);
    assert_eq!(layers.layer(b).unwrap().color_rgba, [1.0, 0.0, 0.0, 1.0]);

    ws.selected_layer_ids = BTreeSet::from([body_id]);
    ws.set_selected_pick_state(&mut layers, LayerPickState::Reference)
        .unwrap();
    assert!(ws.is_object_drawn(&layers, "p2"));
    assert!(!ws.is_object_pickable(&layers, "p2"));
}

#[test]
fn scene_workspace_clipboard_mirror_group_and_references() {
    let mut scene = StudioSceneState::default();
    scene
        .surfaces
        .insert("s1".into(), StudioSurfaceRecord::new(sample_patch(2.0)));
    scene.selection = vec!["s1".into()];
    assert!(scene.can_copy());
    assert_eq!(scene.copy_selection(), 1);
    let pasted = scene.paste_clipboard();
    assert_eq!(pasted, vec!["s1#2".to_string()]);

    scene
        .duplicate_mirror_xz("s1", "s1_mir", true)
        .expect("mirror");
    let n = patch_unit_normal(&scene.surfaces["s1_mir"].patch, 0.5, 0.5);
    assert!(n[1] < -0.9);

    scene.selection = vec!["s1".into()];
    scene.group_selection("g1");
    scene.groups.get_mut("g1").unwrap().transform_mm = [10.0, 0.0, 0.0];
    assert!(scene.ungroup("g1", true));
    assert!((scene.surfaces["s1"].transform_mm[0] - 10.0).abs() < 1e-6);

    scene.add_reference("a.wire", "b.wire").unwrap();
    assert!(scene.add_reference("b.wire", "a.wire").is_err());

    scene.anim_channels.push(StudioAnimChannel {
        object: "o".into(),
        axis: "translateX".into(),
        keys: vec![(1, 0.0), (5, 5.0), (10, 10.0)],
        overshoots: false,
    });
    scene.current_frame = 5;
    scene.delete_animation_channels("o", None);
    assert!((scene.anim_object_x - 5.0).abs() < 1e-6);

    scene.shaders.insert(
        "Shared".into(),
        StudioShaderAsset {
            texture_path: Some("/old/a.png".into()),
            embedded_bytes: Some(vec![1, 2, 3]),
            assigned_surfaces: vec!["s1".into(), "s2".into()],
        },
    );
    scene.projections.push(StudioProjectiveTexture {
        surface: "s1".into(),
        parent_shader: "Shared".into(),
    });
    scene.delete_projective_textures(true, false);
    assert!(scene.projections.is_empty());
    assert!(scene.shaders.contains_key("Shared"));
    assert_eq!(scene.replace_image_reference_prefix("/old/", "/new/"), 1);
    assert_eq!(scene.extract_image_references(), 1);
}

#[test]
fn scene_export_mesh_subd_cloud_and_svg() {
    let verts = vec![
        [0.0, 0.0, 0.0],
        [10.0, 0.0, 0.0],
        [10.0, 10.0, 0.0],
        [0.0, 10.0, 0.0],
        [0.0, 0.0, 10.0],
        [10.0, 0.0, 10.0],
        [10.0, 10.0, 10.0],
        [0.0, 10.0, 10.0],
    ];
    let tris = vec![
        [0, 2, 1],
        [0, 3, 2],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
    ];
    let box_mesh = TriangleMesh::new(verts, tris).unwrap();
    assert!(matches!(
        export_mesh_rapid_prototype(&box_mesh).unwrap(),
        RapidPrototypeExportResult::WatertightObj(_)
    ));
    let slc = export_mesh_slc(&box_mesh, 1.0).unwrap();
    assert_eq!(slc.slice_count, 10);

    let mut cage = SubdCage::box_cage(10.0, 10.0, 10.0).unwrap();
    cage.edge_creases.insert(canonical_edge(0, 1), 3.5);
    let usda = export_subd_cage_usda(&cage);
    let reimported = import_subd_cage_usda(&usda).unwrap();
    assert!((reimported.edge_sharpness(0, 1) - 3.5).abs() < 1e-6);

    let (cloud, effective) = sample_point_cloud(80_000_000, None, Some(50_000_000)).unwrap();
    assert!(!cloud.points.is_empty());
    assert_eq!(effective, 50_000_000);

    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [2.0, 1.5, 0.0],
            [4.0, -1.0, 0.0],
            [6.0, 0.5, 0.0],
        ],
        None,
    )
    .unwrap();
    let svg = export_curve_to_svg_beziers(&curve, 0.01);
    assert!(svg.max_deviation_mm < 0.01);
    assert!(svg.svg_text.contains("<svg"));
}

#[test]
fn stage_workspace_pdm_and_bridges() {
    let mut stages = StageWorkspaceState::default();
    let layers = DisplayLayerManager::new();
    let bookmarks = super::BookmarkManager::new();
    let blob =
        StageWorkspaceState::build_blob(vec!["hood".into()], &layers, &bookmarks, 1).unwrap();
    stages
        .saved_blobs
        .insert("hood_01.wire".into(), blob.clone());
    stages
        .saved_blobs
        .insert("hood_02.wire".into(), blob.clone());
    assert_eq!(stages.next_increment_name("hood_01.wire"), "hood_03.wire");

    stages.stage_sets.insert(
        "set.obkstages".into(),
        StageSetManifest {
            members: vec!["hood_01.wire".into(), "missing.wire".into()],
        },
    );
    assert_eq!(stages.open_stage_set("set.obkstages").unwrap(), 1);
    assert_eq!(stages.missing_stage_members, vec!["missing.wire"]);
    stages.stages[0].dirty = true;
    assert_eq!(
        stages.request_file_new(),
        Err(StagePromptKind::SaveDiscardCancel)
    );

    let mut pdm = PdmVaultSession {
        client_installed: true,
        ..Default::default()
    };
    pdm.select_auth_mode("Windows SSO");
    assert!(!pdm.username_enabled && !pdm.password_enabled);
    pdm.login().unwrap();
    pdm.checked_out_by = Some("other".into());
    assert!(!pdm.open_with_checkout("a.wire", "me").unwrap());
    assert!(pdm.opened_read_only);
    pdm.checked_out_by = None;
    assert!(pdm.open_with_checkout("a.wire", "me").unwrap());
    pdm.local_edits_present = true;
    pdm.server_drop_on_checkin = true;
    assert!(pdm.check_in().is_err());
    assert!(pdm.checked_out_file.is_some());
    pdm.server_drop_on_checkin = false;
    assert_eq!(pdm.check_in().unwrap(), 2);

    let mut bridges = StudioBridgeSession::default();
    assert_eq!(bridges.open_print_dialog(), "File");
    assert!(bridges.send_to_animation_app(vec![]).is_err());
    bridges.image_path = Some("alpha.png".into());
    bridges.image_has_alpha = true;
    bridges.show_image().unwrap();
    assert!(bridges.image_checkerboard_visible);
}
