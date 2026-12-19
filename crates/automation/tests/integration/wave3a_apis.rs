// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for Wave 3A wired API methods:
//! `sheetMetal.*` (5), `flatPattern.*` (16), `pointClouds.*` (17), `freeform.*` (3),
//! `threads.*` (2), `import.*` (3), `export.*` (1), and `interference.*` (1).

use oblikovati_api::{client::Client, types::*, wire::*};
use oblikovati_automation::{FileHost, file_host_methods};
use oblikovati_model::{
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::path::Path;

#[path = "wave3a_apis/pointclouds_and_more.rs"]
mod pointclouds_and_more;

#[derive(Default)]
pub(crate) struct SilentObserver;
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

pub(crate) struct SequenceGuids(u64);
impl GuidSource for SequenceGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .expect("guid"))
    }
}

pub(crate) fn workspace_with_doc(
    kind: DocumentType,
    name: &str,
    sub_type: Option<&str>,
) -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
    u64,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let mut pkg = DocumentPackage::empty(kind, name);
    if let Some(st) = sub_type {
        pkg = pkg.with_sub_type(st);
    }
    let path = format!("/{name}.obk");
    let doc_id = files
        .create(Path::new(&path), pkg, SilentObserver, "test", &mut guids)
        .expect("create doc")
        .session_id;
    (files, guids, doc_id)
}

#[test]
fn inventory_contains_all_48_wave3a_methods() {
    let methods = file_host_methods();
    let expected = [
        METHOD_SHEET_METAL_BEND_ALLOWANCE,
        METHOD_SHEET_METAL_BENDS,
        METHOD_SHEET_METAL_GET_STYLE,
        METHOD_SHEET_METAL_SET_STYLE,
        METHOD_SHEET_METAL_UNFOLD,
        METHOD_FLAT_PATTERN_ACTIVATE_ORIENTATION,
        METHOD_FLAT_PATTERN_ADD_CENTERLINE,
        METHOD_FLAT_PATTERN_ADD_ORIENTATION,
        METHOD_FLAT_PATTERN_DELETE_CENTERLINE,
        METHOD_FLAT_PATTERN_DELETE_ORIENTATION,
        METHOD_FLAT_PATTERN_EDGES_OF_TYPE,
        METHOD_FLAT_PATTERN_FACES,
        METHOD_FLAT_PATTERN_GET_SETTINGS,
        METHOD_FLAT_PATTERN_LIST_BEND_ORDER,
        METHOD_FLAT_PATTERN_LIST_CENTERLINES,
        METHOD_FLAT_PATTERN_LIST_ORIENTATIONS,
        METHOD_FLAT_PATTERN_LIST_PLATES,
        METHOD_FLAT_PATTERN_LIST_PUNCHES,
        METHOD_FLAT_PATTERN_MAP_ENTITY,
        METHOD_FLAT_PATTERN_SET_BEND_ORDER,
        METHOD_FLAT_PATTERN_SET_SETTINGS,
        METHOD_POINT_CLOUDS_ADD_CROP,
        METHOD_POINT_CLOUDS_ATTACH,
        METHOD_POINT_CLOUDS_DELETE,
        METHOD_POINT_CLOUDS_DELETE_CROP,
        METHOD_POINT_CLOUDS_FIT_PLANE,
        METHOD_POINT_CLOUDS_FROM_MODEL_SPACE,
        METHOD_POINT_CLOUDS_GET,
        METHOD_POINT_CLOUDS_LIST,
        METHOD_POINT_CLOUDS_LIST_CROPS,
        METHOD_POINT_CLOUDS_NEAREST_POINT,
        METHOD_POINT_CLOUDS_SET_CROP_ACTIVE,
        METHOD_POINT_CLOUDS_SET_DENSITY,
        METHOD_POINT_CLOUDS_SET_DISPLAY_MODE,
        METHOD_POINT_CLOUDS_SET_SCALE,
        METHOD_POINT_CLOUDS_SET_TRANSFORM,
        METHOD_POINT_CLOUDS_SET_VISIBLE,
        METHOD_POINT_CLOUDS_TO_MODEL_SPACE,
        METHOD_FREEFORM_CREASE_EDGES,
        METHOD_FREEFORM_MOVE_VERTICES,
        METHOD_FREEFORM_SET_LEVEL,
        METHOD_THREADS_RESOLVE,
        METHOD_THREADS_TABLE_QUERY,
        METHOD_IMPORT_DWG,
        METHOD_IMPORT_DXF,
        METHOD_IMPORT_PDF,
        METHOD_EXPORT_DXF,
        METHOD_INTERFERENCE_ANALYZE,
    ];
    assert_eq!(expected.len(), 48);
    for method in expected {
        assert!(
            methods.iter().any(|name| name == method),
            "missing Wave 3A method {method}"
        );
    }
}

