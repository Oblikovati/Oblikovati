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
