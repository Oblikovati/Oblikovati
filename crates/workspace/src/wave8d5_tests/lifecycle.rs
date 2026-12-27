// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-5 lifecycle, files, client app, HUD, interference, and 2D/3D exchange tests.

use super::{call_ok, temp_file};
use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_foundation::SystemGuidSource;
use serde_json::json;

#[test]
fn wave8d5_lifecycle_files_clients_hud_interference_and_exchange() {
    let mut files = MemoryDocumentFiles::default();
    let pdf = b"%PDF-1.4\n0 0 m\n10 5 l\n".to_vec();
    files.insert("/work/in.pdf", pdf).unwrap();
    let mut ws = Workspace::new(files);
    let mut guids = SystemGuidSource;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");

    let reg: RegisterClientApplicationResult = call_ok(
        &host,
        METHOD_CLIENT_APPS_REGISTER,
        &RegisterClientApplicationArgs {
            name: "FEA Solver".into(),
        },
    );
    let cl: ListClientApplicationsResult = call_ok(&host, METHOD_CLIENT_APPS_LIST, &json!({}));
    assert_eq!(cl.clients.unwrap().len(), 1);
    let _: OKResult = call_ok(
        &host,
        METHOD_CLIENT_APPS_UNREGISTER,
        &UnregisterClientApplicationArgs { id: reg.id },
    );
    assert!(
        host.call(METHOD_CLIENT_APPS_REGISTER, br#"{"name":""}"#)
            .is_err()
    );
    assert!(
        host.call(METHOD_CLIENT_APPS_UNREGISTER, br#"{"id":999}"#)
            .is_err()
    );

    let hud0: HeadsUpDisplayOptionsView =
        call_ok(&host, METHOD_APPLICATION_GET_HUD_OPTIONS, &json!({}));
    let hud1: HeadsUpDisplayOptionsView = call_ok(
        &host,
        METHOD_APPLICATION_SET_HUD_OPTIONS,
        &HeadsUpDisplayOptionsView {
            create_dimensions_on_value_input: true,
            ..hud0
        },
    );
    assert!(hud1.create_dimensions_on_value_input);

    let st0: ListDocumentSubTypesResult =
        call_ok(&host, METHOD_DOCUMENTS_LIST_SUB_TYPES, &json!({}));
    assert!(!st0.sub_types.unwrap().is_empty());
    let _: OKResult = call_ok(
        &host,
        METHOD_DOCUMENTS_REGISTER_SUB_TYPE,
        &RegisterDocumentSubTypeArgs {
            id: "weldment".into(),
            base_type: "assembly".into(),
            display_name: "Weldment".into(),
        },
    );
    assert!(
        host.call(
            METHOD_DOCUMENTS_REGISTER_SUB_TYPE,
            br#"{"id":"weldment","baseType":"assembly","displayName":"Dup"}"#,
        )
        .is_err()
    );

    let part: DocumentInfo = call_ok(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &json!({"type": "part", "name": "ExchPart"}),
    );
    let dxf_in = temp_file(
        "in.dxf",
        b"0\nSECTION\n2\nENTITIES\n0\nLINE\n10\n0\n20\n0\n11\n10\n21\n0\n0\nCIRCLE\n10\n5\n20\n5\n40\n2\n0\nENDSEC\n0\nEOF\n",
    );
    let dxf_res: ImportDXFResult = call_ok(
        &host,
        METHOD_IMPORT_DXF,
        &ImportDXFArgs {
            path: dxf_in,
            plane: "XY".into(),
        },
    );
    assert_eq!(dxf_res.entity_count, 2);

    let exp_dxf: ExportDXFResult = call_ok(
        &host,
        METHOD_EXPORT_DXF,
        &ExportDXFArgs {
            path: temp_file("out.dxf", b""),
            version: "R2018".into(),
        },
    );
    assert_eq!(exp_dxf.entity_count, 2);

    let request = serde_json::to_vec(&ImportDWGArgs {
        path: temp_file("in.dwg", b"NOT_AC10"),
        plane: "XZ".into(),
    });
    let refusal = host.call(METHOD_IMPORT_DWG, &request.unwrap()).unwrap_err();
    assert!(
        refusal.0.contains("expected at least one LINE"),
        "{refusal}"
    );

    let pdf_res: ImportPDFResult = call_ok(
        &host,
        METHOD_IMPORT_PDF,
        &ImportPDFArgs {
            path: "/work/in.pdf".into(),
            plane: "YZ".into(),
        },
    );
    assert_eq!(pdf_res.entity_count, 1);

    let _: OKResult = call_ok(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        &SaveDocumentAsArgs {
            document: part.id,
            new_full_document_name: "/work/part.opt".into(),
        },
    );
    let copy_res: SaveDocumentResult = call_ok(
        &host,
        METHOD_DOCUMENTS_SAVE_COPY_AS,
        &SaveCopyAsArgs {
            document: part.id,
            target_file_name: "/work/part_copy.opt".into(),
            metadata: None,
        },
    );
    assert!(copy_res.full_document_name.ends_with("part_copy.opt"));
    let batch: BatchSaveResult = call_ok(
        &host,
        METHOD_DOCUMENTS_BATCH_SAVE,
        &BatchSaveArgs {
            operation: "save".into(),
            items: Some(vec![BatchSaveItem {
                document: part.id,
                target_file_name: String::new(),
            }]),
        },
    );
    assert_eq!(batch.saved, 1);

    let asm: DocumentInfo = call_ok(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &json!({"type": "assembly", "name": "TopAsm"}),
    );
    for name in ["P1", "P2"] {
        let _: OccurrenceResult = call_ok(
            &host,
            METHOD_ASSEMBLY_PLACE,
            &PlaceOccurrenceArgs {
                name: name.into(),
                document: part.id,
                transform: oblikovati_api::types::Matrix {
                    cells: std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 }),
                },
            },
        );
    }
    let _: OKResult = call_ok(
        &host,
        METHOD_DOCUMENTS_SAVE_AS,
        &SaveDocumentAsArgs {
            document: asm.id,
            new_full_document_name: "/work/top.oam".into(),
        },
    );
    let lf: DocumentInfo = call_ok(
        &host,
        METHOD_DOCUMENTS_LOAD_FULL,
        &LoadFullDocumentArgs { id: asm.id },
    );
    assert_eq!(lf.id, asm.id);
    assert!(
        host.call(
            METHOD_DOCUMENTS_LOAD_FULL,
            &serde_json::to_vec(&LoadFullDocumentArgs { id: part.id }).unwrap(),
        )
        .is_err()
    );

    // Files in memory are on `C:` on Windows.
    let top_file = if cfg!(windows) {
        r"C:\work\top.oam"
    } else {
        "/work/top.oam"
    };
    let fi: FileInfo = call_ok(
        &host,
        METHOD_FILES_GET,
        &GetFileArgs {
            full_file_name: top_file.into(),
        },
    );
    assert_eq!(fi.full_file_name, top_file);
    let doc_refs: ListDocumentFileReferencesResult = call_ok(
        &host,
        METHOD_DOCUMENTS_LIST_FILE_REFERENCES,
        &ListDocumentFileReferencesArgs { document: asm.id },
    );
    assert_eq!(doc_refs.references.unwrap().len(), 1);
    let file_refs: ListFileReferencesResult = call_ok(
        &host,
        METHOD_FILES_LIST_REFERENCES,
        &GetFileArgs {
            full_file_name: top_file.into(),
        },
    );
    let first_ref = file_refs.references.unwrap()[0].full_file_name.clone();
    let rep: FileReferenceInfo = call_ok(
        &host,
        METHOD_FILES_REPLACE_REFERENCE,
        &ReplaceFileReferenceArgs {
            full_file_name: top_file.into(),
            requested_name: first_ref,
            new_file_name: "/work/part_copy.opt".into(),
        },
    );
    assert!(rep.replaced);
    // The assembly now uses the other file, which is not open yet.
    let _: DocumentInfo = call_ok(
        &host,
        METHOD_DOCUMENTS_LOAD_FULL,
        &LoadFullDocumentArgs { id: asm.id },
    );

    let inter: InterferenceResultsResult = call_ok(
        &host,
        METHOD_INTERFERENCE_ANALYZE,
        &AnalyzeInterferenceArgs::default(),
    );
    // The two components have no bodies, thus nothing can interfere.
    assert_eq!(inter.total_volume, 0.0);
    assert_eq!(inter.results.unwrap_or_default().len(), 0);

    let closed: CloseDocumentsResult = call_ok(
        &host,
        METHOD_DOCUMENTS_CLOSE_ALL,
        &CloseAllDocumentsArgs { force: true },
    );
    assert_eq!(closed.closed, 3);
}

