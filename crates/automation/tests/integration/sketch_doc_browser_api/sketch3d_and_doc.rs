// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for Wave 2C `sketch3d.*`, `documents.*`, `files.*`,
//! `workSurfaces.*`, and `browser.*` methods.

use super::part_workspace;
use oblikovati_api::{client::Client, types::*, wire::*};
use oblikovati_automation::FileHost;

#[test]
fn sketch3d_advanced_methods_roundtrip() {
    let (mut files, mut guids, _doc_id) = part_workspace("/fixtures/w2c_sketch3d.obk");
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));

    let s2d = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("create 2d");
    let line2d = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: s2d.sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![2.0, 0.0])]),
            ..Default::default()
        })
        .expect("add 2d line");

    let s3d = client
        .sketch3_d()
        .create(&CreateSketch3DArgs { name: "S3D".into() })
        .expect("create 3d");

    let inc = client
        .sketch3_d()
        .include(&IncludeSketch3DArgs {
            sketch_index: s3d.sketch_index,
            refs: Some(vec!["origin/axis/x".into(), "missing/edge".into()]),
        })
        .expect("sketch3d.include");
    assert!(!inc.healthy);
    assert_eq!(inc.created.unwrap_or_default().len(), 1);

    let inc2 = client
        .sketch3_d()
        .include_sketch(&IncludeSketch2DArgs {
            sketch_index: s3d.sketch_index,
            source_sketch_index: s2d.sketch_index,
            entity_i_ds: Some(vec![line2d.entity_id]),
        })
        .expect("sketch3d.includeSketch");
    assert!(inc2.healthy);
    assert_eq!(inc2.created.unwrap_or_default().len(), 1);

    let line3d = client
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: s3d.sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, 0.0, 0.0]), Some(vec![4.0, 0.0, 0.0])]),
            ..Default::default()
        })
        .expect("add 3d line");
    let off = client
        .sketch3_d()
        .add_surface_curve(&AddSketch3DSurfaceCurveArgs {
            sketch_index: s3d.sketch_index,
            kind: "offset".into(),
            source_entity_id: line3d.entity_id,
            offset_distance: 1.0,
            normal: Some(vec![0.0, 0.0, 1.0]),
            ..Default::default()
        })
        .expect("addSurfaceCurve offset");
    assert!(off.healthy);
    assert!(off.entity_id > 0);

    let helix = client
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: s3d.sketch_index,
            kind: SKETCH3_D_ENTITY_HELICAL.0.into_owned(),
            points: Some(vec![
                Some(vec![0.0, 0.0, 0.0]),
                Some(vec![0.0, 0.0, 10.0]),
                Some(vec![2.0, 0.0, 0.0]),
            ]),
            radius: "2 cm".into(),
            pitch: "1 cm".into(),
            revolutions: 3.0,
            ..Default::default()
        })
        .expect("add helix");
    let edited = client
        .sketch3_d()
        .edit_helix_definition(&EditHelixArgs {
            sketch_index: s3d.sketch_index,
            entity: helix.entity_id,
            mode: "pitchRevolution".into(),
            pitch: "2 cm".into(),
            revolutions: 5.0,
            ..Default::default()
        })
        .expect("editHelix");
    assert!((edited.pitch - 2.0).abs() < 1e-6);
    assert!((edited.revolutions - 5.0).abs() < 1e-6);

    let spline = client
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: s3d.sketch_index,
            kind: "spline".into(),
            points: Some(vec![
                Some(vec![0.0, 0.0, 0.0]),
                Some(vec![1.0, 1.0, 0.0]),
                Some(vec![2.0, 0.0, 0.0]),
            ]),
            ..Default::default()
        })
        .expect("add 3d spline");
    let handle = client
        .sketch3_d()
        .set_spline_handle(&SetSplineHandleArgs {
            sketch_index: s3d.sketch_index,
            spline: spline.entity_id,
            fit_point_index: 0,
            active: true,
            tangent: Some(vec![0.0, 3.0, 4.0]),
            weight: 1.5,
        })
        .expect("setSplineHandle");
    assert!(handle.handle_id > 0);
    assert!((handle.weight - 1.5).abs() < 1e-6);

    let s3d_tri = client
        .sketch3_d()
        .create(&CreateSketch3DArgs { name: "Tri".into() })
        .expect("create tri");
    for (a, b) in [
        ([0.0, 0.0, 0.0], [2.0, 0.0, 0.0]),
        ([2.0, 0.0, 0.0], [0.0, 2.0, 0.0]),
        ([0.0, 2.0, 0.0], [0.0, 0.0, 0.0]),
    ] {
        let _ = client
            .sketch3_d()
            .add_entity(&AddSketch3DEntityArgs {
                sketch_index: s3d_tri.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(a.to_vec()), Some(b.to_vec())]),
                ..Default::default()
            })
            .expect("tri edge");
    }
    let rp3 = client
        .sketch3_d()
        .region_properties(&RegionPropertiesArgs {
            sketch_index: s3d_tri.sketch_index,
            profile_index: 0,
            accuracy: "medium".into(),
        })
        .expect("sketch3d.regionProperties");
    assert!((rp3.area - 2.0).abs() < 1e-6);
}