#[test]
fn sheet_metal_and_flat_pattern_round_trip() {
    let empty = Default::default();
    let (mut plain_files, mut plain_guids, _) = workspace_with_doc(DOCUMENT_PART, "Plain", None);
    let plain_client = Client::new(FileHost::new(&mut plain_files, &mut plain_guids, "test"));
    assert!(plain_client.sheet_metal().get_style(&empty).is_err());

    let (mut files, mut guids, _) = workspace_with_doc(
        DOCUMENT_PART,
        "Bracket",
        Some(SUB_TYPE_SHEET_METAL_PART.0.as_ref()),
    );
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));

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

    let bends = client.sheet_metal().bends(&empty).expect("bends");
    assert_eq!(bends.bends.unwrap_or_default().len(), 0);

    let flat = client.sheet_metal().unfold(&empty).expect("unfold").flat;
    assert!(flat.area > 0.0);

    let ors = client
        .flat_pattern()
        .list_orientations(&empty)
        .expect("list_orientations")
        .orientations
        .expect("orientations");
    assert_eq!(ors.len(), 1);
    assert!(ors[0].active);

    let added = client
        .flat_pattern()
        .add_orientation(&AddOrientationArgs {
            name: "Rotated90".into(),
            alignment_type: "vertical".into(),
            alignment_rotation: 90.0,
            alignment_axis: "deadbeef".into(),
            flip_alignment_axis: true,
            flip_base_face: false,
            activate: true,
        })
        .expect("add_orientation")
        .orientation;
    assert_eq!(added.name, "Rotated90");
    assert!(added.active);

    let act = client
        .flat_pattern()
        .activate_orientation(&ActivateOrientationArgs {
            name: "Default".into(),
        })
        .expect("activate")
        .orientation;
    assert!(act.active);

    let after_del = client
        .flat_pattern()
        .delete_orientation(&DeleteOrientationArgs {
            name: "Rotated90".into(),
        })
        .expect("delete_orientation")
        .orientations
        .expect("orientations");
    assert_eq!(after_del.len(), 1);

    let edges = client
        .flat_pattern()
        .edges_of_type(&EdgesOfTypeArgs {
            type_: "bendUp".into(),
        })
        .expect("edges_of_type");
    assert!(edges.edges.is_some());

    let faces = client
        .flat_pattern()
        .faces(&empty)
        .expect("faces")
        .faces
        .expect("faces");
    assert_eq!(faces.len(), 2);

    let mapped = client
        .flat_pattern()
        .map_entity(&MapEntityArgs {
            key: "folded:face-1".into(),
            to_flat: true,
        })
        .expect("map_entity");
    assert!(mapped.found);
    assert_eq!(mapped.key, "flat:face-1");

    let plates = client
        .flat_pattern()
        .list_plates(&empty)
        .expect("list_plates")
        .plates
        .expect("plates");
    assert_eq!(plates.len(), 1);

    let punches = client
        .flat_pattern()
        .list_punches(&empty)
        .expect("list_punches")
        .punches
        .expect("punches");
    assert!(punches.is_empty());

    assert!(
        !client
            .flat_pattern()
            .get_settings(&empty)
            .expect("get_settings")
            .settings
            .defer_update
    );
    assert!(
        client
            .flat_pattern()
            .set_settings(&SetSettingsArgs { defer_update: true })
            .expect("set_settings")
            .settings
            .defer_update
    );

    let order = client
        .flat_pattern()
        .list_bend_order(&empty)
        .expect("list_bend_order");
    assert!(order.bends.is_some());
    let set_order = client
        .flat_pattern()
        .set_bend_order(&SetBendOrderArgs {
            order: Some(Vec::new()),
        })
        .expect("set_bend_order");
    assert!(set_order.bends.is_some());

    let cls = client
        .flat_pattern()
        .add_centerline(&AddCenterlineArgs {
            start: Point2d { x: 0.0, y: 1.0 },
            end: Point2d { x: 5.0, y: 1.0 },
        })
        .expect("add_centerline")
        .centerlines
        .expect("centerlines");
    assert_eq!(cls.len(), 1);
    assert_eq!(
        client
            .flat_pattern()
            .list_centerlines(&empty)
            .expect("list_centerlines")
            .centerlines
            .expect("centerlines")
            .len(),
        1
    );
    assert!(
        client
            .flat_pattern()
            .delete_centerline(&DeleteCenterlineArgs { index: 0 })
            .expect("delete_centerline")
            .centerlines
            .expect("centerlines")
            .is_empty()
    );
}

