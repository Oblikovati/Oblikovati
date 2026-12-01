// SPDX-License-Identifier: GPL-2.0-only
//! Wave 3A integration tests for `pointClouds.*`, `freeform.*`, `threads.*`,
//! `import.*`, `export.*`, and `interference.*`.

use super::workspace_with_doc;
use oblikovati_api::{client::Client, types::*, wire::*};
use oblikovati_automation::{FileHost, prepare_freeform_box};
use oblikovati_model::feature::freeform::FreeformBoxSpec;

fn scratch_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("oblikovati_w3a_{tag}_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn point_clouds_all_17_methods_round_trip() {
    let empty = Default::default();
    let dir = scratch_dir("pc");
    let xyz_path = dir.join("scan.xyz");
    std::fs::write(&xyz_path, "0 0 5\n10 0 5\n0 10 5\n10 10 5\n5 5 5\n").expect("write xyz");

    let (mut files, mut guids, _) = workspace_with_doc(DOCUMENT_PART, "ScanPart", None);
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));

    let pc = client
        .point_clouds()
        .attach(&AttachPointCloudArgs {
            name: "Scan1".into(),
            full_file_name: xyz_path.to_string_lossy().into_owned(),
        })
        .expect("attach");
    assert_eq!(pc.name, "Scan1");
    assert_eq!(pc.total_point_count, 5);
    assert_eq!(pc.displayed_point_count, 5);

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
    assert!(world.ok);
    assert!((world.point.x - 3.0).abs() < 1e-9);
    assert!((world.point.y - 6.0).abs() < 1e-9);
    assert!((world.point.z - 9.0).abs() < 1e-9);

    let back = client
        .point_clouds()
        .from_model_space(&PointCloudSpaceArgs {
            name: "Scan1".into(),
            point: world.point,
        })
        .expect("from_model_space");
    assert!(back.ok);
    assert!((back.point.x - 1.0).abs() < 1e-9);

    let dense = client
        .point_clouds()
        .set_density(&SetPointCloudDensityArgs {
            name: "Scan1".into(),
            maximum_point_count: 4,
        })
        .expect("set_density");
    assert_eq!(dense.displayed_point_count, 4);

    let mode = client
        .point_clouds()
        .set_display_mode(&SetPointCloudDisplayModeArgs {
            name: "Scan1".into(),
            display_mode: POINT_CLOUD_DISPLAY_MODE_RGB,
        })
        .expect("set_display_mode");
    assert_eq!(mode.display_mode, POINT_CLOUD_DISPLAY_MODE_RGB);

    let fitted = client
        .point_clouds()
        .fit_plane(&FitPointCloudPlaneArgs {
            cloud: "Scan1".into(),
        })
        .expect("fit_plane");
    assert!((fitted.normal.z - 1.0).abs() < 1e-6);
    assert!((fitted.origin.z - 13.0).abs() < 1e-6);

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
    assert!(nearest.found);
    assert!(nearest.distance < 1e-9);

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