#[cfg(windows)]
const W2C_DOC_PATH: &str = r"C:\fixtures\w2c_doc.obk";
#[cfg(not(windows))]
const W2C_DOC_PATH: &str = "/fixtures/w2c_doc.obk";

#[test]
fn documents_files_work_surfaces_and_browser_panes() {
    let doc_path = W2C_DOC_PATH;
    let (mut files, mut guids, doc_id) = part_workspace(doc_path);
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));

    let subs = client.documents().sub_types().expect("listSubTypes");
    assert!(!subs.sub_types.unwrap_or_default().is_empty());
    assert!(
        client
            .documents()
            .register_sub_type(&RegisterDocumentSubTypeArgs {
                id: "org.example.customPart".into(),
                base_type: "part".into(),
                display_name: "Custom Part".into(),
            })
            .expect("registerSubType")
            .ok
    );
    assert!(
        client
            .documents()
            .sub_types()
            .expect("listSubTypes after")
            .sub_types
            .unwrap_or_default()
            .iter()
            .any(|s| s.id == "org.example.customPart")
    );

    let doc_refs = client
        .documents()
        .file_references(&ListDocumentFileReferencesArgs { document: doc_id })
        .expect("listFileReferences");
    assert!(doc_refs.references.unwrap_or_default().is_empty());

    let stl_path = std::env::temp_dir().join("w2c_export_test.stl");
    let exp = client
        .documents()
        .export(&ExportRequest {
            path: stl_path.to_string_lossy().into_owned(),
            format: "stl".into(),
            resolution: "medium".into(),
            ..Default::default()
        })
        .expect("documents.export");
    assert_eq!(exp.triangle_count, 0);
    let imp = client
        .documents()
        .import(&ImportRequest {
            path: stl_path.to_string_lossy().into_owned(),
            format: "stl".into(),
            options: None,
        })
        .expect("documents.import");
    assert_eq!(imp.body_count, 1);
    let _ = std::fs::remove_file(&stl_path);

    let finfo = client
        .files()
        .get(&GetFileArgs {
            full_file_name: doc_path.into(),
        })
        .expect("files.get");
    assert_eq!(finfo.full_file_name, doc_path);
    assert!(finfo.loaded);
    assert!(
        client
            .files()
            .references(&GetFileArgs {
                full_file_name: doc_path.into(),
            })
            .expect("files.listReferences")
            .references
            .unwrap_or_default()
            .is_empty()
    );
    assert!(
        client
            .files()
            .replace_reference(&ReplaceFileReferenceArgs {
                full_file_name: doc_path.into(),
                requested_name: "/missing.obk".into(),
                new_file_name: "/new.obk".into(),
            })
            .is_err()
    );

    assert!(
        client
            .work_surfaces()
            .list()
            .expect("workSurfaces.list")
            .surfaces
            .unwrap_or_default()
            .is_empty()
    );
    assert!(
        client
            .work_surfaces()
            .get(&WorkSurfaceRefArgs { index: 0 })
            .is_err()
    );
    assert!(
        client
            .work_surfaces()
            .set_visible(&SetWorkSurfaceVisibleArgs {
                index: 0,
                visible: false,
            })
            .is_err()
    );
    assert!(
        client
            .work_surfaces()
            .rename(&RenameWorkSurfaceArgs {
                index: 0,
                name: "OuterSkin".into(),
            })
            .is_err()
    );

    assert!(
        client
            .browser()
            .list_panes()
            .expect("listPanes empty")
            .panes
            .unwrap_or_default()
            .is_empty()
    );
    assert!(
        client
            .browser()
            .set_pane(&SetBrowserPaneArgs {
                pane: BrowserPaneSpec {
                    id: "cam.ops".into(),
                    title: "CAM Operations".into(),
                    nodes: None,
                },
            })
            .expect("browser.setPane")
            .ok
    );
    assert_eq!(
        client
            .browser()
            .list_panes()
            .expect("listPanes 1")
            .panes
            .unwrap_or_default()
            .len(),
        1
    );
    assert!(
        client
            .browser()
            .delete_pane(&DeleteBrowserPaneArgs {
                id: "cam.ops".into(),
            })
            .expect("browser.deletePane")
            .ok
    );
    assert!(
        client
            .browser()
            .list_panes()
            .expect("listPanes after delete")
            .panes
            .unwrap_or_default()
            .is_empty()
    );
}
