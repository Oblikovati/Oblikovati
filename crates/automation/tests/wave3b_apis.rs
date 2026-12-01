// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for Wave 3B assembly APIs: `assemblyFeatures.*` (14), `designReps.*` (7),
//! `positionalReps.*` (6), `lodReps.*` (5), `contactSets.*` (5), `contactSolver.*` (2),
//! `dsJoints.*` (4), and `assemblyDrive.*` (1).

#[path = "wave3b_apis/reps_contact_drive.rs"]
mod reps_contact_drive;

use oblikovati_api::{
    client::Caller,
    types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART, Matrix},
    wire::*,
};
use oblikovati_automation::{
    FileHost, decode_wire_arguments, encode_wire_reply, file_host_methods,
};
use oblikovati_model::{
    history::DocumentSnapshot,
    identity::{DocumentGuid, GuidSource, IdentityRegistration, IdentityTransitionError},
};
use oblikovati_persistence::{file_access::MemoryDocumentFiles, package::DocumentPackage};
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Serialize, de::DeserializeOwned};
use std::path::Path;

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

fn rpc<Req: Serialize, Res: DeserializeOwned + Default>(
    host: &impl Caller,
    method: &str,
    args: &Req,
) -> Res {
    let payload = encode_wire_reply(args).expect("encode request");
    let raw = host
        .call(method, &payload)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    decode_wire_arguments(method, &raw).expect("decode response")
}

fn rpc_empty<Res: DeserializeOwned + Default>(host: &impl Caller, method: &str) -> Res {
    let raw = host
        .call(method, b"{}")
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    decode_wire_arguments(method, &raw).expect("decode response")
}

fn identity() -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

fn assembly_with_two_parts() -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
    u64,
    u64,
) {
    let mut guids = SequenceGuids(0);
    let mut files = FileWorkspace::new(SilentObserver, MemoryDocumentFiles::default());
    let part_a = files
        .create(
            Path::new("/fixtures/part_a.obk"),
            DocumentPackage::empty(DOCUMENT_PART, "PartA"),
            SilentObserver,
            "test",
            &mut guids,
        )
        .expect("create part A")
        .session_id;
    let part_b = files
        .create(
            Path::new("/fixtures/part_b.obk"),
            DocumentPackage::empty(DOCUMENT_PART, "PartB"),
            SilentObserver,
            "test",
            &mut guids,
        )
        .expect("create part B")
        .session_id;
    let asm_id = files
        .create(
            Path::new("/fixtures/main.obk"),
            DocumentPackage::empty(DOCUMENT_ASSEMBLY, "MainAsm"),
            SilentObserver,
            "test",
            &mut guids,
        )
        .expect("create assembly")
        .session_id;
    let (occ_a, occ_b) = {
        let host = FileHost::new(&mut files, &mut guids, "test");
        let _: DocumentInfo = rpc(
            &host,
            METHOD_DOCUMENTS_ACTIVATE,
            &ActivateDocumentArgs { id: asm_id },
        );
        let a: OccurrenceResult = rpc(
            &host,
            METHOD_ASSEMBLY_PLACE,
            &PlaceOccurrenceArgs {
                document: part_a,
                name: "PartA:1".into(),
                transform: identity(),
            },
        );
        let b: OccurrenceResult = rpc(
            &host,
            METHOD_ASSEMBLY_PLACE,
            &PlaceOccurrenceArgs {
                document: part_b,
                name: "PartB:1".into(),
                transform: identity(),
            },
        );
        (a.occurrence.id, b.occurrence.id)
    };
    (files, guids, occ_a, occ_b)
}

#[test]
fn wave3b_methods_are_registered_in_inventory() {
    let methods = file_host_methods();
    let expected = [
        METHOD_ASSEMBLY_FEATURES_ADD,
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
        METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
        METHOD_ASSEMBLY_FEATURES_EDIT,
        METHOD_ASSEMBLY_FEATURES_LIST,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
        METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED,
        METHOD_DESIGN_REPS_ACTIVATE,
        METHOD_DESIGN_REPS_ADD_SECTION,
        METHOD_DESIGN_REPS_CAPTURE,
        METHOD_DESIGN_REPS_DELETE,
        METHOD_DESIGN_REPS_LIST,
        METHOD_DESIGN_REPS_SET_APPEARANCE,
        METHOD_DESIGN_REPS_SET_VISIBILITY,
        METHOD_POSITIONAL_REPS_ACTIVATE,
        METHOD_POSITIONAL_REPS_CAPTURE,
        METHOD_POSITIONAL_REPS_DELETE,
        METHOD_POSITIONAL_REPS_LIST,
        METHOD_POSITIONAL_REPS_SET_FLEXIBLE,
        METHOD_POSITIONAL_REPS_SET_OVERRIDE,
        METHOD_LOD_REPS_ACTIVATE,
        METHOD_LOD_REPS_CAPTURE,
        METHOD_LOD_REPS_DELETE,
        METHOD_LOD_REPS_LIST,
        METHOD_LOD_REPS_SET_SUPPRESSED,
        METHOD_CONTACT_SETS_ADD_MEMBER,
        METHOD_CONTACT_SETS_CREATE,
        METHOD_CONTACT_SETS_DELETE,
        METHOD_CONTACT_SETS_LIST,
        METHOD_CONTACT_SETS_REMOVE_MEMBER,
        METHOD_CONTACT_SOLVER_SET_ENABLED,
        METHOD_CONTACT_SOLVER_STATUS,
        METHOD_DS_JOINTS_ADD,
        METHOD_DS_JOINTS_DELETE,
        METHOD_DS_JOINTS_LIST,
        METHOD_DS_JOINTS_SET_IMPOSED_MOTION,
        METHOD_ASSEMBLY_DRIVE_PREVIEW,
    ];
    assert_eq!(expected.len(), 44);
    for m in expected {
        assert!(
            methods.iter().any(|registered| registered == m),
            "missing method {m} from file_host_methods()"
        );
    }
}