#[test]
fn wave8d6a_workspace_host_model_physical_props_and_part_parity() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SystemGuidSource;
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    let _: DocumentInfo = call_ok(
        &host,
        METHOD_DOCUMENTS_CREATE,
        &json!({"type": "part", "name": "BoxPart"}),
    );
    let sk: CreateSketchResult = call_ok(&host, METHOD_SKETCH_CREATE, &json!({"plane": "XY"}));
    let _: serde_json::Value = call_ok(
        &host,
        METHOD_SKETCH_RECTANGLE,
        &json!({"sketchIndex": sk.sketch_index, "width": "20 mm", "height": "20 mm"}),
    );
    let _: serde_json::Value = call_ok(
        &host,
        METHOD_FEATURES_ADD,
        &json!({"kind": "extrude", "args": {"sketchIndex": sk.sketch_index, "distance": "20 mm"}}),
    );
    let phys: oblikovati_api::types::PhysicalProperties =
        call_ok(&host, METHOD_MODEL_PHYSICAL_PROPERTIES, &json!({}));
    assert!(phys.volume > 0.0 && phys.area > 0.0);
    let tree: ModelTreeResult = call_ok(&host, METHOD_MODEL_TREE, &json!({}));
    assert_eq!(tree.bodies, 1);
    let states: ModelStatesResult = call_ok(&host, METHOD_MODEL_STATES_LIST, &json!({}));
    assert_eq!(states.model_states.unwrap().len(), 1);
}
