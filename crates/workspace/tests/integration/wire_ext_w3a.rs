// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for workspace-owned Wave 3A wire extensions:
//! `sheetMetal.*` and `pointClouds.*`.

use super::wire_ext_views_styles::{SequenceGuids, part_workspace};
use oblikovati_api::{client::Client, types::*, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};

fn scratch_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("oblikovati_ws_w3a_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn sheet_metal_rules_round_trip_and_flat_patterns_are_refused() {
    let empty = Default::default();
    let (mut plain_ws, mut plain_guids, _) = part_workspace("Plain");
    let plain_client = Client::new(WorkspaceHost::new(&mut plain_ws, &mut plain_guids, "test"));
    assert!(plain_client.sheet_metal().get_style(&empty).is_err());

    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SequenceGuids(0);
    let client = Client::new(WorkspaceHost::new(&mut ws, &mut guids, "test"));
    client
        .documents()
        .create(&CreateDocumentArgs {
            type_: "part".into(),
            name: "Bracket".into(),
            sub_type: SUB_TYPE_SHEET_METAL_PART.0.to_string(),
        })
        .expect("create sheet metal part");

    let style = client
        .sheet_metal()
        .get_style(&empty)
        .expect("get_style")
        .style;
    assert_eq!(style.name, "Default");
    assert_eq!(style.unfold_method, "kFactor");

    let updated = client
        .sheet_metal()
        .set_style(&SetSheetMetalStyleArgs {
            thickness: "2 mm".into(),
            bend_radius: "3 mm".into(),
            relief_shape: "straight".into(),
            k_factor: 0.5,
            corner_relief_shape: "round".into(),
            corner_relief_placement: "alongBend".into(),
            bend_transition: "arc".into(),
            ..Default::default()
        })
        .expect("set_style")
        .style;
    assert_eq!(updated.thickness, "2 mm");
    assert_eq!(updated.bend_radius, "3 mm");
    assert_eq!(updated.relief_shape, "straight");
    assert!((updated.k_factor - 0.5).abs() < 1e-9);
    assert_eq!(updated.corner_relief_shape, "round");
    assert_eq!(updated.bend_transition, "arc");

    let ba = client
        .sheet_metal()
        .bend_allowance(&BendAllowanceArgs {
            angle: "90 deg".into(),
            radius: String::new(),
        })
        .expect("bend_allowance");
    assert!(ba.bend_allowance > 0.0);
    assert!(ba.bend_deduction > 0.0);
    assert_eq!(
        client
            .sheet_metal()
            .bends(&empty)
            .expect("bends")
            .bends
            .unwrap_or_default()
            .len(),
        0
    );
    let refusal = client.sheet_metal().unfold(&empty).unwrap_err().0;
    assert!(refusal.contains("not supported yet"), "{refusal}");
    let refusal = client.flat_pattern().faces(&empty).unwrap_err().0;
    assert!(refusal.contains("not supported yet"), "{refusal}");
}

