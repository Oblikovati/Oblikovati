// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for Wave 2C wired API methods:
//! remaining `sketch.*`, `sketch3d.*`, `documents.*`, `workSurfaces.*`, `browser.*`, and `files.*`.

use oblikovati_api::{client::Client, types::*, wire::*};
use oblikovati_automation::{FileHost, file_host_methods};
use oblikovati_model::{
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

#[path = "sketch_doc_browser_api/sketch3d_and_doc.rs"]
mod sketch3d_and_doc;

#[derive(Default)]
struct SilentObserver;
impl TransactionObserver for SilentObserver {
    fn before(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn after(&mut self, _: &TransactionEventPayload, _: &DocumentSnapshot) {}
    fn changed(&mut self, _: u64, _: u64) {}
}
impl WorkspaceObserver for SilentObserver {
    fn interest_client_present(&self, _: &str) -> bool {
        false
    }
    fn unavailable_interest_clients(&mut self, _: u64, _: &str, _: &[String]) {}
    fn created(&mut self, _: u64, _: IdentityRegistration) {}
    fn opened(&mut self, _: u64, _: IdentityRegistration) {}
    fn activated(&mut self, _: u64) {}
    fn closed(&mut self, _: u64, _: Option<u64>) {}
    fn saved(&mut self, _: u64) {}
    fn path_changed(&mut self, _: u64, _: &Path, _: &Path) {}
    fn before_open(&mut self, _: &Path) -> Result<(), String> {
        Ok(())
    }
    fn before_save(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
    fn before_close(&mut self, _: u64, _: &DocumentSnapshot) -> Result<(), String> {
        Ok(())
    }
}

struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

fn part_workspace(
    path: &str,
) -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
    u64,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let package = DocumentPackage::empty(DOCUMENT_PART, "Part1");
    let doc_id = files
        .create(Path::new(path), package, SilentObserver, "test", &mut guids)
        .expect("create part")
        .session_id;
    (files, guids, doc_id)
}

#[test]
fn inventory_contains_all_wave2c_methods() {
    let methods = file_host_methods();
    let expected = [
        METHOD_SKETCH_ADD_FILL_REGION,
        METHOD_SKETCH_COMMIT_MOVE,
        METHOD_SKETCH_COPY_TO,
        METHOD_SKETCH_DEPENDENTS,
        METHOD_SKETCH_EDIT,
        METHOD_SKETCH_EXIT_EDIT,
        METHOD_SKETCH_GET_CUSTOM_LINE_TYPE,
        METHOD_SKETCH_GET_FORMAT_MODES,
        METHOD_SKETCH_PLAN_MOVE,
        METHOD_SKETCH_PROJECT,
        METHOD_SKETCH_PROJECT_CUT_EDGES,
        METHOD_SKETCH_PROJECT_SILHOUETTE,
        METHOD_SKETCH_REGION_PROPERTIES,
        METHOD_SKETCH_SET_CUSTOM_LINE_TYPE,
        METHOD_SKETCH_SET_FORMAT_MODES,
        METHOD_SKETCH_SET_TEXT_FONT,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        METHOD_SKETCH3_D_EDIT_HELIX,
        METHOD_SKETCH3_D_INCLUDE,
        METHOD_SKETCH3_D_INCLUDE_SKETCH,
        METHOD_SKETCH3_D_REGION_PROPERTIES,
        METHOD_SKETCH3_D_SET_SPLINE_HANDLE,
        METHOD_DOCUMENTS_EXPORT,
        METHOD_DOCUMENTS_IMPORT,
        METHOD_DOCUMENTS_LIST_FILE_REFERENCES,
        METHOD_DOCUMENTS_LIST_SUB_TYPES,
        METHOD_DOCUMENTS_REGISTER_SUB_TYPE,
        METHOD_WORK_SURFACES_GET,
        METHOD_WORK_SURFACES_LIST,
        METHOD_WORK_SURFACES_RENAME,
        METHOD_WORK_SURFACES_SET_VISIBLE,
        METHOD_BROWSER_DELETE_PANE,
        METHOD_BROWSER_LIST_PANES,
        METHOD_BROWSER_SET_PANE,
        METHOD_FILES_GET,
        METHOD_FILES_LIST_REFERENCES,
        METHOD_FILES_REPLACE_REFERENCE,
    ];
    for m in expected {
        assert!(
            methods.iter().any(|name| name == m),
            "expected {m} in file_host_methods()"
        );
    }
}

#[test]
fn sketch_edit_copy_dependents_region_project_and_ext_state() {
    let (mut files, mut guids, _doc_id) = part_workspace("/fixtures/w2c_sketch.obk");
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));

    let s0 = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("create s0");
    let s1 = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xz".into(),
            ..Default::default()
        })
        .expect("create s1");

    let ed = client
        .sketch()
        .edit(&SketchArgs {
            sketch_index: s0.sketch_index,
        })
        .expect("sketch.edit");
    assert!(ed.editing);
    let ex = client
        .sketch()
        .exit_edit(&SketchArgs {
            sketch_index: s0.sketch_index,
        })
        .expect("sketch.exitEdit");
    assert!(!ex.editing);

    let deps = client
        .sketch()
        .dependents(&SketchArgs {
            sketch_index: s0.sketch_index,
        })
        .expect("sketch.dependents");
    assert!(deps.dependents.unwrap_or_default().is_empty());

    let circle = client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: s0.sketch_index,
            kind: "circle".into(),
            points: Some(vec![Some(vec![0.0, 0.0])]),
            radius: "1 cm".into(),
            ..Default::default()
        })
        .expect("add circle");
    let rp = client
        .sketch()
        .region_properties(&RegionPropertiesArgs {
            sketch_index: s0.sketch_index,
            profile_index: 0,
            accuracy: "high".into(),
        })
        .expect("sketch.regionProperties");
    assert!((rp.area - std::f64::consts::PI).abs() < 0.05);
    assert_eq!(rp.accuracy, "high");

    let fill = client
        .sketch()
        .add_fill_region(&AddFillRegionArgs {
            sketch_index: s0.sketch_index,
            seed: Some(vec![0.1, 0.1]),
            style: "ANSI31".into(),
        })
        .expect("sketch.addFillRegion");
    assert!(fill.entity_id > 0);

    let copied = client
        .sketch()
        .copy_to(&CopySketchArgs {
            source_index: s0.sketch_index,
            target_index: s1.sketch_index,
            entity_i_ds: Some(vec![circle.entity_id]),
            position: Some(vec![2.0, 3.0]),
        })
        .expect("sketch.copyTo");
    assert_eq!(copied.count, 1);

    let plan = client
        .sketch()
        .plan_move(&PlanSketchMoveArgs {
            sketch_index: s0.sketch_index,
            entities: Some(vec![circle.entity_id]),
            vector: Some(vec![1.0, 0.0]),
            dimension_policy: SKETCH_MOVE_DIMENSION_PROMPT,
            geometric_policy: SKETCH_MOVE_GEOMETRIC_ALWAYS,
        })
        .expect("sketch.planMove");
    assert!(!plan.token.is_empty());
    let committed = client
        .sketch()
        .commit_move(&CommitSketchMoveArgs {
            token: plan.token,
            approve_dimensions: true,
            approve_geometric: true,
        })
        .expect("sketch.commitMove");
    assert!(committed.committed);

    let modes = client.sketch().format_modes().expect("getFormatModes");
    assert!(!modes.modes.construction);
    let updated_modes = client
        .sketch()
        .set_format_modes(&SketchFormatModesView {
            modes: SketchFormatModes {
                construction: true,
                centerline: true,
                center_point: false,
                driven_dimension: false,
                suppress_format_overrides: false,
            },
        })
        .expect("setFormatModes");
    assert!(updated_modes.modes.construction);
    assert!(
        client
            .sketch()
            .format_modes()
            .expect("reread formatModes")
            .modes
            .centerline
    );

    let lt_before = client
        .sketch()
        .get_custom_line_type(&SketchArgs {
            sketch_index: s0.sketch_index,
        })
        .expect("getCustomLineType before");
    assert!(!lt_before.loaded);
    let lin_path = std::env::temp_dir().join("w2c_test_dashed.lin");
    std::fs::write(&lin_path, "*DASHED,Dashed __ __\nA,0.5,-0.25\n").expect("write lin");
    let lt_after = client
        .sketch()
        .set_custom_line_type(&SetSketchCustomLineTypeArgs {
            sketch_index: s0.sketch_index,
            full_file_name: lin_path.to_string_lossy().into_owned(),
            line_type_name: "DASHED".into(),
            replace_existing: false,
        })
        .expect("setCustomLineType");
    assert!(lt_after.loaded);
    assert_eq!(lt_after.line_type_name, "DASHED");
    assert_eq!(lt_after.pattern.as_deref(), Some(&[0.5, -0.25][..]));
    let _ = std::fs::remove_file(&lin_path);

    let proj = client
        .sketch()
        .project(&ProjectGeometryArgs {
            sketch_index: s0.sketch_index,
            refs: Some(vec!["origin/point/center".into(), "origin/axis/x".into()]),
            mode: String::new(),
        })
        .expect("sketch.project");
    assert!(proj.healthy);
    assert_eq!(proj.created.unwrap_or_default().len(), 2);
    assert!(
        client
            .sketch()
            .project_cut_edges(&ProjectCutEdgesArgs {
                sketch_index: s0.sketch_index,
            })
            .is_err()
    );
    assert!(
        client
            .sketch()
            .project_silhouette(&ProjectSilhouetteArgs {
                sketch_index: s0.sketch_index,
                face_ref: "face/0".into(),
                proximity_point: Some(vec![0.0, 0.0, 0.0]),
                include_boundary: false,
            })
            .is_err()
    );

    let txt = client
        .sketch()
        .add_text(&AddTextArgs {
            sketch_index: s0.sketch_index,
            anchor: Some(vec![0.0, 0.0]),
            text: "Hello".into(),
            height: "1 cm".into(),
            ..Default::default()
        })
        .expect("addText");
    let font = client
        .sketch()
        .set_text_font(&SetTextFontArgs {
            sketch_index: s0.sketch_index,
            entity_id: txt.entity_id,
            family: "Liberation Sans".into(),
            path: String::new(),
        })
        .expect("setTextFont");
    assert_eq!(font.family, "Liberation Sans");
    assert!(!font.resource.is_empty());
}