#[test]
fn freeform_threads_exchange_and_interference_round_trip() {
    let (mut files, mut guids, doc_id) = workspace_with_doc(DOCUMENT_PART, "FormPart", None);
    let form_id = files
        .commands(doc_id)
        .expect("commands")
        .run("Create Form", |snapshot, ids| {
            let prep = prepare_freeform_box(snapshot, FreeformBoxSpec::default(), false)
                .map_err(|e| e.to_string())?;
            prep.create(snapshot, ids).map_err(|e| e.to_string())
        })
        .expect("create form");

    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let d1 = client
        .freeform()
        .set_level(&SetFreeformLevelArgs {
            id: form_id.0,
            level: 2,
        })
        .expect("set_level");
    assert_eq!(d1.feature.feature_info.id, form_id.0);

    let d2 = client
        .freeform()
        .move_vertices(&MoveFreeformVerticesArgs {
            id: form_id.0,
            vertices: Some(vec![0, 1]),
            translation: [1.0, 0.0, 0.0],
        })
        .expect("move_vertices");
    assert_eq!(d2.feature.feature_info.id, form_id.0);

    let d3 = client
        .freeform()
        .crease_edges(&CreaseFreeformEdgesArgs {
            id: form_id.0,
            edges: Some(vec![[0, 1]]),
            sharpness: 0.75,
        })
        .expect("crease_edges");
    assert_eq!(d3.feature.feature_info.id, form_id.0);

    let tq = client
        .threads()
        .table_query(&ThreadTableQueryArgs {
            internal: true,
            thread_type: "ISO".into(),
            nominal_size: "M8".into(),
            designation: "M8x1.25".into(),
        })
        .expect("table_query");
    assert!(tq.thread_types.expect("types").contains(&"ISO".to_string()));
    assert!(
        tq.designations
            .expect("desigs")
            .contains(&"M8x1.25".to_string())
    );
    assert_eq!(tq.classes.expect("classes"), vec!["6H".to_string()]);

    let tr = client
        .threads()
        .resolve(&ResolveThreadArgs {
            designation: "M8x1.25".into(),
            class: "6H".into(),
            internal: true,
            left_handed: false,
            tapered: false,
        })
        .expect("resolve");
    assert!(tr.metric);
    assert!((tr.major_diameter - 8.0).abs() < 1e-9);
    assert!((tr.pitch - 1.25).abs() < 1e-9);

    let dir = scratch_dir("exch");
    let dxf_in = dir.join("in.dxf");
    std::fs::write(
        &dxf_in,
        "0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n0.0\n20\n0.0\n11\n5.0\n21\n0.0\n0\nENDSEC\n0\nEOF\n",
    )
    .expect("write dxf");
    let imp_dxf = client
        .import_dxf(&ImportDXFArgs {
            path: dxf_in.to_string_lossy().into_owned(),
            plane: "XY".into(),
        })
        .expect("import_dxf");
    assert_eq!(imp_dxf.entity_count, 1);

    let dxf_out = dir.join("out.dxf");
    let exp_dxf = client
        .export_dxf(&ExportDXFArgs {
            path: dxf_out.to_string_lossy().into_owned(),
            version: "2018".into(),
        })
        .expect("export_dxf");
    assert_eq!(exp_dxf.entity_count, 1);

    let dwg_in = dir.join("in.dwg");
    std::fs::write(&dwg_in, b"AC1032placeholder").expect("write dwg");
    let imp_dwg = client
        .import_dwg(&ImportDWGArgs {
            path: dwg_in.to_string_lossy().into_owned(),
            plane: "XY".into(),
        })
        .expect("import_dwg");
    assert!(!imp_dwg.is3_d);

    let pdf_in = dir.join("in.pdf");
    std::fs::write(&pdf_in, b"%PDF-1.4\n0 0 m\n10 0 l\n").expect("write pdf");
    let imp_pdf = client
        .import_pdf(&ImportPDFArgs {
            path: pdf_in.to_string_lossy().into_owned(),
            plane: "XY".into(),
        })
        .expect("import_pdf");
    assert_eq!(imp_pdf.entity_count, 1);
    let _ = std::fs::remove_dir_all(&dir);

    let (mut asm_files, mut asm_guids, _) = workspace_with_doc(DOCUMENT_ASSEMBLY, "Asm1", None);
    let asm_client = Client::new(FileHost::new(&mut asm_files, &mut asm_guids, "test"));
    let occ1 = asm_client
        .assembly()
        .add_virtual(&AddVirtualArgs {
            name: "BlockA".into(),
            part_number: String::new(),
            structure: String::new(),
            transform: Matrix {
                cells: [
                    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
                ],
            },
        })
        .expect("add_virtual A")
        .occurrence;
    let occ2 = asm_client
        .assembly()
        .add_virtual(&AddVirtualArgs {
            name: "BlockB".into(),
            part_number: String::new(),
            structure: String::new(),
            transform: Matrix {
                cells: [
                    1.0, 0.0, 0.0, 0.5, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
                ],
            },
        })
        .expect("add_virtual B")
        .occurrence;
    let inter = asm_client
        .interference()
        .analyze(&AnalyzeInterferenceArgs {
            occurrences: Some(vec![occ1.id, occ2.id]),
        })
        .expect("interference.analyze");
    assert_eq!(inter.results.expect("results").len(), 1);
    assert!((inter.total_volume - 0.5).abs() < 1e-9);
}
