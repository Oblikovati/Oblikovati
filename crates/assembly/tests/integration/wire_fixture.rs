// SPDX-License-Identifier: GPL-2.0-only
//! An assembly document that the tests drive through its wire requests only.
use oblikovati_api::{types::Matrix, wire::*};
use oblikovati_assembly::{AssemblyCommandSlice, AssemblyDocument, AssemblySources};
use oblikovati_foundation::DocumentId;
use oblikovati_part::EvaluatedPart;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::json;
use std::sync::Arc;

/// The identity of the assembly document in the workspace of the tests.
pub const ASSEMBLY: u64 = 1;

/// The requests that read the assembly; the host sends them to a document that it cannot change.
const QUERIES: [&str; 12] = [
    METHOD_ASSEMBLY_OCCURRENCES,
    METHOD_ASSEMBLY_OPTIONS_GET,
    METHOD_ASSEMBLY_BOM_VIEW,
    METHOD_ASSEMBLY_BOM_EXPORT,
    METHOD_ASSEMBLY_CONSTRAINTS_LIST,
    METHOD_ASSEMBLY_CONSTRAINTS_HEALTH,
    METHOD_ASSEMBLY_JOINTS_LIST,
    METHOD_ASSEMBLY_PATTERN_LIST,
    METHOD_ASSEMBLY_FEATURES_LIST,
    METHOD_ASSEMBLY_GET_END_OF_FEATURES,
    METHOD_ASSEMBLY_DERIVE_STATUS,
    METHOD_ASSEMBLY_DRIVE_PREVIEW,
];

/// A placement at a position, without a rotation.
pub fn at(x: f64, y: f64, z: f64) -> Matrix {
    Matrix {
        cells: [
            1.0, 0.0, 0.0, x, 0.0, 1.0, 0.0, y, 0.0, 0.0, 1.0, z, 0.0, 0.0, 0.0, 1.0,
        ],
    }
}

/// The position of a component in the assembly.
pub fn position(info: &OccurrenceInfo) -> [f64; 3] {
    [3, 7, 11].map(|cell| info.transform.cells[cell])
}

pub fn assert_near(actual: [f64; 3], expected: [f64; 3]) {
    let near = (0..3).all(|axis| (actual[axis] - expected[axis]).abs() < 1e-12);
    assert!(near, "{actual:?}, expected {expected:?}");
}

pub struct WireAssembly {
    pub document: AssemblyDocument,
    /// The revisions of the other open documents, and the evaluated components.
    pub sources: AssemblySources,
}

impl WireAssembly {
    /// The components have the identities 1, 2, ... and the name `Bolt:<identity>`.
    pub fn with_bolts(positions: &[[f64; 3]]) -> Self {
        let id = DocumentId::new(ASSEMBLY).unwrap();
        let mut document = AssemblyDocument::new(id, "Frame");
        document.set_ground_first_component(false);
        for (index, [x, y, z]) in positions.iter().enumerate() {
            let placement = at(*x, *y, *z).cells.to_vec();
            let name = format!("Bolt:{}", index + 1);
            document
                .place_occurrence(name, "bolt.opd", placement)
                .unwrap();
        }
        let sources = AssemblySources {
            document: ASSEMBLY,
            ..AssemblySources::default()
        };
        Self { document, sources }
    }

    /// As [`Self::with_bolts`], and the component has the geometry of `part`.
    pub fn with_part(part: Arc<EvaluatedPart>, positions: &[[f64; 3]]) -> Self {
        let mut assembly = Self::with_bolts(positions);
        assembly.sources.components.insert_part("bolt.opd", part);
        assembly
    }

    fn send(&mut self, method: &str, request: &impl Serialize) -> Result<String, String> {
        let own = format!("rev-{}", self.document.generation());
        self.sources.revisions.insert(ASSEMBLY, own);
        let request = serde_json::to_string(request).unwrap();
        let reply = match QUERIES.contains(&method) {
            true => AssemblyCommandSlice::dispatch_query_with_sources(
                &self.document,
                &self.sources,
                method,
                &request,
            ),
            false => AssemblyCommandSlice::dispatch_wire_with_sources(
                &mut self.document,
                &self.sources,
                method,
                &request,
            ),
        };
        reply.map_err(|cause| cause.to_string())
    }

    /// Send a request that the assembly must accept.
    pub fn call<Reply: DeserializeOwned>(
        &mut self,
        method: &str,
        request: impl Serialize,
    ) -> Reply {
        let reply = self.send(method, &request);
        let reply = reply.unwrap_or_else(|cause| panic!("{method}: {cause}"));
        serde_json::from_str(&reply).unwrap()
    }

    /// Send a request that the assembly must refuse; a refusal changes no component.
    pub fn refusal(&mut self, method: &str, request: impl Serialize) -> String {
        let before = self.components();
        let refused = self.send(method, &request).unwrap_err();
        assert_eq!(self.components(), before, "{method}: {refused}");
        refused
    }

    pub fn components(&mut self) -> Vec<OccurrenceInfo> {
        let listed: OccurrencesResult = self.call(METHOD_ASSEMBLY_OCCURRENCES, json!({}));
        listed.occurrences.unwrap()
    }

    pub fn component(&mut self, id: u64) -> OccurrenceInfo {
        let mut all = self.components().into_iter();
        all.find(|info| info.id == id).expect("a known component")
    }
}