#[test]
fn assembly_features_end_to_end() {
    let (mut files, mut guids, occ_a, occ_b) = assembly_with_two_parts();
    let host = FileHost::new(&mut files, &mut guids, "test");

    let initial: AssemblyFeaturesResult = rpc_empty(&host, METHOD_ASSEMBLY_FEATURES_LIST);
    assert!(initial.features.unwrap_or_default().is_empty());

    let cut: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD,
        &AddAssemblyFeatureArgs {
            tool_min: [0.0, 0.0, 0.0],
            tool_max: [1.0, 1.0, 1.0],
            operation: "difference".into(),
        },
    );
    assert_eq!(cut.feature.kind, "AssemblyCut");

    let proxy: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT,
        &AddProxyCutFeatureArgs {
            source: occ_a,
            operation: "difference".into(),
        },
    );
    assert_eq!(proxy.feature.participants.unwrap_or_default(), vec![occ_b]);

    let hole: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_HOLE,
        &AddAssemblyHoleArgs {
            center: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            diameter: 0.5,
            depth: 2.0,
        },
    );
    assert_eq!(hole.feature.kind, "AssemblyHole");

    let extrude: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        &AddAssemblyExtrudeArgs {
            sketch_index: 0,
            profile_index: 0,
            distance: 1.5,
            operation: "difference".into(),
        },
    );
    let edited: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_EDIT,
        &EditAssemblyFeatureArgs {
            id: extrude.feature.id,
            scalars: Some(vec![ScalarEdit {
                index: 0,
                value: "3.25".into(),
            }]),
        },
    );
    assert_eq!(edited.feature.scalars.expect("scalars")[0].value, 3.25);

    let _rev: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE,
        &AddAssemblyRevolveArgs {
            sketch_index: 0,
            profile_index: 0,
            origin: [0.0, 0.0, 0.0],
            axis: [0.0, 1.0, 0.0],
            angle: 1.5,
            operation: "union".into(),
        },
    );
    let _sweep: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_SWEEP,
        &AddAssemblySweepArgs {
            sketch_index: 0,
            profile_index: 0,
            path: Some(vec![[0.0, 0.0, 0.0], [0.0, 0.0, 5.0]]),
            operation: "difference".into(),
        },
    );
    let _chamfer: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER,
        &AddAssemblyChamferArgs {
            edges: Some(vec![AssemblyEdgeRef {
                occurrence: occ_a,
                edge: "edge:1".into(),
            }]),
            distance: 0.2,
        },
    );
    let _fillet: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_FILLET,
        &AddAssemblyFilletArgs {
            edges: Some(vec![AssemblyEdgeRef {
                occurrence: occ_b,
                edge: "edge:2".into(),
            }]),
            radius: 0.3,
            corner_type: String::new(),
        },
    );
    let _mv: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE,
        &AddAssemblyMoveFaceArgs {
            faces: Some(vec![AssemblyFaceRef {
                occurrence: occ_a,
                face: "face:1".into(),
            }]),
            translation: [0.1, 0.2, 0.3],
        },
    );

    let narrowed: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS,
        &SetAssemblyParticipantsArgs {
            id: cut.feature.id,
            participants: Some(vec![occ_a]),
        },
    );
    assert_eq!(
        narrowed.feature.participants.unwrap_or_default(),
        vec![occ_a]
    );

    let pathed: AssemblyFeatureResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANT_PATHS,
        &SetAssemblyParticipantPathsArgs {
            id: cut.feature.id,
            paths: Some(vec![Some(vec!["PartA:1".into()])]),
        },
    );
    assert_eq!(
        pathed.feature.participant_paths.unwrap_or_default().len(),
        1
    );

    let suppressed: AssemblyFeaturesResult = rpc(
        &host,
        METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED,
        &SetAssemblyFeaturesSuppressedArgs {
            i_ds: Some(vec![cut.feature.id]),
            suppressed: true,
        },
    );
    let listed = suppressed.features.expect("features");
    assert_eq!(listed.len(), 9);
    assert!(
        listed
            .iter()
            .find(|f| f.id == cut.feature.id)
            .expect("cut")
            .suppressed
    );
}
