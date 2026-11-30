// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for `assembly.*`, `assemblyConstraints.*`, and `assemblyJoints.*` APIs.

#[path = "assembly_api/bom_patterns_derive.rs"]
mod bom_patterns_derive;
#[path = "assembly_api/constraints_joints.rs"]
mod constraints_joints;

use oblikovati_api::{
    client::Caller,
    types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART, Matrix},
    wire::*,
};
use oblikovati_automation::{
    DocumentObserverFactory, FileHost, decode_wire_arguments, encode_wire_reply, file_host_methods,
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

struct SilentFactory;
impl DocumentObserverFactory for SilentFactory {
    type Observer = SilentObserver;
    fn create(&mut self) -> Result<Self::Observer, String> {
        Ok(SilentObserver)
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

fn translated(x: f64, y: f64, z: f64) -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, z, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

fn assembly_fixture() -> (
    FileWorkspace<SilentObserver, SilentObserver, MemoryDocumentFiles>,
    SequenceGuids,
    u64,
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
    (files, guids, asm_id, part_a, part_b)
}

#[test]
fn inventory_registers_all_wave2b_assembly_methods() {
    let methods = file_host_methods();
    for expected in [
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        METHOD_ASSEMBLY_BOM_VIEW,
        METHOD_ASSEMBLY_BOM_EXPORT,
        METHOD_ASSEMBLY_SET_BOM_STRUCTURE,
        METHOD_ASSEMBLY_COPY,
        METHOD_ASSEMBLY_MIRROR,
        METHOD_ASSEMBLY_MIRROR_INTO_PART,
        METHOD_ASSEMBLY_SUBSTITUTE,
        METHOD_ASSEMBLY_DERIVE_CREATE,
        METHOD_ASSEMBLY_DERIVE_STATUS,
        METHOD_ASSEMBLY_DERIVE_UPDATE,
        METHOD_ASSEMBLY_DERIVE_BREAK_LINK,
        METHOD_ASSEMBLY_SHRINKWRAP_CREATE,
        METHOD_ASSEMBLY_GET_END_OF_FEATURES,
        METHOD_ASSEMBLY_SET_END_OF_FEATURES,
        METHOD_ASSEMBLY_OPTIONS_GET,
        METHOD_ASSEMBLY_OPTIONS_SET,
        METHOD_ASSEMBLY_PATTERN_CREATE,
        METHOD_ASSEMBLY_PATTERN_LIST,
        METHOD_ASSEMBLY_PATTERN_DELETE,
        METHOD_ASSEMBLY_PATTERN_SET_SUPPRESSED,
        METHOD_ASSEMBLY_PATTERN_ELEMENT_SUPPRESS,
        METHOD_ASSEMBLY_PATTERN_ELEMENT_REPOSITION,
        METHOD_ASSEMBLY_SET_FLEXIBLE,
        METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
        METHOD_ASSEMBLY_SET_VISIBLE,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSITIONAL,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_TRANSLATE,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TRANSLATE_TRANSLATE,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_CUSTOM,
        METHOD_ASSEMBLY_CONSTRAINTS_LIST,
        METHOD_ASSEMBLY_CONSTRAINTS_DELETE,
        METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS,
        METHOD_ASSEMBLY_CONSTRAINTS_SOLVE,
        METHOD_ASSEMBLY_CONSTRAINTS_HEALTH,
        METHOD_ASSEMBLY_CONSTRAINTS_SNAP,
        METHOD_ASSEMBLY_JOINTS_ADD_RIGID,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
        METHOD_ASSEMBLY_JOINTS_ADD_PLANAR,
        METHOD_ASSEMBLY_JOINTS_ADD_BALL,
        METHOD_ASSEMBLY_JOINTS_LIST,
        METHOD_ASSEMBLY_JOINTS_DELETE,
        METHOD_ASSEMBLY_JOINTS_SET_LIMITS,
        METHOD_ASSEMBLY_JOINTS_SET_FLIP,
        METHOD_ASSEMBLY_JOINTS_SET_ORIGIN,
        METHOD_ASSEMBLY_JOINTS_SET_STATE,
    ] {
        assert!(
            methods.iter().any(|m| m == expected),
            "missing method {expected}"
        );
    }
}

#[test]
fn virtual_visibility_state_options_end_of_features_and_flexible_child() {
    let (mut files, mut guids, asm_id, part_a, _) = assembly_fixture();
    let sub_id = files
        .create(
            Path::new("/fixtures/sub.obk"),
            DocumentPackage::empty(DOCUMENT_ASSEMBLY, "SubAsm"),
            SilentObserver,
            "test",
            &mut guids,
        )
        .expect("create sub")
        .session_id;
    let host = FileHost::new(&mut files, &mut guids, "test");
    let _: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: part_a,
            name: "Leaf:1".into(),
            transform: identity(),
        },
    );
    let _: DocumentInfo = rpc(
        &host,
        METHOD_DOCUMENTS_ACTIVATE,
        &ActivateDocumentArgs { id: asm_id },
    );
    let sub_occ: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_PLACE,
        &PlaceOccurrenceArgs {
            document: sub_id,
            name: "Sub:1".into(),
            transform: identity(),
        },
    );
    let virt: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_ADD_VIRTUAL,
        &AddVirtualArgs {
            name: "Grease:1".into(),
            part_number: "GR-100".into(),
            structure: "purchased".into(),
            transform: Matrix::default(),
        },
    );
    assert!(virt.occurrence.virtual_);
    assert_eq!(virt.occurrence.part_number, "GR-100");
    let hidden: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_SET_VISIBLE,
        &SetVisibleOccurrenceArgs {
            id: virt.occurrence.id,
            visible: false,
        },
    );
    assert!(!hidden.occurrence.visible);
    let stated: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_SET_OCCURRENCE_STATE,
        &SetOccurrenceStateArgs {
            id: virt.occurrence.id,
            transparent: Some(Box::new(true)),
            opacity: Some(Box::new(0.5)),
            enabled: Some(Box::new(false)),
            excluded: Some(Box::new(false)),
            reference: Some(Box::new(false)),
            contact_set: Some(Box::new(true)),
        },
    );
    assert!(stated.occurrence.transparent);
    assert!((stated.occurrence.opacity - 0.5).abs() < 1e-9);
    assert!(!stated.occurrence.enabled);
    assert!(stated.occurrence.contact_set);

    let flex: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_SET_FLEXIBLE,
        &SetFlexibleOccurrenceArgs {
            id: sub_occ.occurrence.id,
            flexible: true,
        },
    );
    assert!(flex.occurrence.flexible);
    let _: OccurrenceResult = rpc(
        &host,
        METHOD_ASSEMBLY_SET_FLEXIBLE_CHILD,
        &SetFlexibleChildArgs {
            occurrence: sub_occ.occurrence.id,
            child: "Leaf:1".into(),
            transform: translated(10.0, 0.0, 0.0),
        },
    );

    let opts: AssemblyOptionsResult = rpc_empty(&host, METHOD_ASSEMBLY_OPTIONS_GET);
    assert!(opts.options.place_and_ground_first_component_at_origin);
    let mut next = opts.options;
    next.defer_update = true;
    next.default_design_view = "Review".into();
    let saved: AssemblyOptionsResult = rpc(
        &host,
        METHOD_ASSEMBLY_OPTIONS_SET,
        &SetAssemblyOptionsArgs { options: next },
    );
    assert!(saved.options.defer_update);
    assert_eq!(saved.options.default_design_view, "Review");

    let eof0: EndOfFeaturesResult = rpc_empty(&host, METHOD_ASSEMBLY_GET_END_OF_FEATURES);
    assert_eq!(eof0.position, -1);
    assert!(!eof0.rolled_back);
    let eof1: AssemblyFeaturesResult = rpc(
        &host,
        METHOD_ASSEMBLY_SET_END_OF_FEATURES,
        &SetEndOfFeaturesArgs { position: 2 },
    );
    assert_eq!(eof1.end_of_features, 2);
    assert!(eof1.rolled_back);
}
