// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for workspace-owned Wave 3A wire extensions:
//! `sheetMetal.*` and `pointClouds.*`.

use super::wire_ext_views_styles::{SequenceGuids, part_workspace};
use oblikovati_api::{client::Client, types::*, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};

const SCAN: &str = "/scans/scan.xyz";

/// A part in a workspace that has one scan file.
fn part_beside_scan(points: &str) -> (Workspace<MemoryDocumentFiles>, SequenceGuids, u64) {
    let (mut ws, guids, id) = part_workspace("ScanPart");
    let scan = ws.files_mut().insert(SCAN, points.into());
    scan.expect("a new file");
    (ws, guids, id)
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
    let points = "0 0 50\n100 0 50\n0 100 50\n100 100 50\n50 50 50\n";
    let (mut ws, mut guids, _) = part_beside_scan(points);
    let client = Client::new(WorkspaceHost::new(&mut ws, &mut guids, "test"));

    let pc = client
        .point_clouds()
        .attach(&AttachPointCloudArgs {
            name: "Scan1".into(),
            full_file_name: SCAN.into(),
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
    assert_eq!(fitted.work_plane, "Work Plane1");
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
}

#[test]
fn a_scan_stays_with_the_document_and_undo_brings_it_back() {
    let (mut ws, mut guids, id) = part_beside_scan("0 0 0\n10 0 0\n");
    let count = |ws: &mut Workspace<MemoryDocumentFiles>, guids: &mut SequenceGuids| {
        let client = Client::new(WorkspaceHost::new(ws, guids, "test"));
        let list = client.point_clouds().list(&Default::default());
        list.expect("list").point_clouds.unwrap_or_default().len()
    };
    let attach = |full_file_name: String| AttachPointCloudArgs {
        name: String::new(),
        full_file_name,
    };
    {
        let client = Client::new(WorkspaceHost::new(&mut ws, &mut guids, "test"));
        let missing = client.point_clouds().attach(&attach("none.xyz".into()));
        assert!(missing.unwrap_err().0.contains("none.xyz"));
        assert_eq!(
            client
                .point_clouds()
                .attach(&attach(SCAN.into()))
                .expect("attach")
                .name,
            "Cloud1"
        );
    }
    // The document has its own copy.
    ws.files_mut().remove(SCAN).expect("the scan file");
    let id = oblikovati_foundation::DocumentId::new(id).expect("document");
    assert!(ws.point_cloud_stamp().is_some());
    ws.undo(id).expect("undo");
    assert_eq!(count(&mut ws, &mut guids), 0);
    ws.redo(id).expect("redo");
    assert_eq!(count(&mut ws, &mut guids), 1);
    let path = std::path::Path::new("/scan.opd");
    ws.save_document_as(id, path, "test", &mut guids)
        .expect("save");
    ws.close_document(id, false).expect("close");
    ws.open_document(path, "test", &mut guids).expect("open");
    assert_eq!(count(&mut ws, &mut guids), 1);
    let mut points = 0;
    ws.draw_point_clouds(&mut |_, _| points += 1);
    assert_eq!(points, 2);
}
