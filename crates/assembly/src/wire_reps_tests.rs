// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests for the representation, contact, DS joint, and drive wire methods (#4308).

use crate::{AssemblyCommandSlice, AssemblyDocument, identity_transform};
use oblikovati_foundation::DocumentId;
use serde::{Serialize, de::DeserializeOwned};
mod reps_and_drive;

fn two_occ_assembly() -> (AssemblyDocument, u64, u64) {
    let mut doc = AssemblyDocument::new(DocumentId::new(1).unwrap(), "MainAsm");
    let a = doc
        .place_occurrence("PartA:1", "/a.ipt", identity_transform())
        .unwrap();
    let b = doc
        .place_occurrence("PartB:1", "/b.ipt", identity_transform())
        .unwrap();
    (doc, a, b)
}

fn wire<Req: Serialize, Res: DeserializeOwned>(
    doc: &mut AssemblyDocument,
    method: &str,
    args: &Req,
) -> Res {
    let req = serde_json::to_string(args).expect("encode");
    let raw = AssemblyCommandSlice::dispatch_wire(doc, method, &req)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&raw).expect("decode")
}

fn query<Req: Serialize, Res: DeserializeOwned>(
    doc: &AssemblyDocument,
    method: &str,
    args: &Req,
) -> Res {
    let req = serde_json::to_string(args).expect("encode");
    let raw = AssemblyCommandSlice::dispatch_query(doc, method, &req)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&raw).expect("decode")
}