fn thread_client_query(args: ThreadTableQueryArgs) -> Result<ThreadTableQueryResult, String> {
    let (mut files, mut guids, _) = workspace_with_doc(DOCUMENT_PART, "Threads", None);
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    client
        .threads()
        .table_query(&args)
        .map_err(|e| e.to_string())
}

/// JIS Pipe family names and a plain JIS query with a pipe size both route to the pipe table.
#[test]
fn jis_pipe_table_query_accepts_family_and_plain_jis_pipe_size() {
    for kind in ["JIS Pipe Threads", "jis pipe", "JIS"] {
        let res = thread_client_query(ThreadTableQueryArgs {
            thread_type: kind.into(),
            nominal_size: "13.157".into(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("{kind:?}: {e}"));
        assert_eq!(
            res.designations,
            Some(vec!["G 1/4".to_string()]),
            "{kind:?}"
        );
        assert_eq!(res.classes, Some(vec!["A".to_string(), "B".to_string()]));
    }
}

/// A plain metric size never reaches the pipe table, and an unknown size names the bad value.
#[test]
fn standard_table_query_lists_designations_and_rejects_unknown_size() {
    let res = thread_client_query(ThreadTableQueryArgs {
        thread_type: "JIS".into(),
        nominal_size: "M8".into(),
        ..Default::default()
    })
    .expect("JIS M8");
    assert!(
        res.designations
            .expect("designations")
            .contains(&"M8x1.25".to_string())
    );
    let err = thread_client_query(ThreadTableQueryArgs {
        thread_type: "ISO".into(),
        nominal_size: "M999".into(),
        ..Default::default()
    })
    .expect_err("unknown size");
    assert!(err.contains("M999"), "error must name the size: {err}");
}

/// A trailing `-LH` in any case marks a left-hand thread; without it the thread is right-hand.
#[test]
fn resolve_splits_left_hand_suffix() {
    let (mut files, mut guids, _) = workspace_with_doc(DOCUMENT_PART, "Hand", None);
    let client = Client::new(FileHost::new(&mut files, &mut guids, "test"));
    let resolve = |designation: &str| {
        client
            .threads()
            .resolve(&ResolveThreadArgs {
                designation: designation.into(),
                ..Default::default()
            })
            .unwrap_or_else(|e| panic!("resolve({designation:?}): {e}"))
    };
    assert!(!resolve("M8x1.25-lh").right_handed);
    assert!(resolve("M8x1.25").right_handed);
    assert!(!resolve("G 1/2-LH").right_handed);
    assert!(
        client
            .threads()
            .resolve(&ResolveThreadArgs {
                designation: "-LH".into(),
                ..Default::default()
            })
            .is_err()
    );
}