#[test]
fn point_clouds_all_17_methods_round_trip() {
    let empty = Default::default();
    let dir = scratch_dir("pc");
    let xyz_path = dir.join("scan.xyz");
    std::fs::write(&xyz_path, "0 0 5\n10 0 5\n0 10 5\n10 10 5\n5 5 5\n").expect("write xyz");

    let (mut ws, mut guids, _) = part_workspace("ScanPart");
    let client = Client::new(WorkspaceHost::new(&mut ws, &mut guids, "test"));

    let pc = client
        .point_clouds()
        .attach(&AttachPointCloudArgs {
            name: "Scan1".into(),
            full_file_name: xyz_path.to_string_lossy().into_owned(),
        })
        .expect("attach");
    assert_eq!(pc.name, "Scan1");
    assert_eq!(pc.total_point_count, 5);
    assert_eq!(
        client
            .point_clouds()
            .list(&empty)
            .expect("list")
            .point_clouds
            .expect("clouds")
            .len(),
        1
    );
    assert_eq!(
        client
            .point_clouds()
            .get(&PointCloudNameArgs {
                name: "Scan1".into(),
            })
            .expect("get")
            .total_point_count,
        5
    );
    assert!(
        !client
            .point_clouds()
            .set_visible(&SetPointCloudVisibleArgs {
                name: "Scan1".into(),
                visible: false,
            })
            .expect("set_visible")
            .visible
    );
    let scaled = client
        .point_clouds()
        .set_scale(&SetPointCloudScaleArgs {
            name: "Scan1".into(),
            scale: 2.0,
        })
        .expect("set_scale");
    assert!((scaled.scale - 2.0).abs() < 1e-9);
    let tx = Matrix {
        cells: [
            1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 2.0, 0.0, 0.0, 1.0, 3.0, 0.0, 0.0, 0.0, 1.0,
        ],
    };
    client
        .point_clouds()
        .set_transform(&SetPointCloudTransformArgs {
            name: "Scan1".into(),
            transform: tx,
        })
        .expect("set_transform");
    let world = client
        .point_clouds()
        .to_model_space(&PointCloudSpaceArgs {
            name: "Scan1".into(),
            point: Point {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
        })
        .expect("to_model_space");
    assert!(world.ok && (world.point.x - 3.0).abs() < 1e-9);
    let back = client
        .point_clouds()
        .from_model_space(&PointCloudSpaceArgs {
            name: "Scan1".into(),
            point: world.point,
        })
        .expect("from_model_space");
    assert!(back.ok && (back.point.x - 1.0).abs() < 1e-9);
    assert_eq!(
        client
            .point_clouds()
            .set_density(&SetPointCloudDensityArgs {
                name: "Scan1".into(),
                maximum_point_count: 4,
            })
            .expect("set_density")
            .displayed_point_count,
        4
    );
    assert_eq!(
        client
            .point_clouds()
            .set_display_mode(&SetPointCloudDisplayModeArgs {
                name: "Scan1".into(),
                display_mode: POINT_CLOUD_DISPLAY_MODE_RGB,
            })
            .expect("set_display_mode")
            .display_mode,
        POINT_CLOUD_DISPLAY_MODE_RGB
    );
    let fitted = client
        .point_clouds()
        .fit_plane(&FitPointCloudPlaneArgs {
            cloud: "Scan1".into(),
        })
        .expect("fit_plane");
    assert!((fitted.normal.z - 1.0).abs() < 1e-6 && (fitted.origin.z - 13.0).abs() < 1e-6);
    let tree = client.model().tree().expect("model.tree");
    let features = tree.features.unwrap_or_default();
    assert!(
        features.iter().any(|f| f.name == fitted.work_plane),
        "{:?} is not in {features:?}",
        fitted.work_plane
    );
    let nearest = client
        .point_clouds()
        .nearest_point(&NearestPointArgs {
            cloud: "Scan1".into(),
            point: Point {
                x: 1.0,
                y: 2.0,
                z: 13.0,
            },
        })
        .expect("nearest_point");
    assert!(nearest.found && nearest.distance < 1e-9);
    let crop = client
        .point_clouds()
        .add_crop(&AddPointCloudCropArgs {
            cloud: "Scan1".into(),
            min: Point {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            max: Point {
                x: 5.0,
                y: 5.0,
                z: 20.0,
            },
        })
        .expect("add_crop");
    assert!(crop.active);
    assert_eq!(
        client
            .point_clouds()
            .list_crops(&ListPointCloudCropsArgs {
                cloud: "Scan1".into(),
            })
            .expect("list_crops")
            .crops
            .expect("crops")
            .len(),
        1
    );
    assert!(
        !client
            .point_clouds()
            .set_crop_active(&SetPointCloudCropActiveArgs {
                cloud: "Scan1".into(),
                crop: crop.crop.clone(),
                active: false,
            })
            .expect("set_crop_active")
            .active
    );
    assert!(
        client
            .point_clouds()
            .delete_crop(&PointCloudCropArgs {
                cloud: "Scan1".into(),
                crop: crop.crop,
            })
            .expect("delete_crop")
            .deleted
    );
    assert!(
        client
            .point_clouds()
            .delete(&PointCloudNameArgs {
                name: "Scan1".into(),
            })
            .expect("delete")
            .deleted
    );
    let _ = std::fs::remove_dir_all(&dir);
}
