// SPDX-License-Identifier: GPL-2.0-only
//! Shared `sketch3d.*` wire fixture for the sketch crate's 3D sketch integration tests.
#![allow(dead_code)]

use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketches, Sketch3D};

/// One part's sketches, parameters, and id allocator driven through the sketch3d wire.
pub struct WireFixture {
    pub sketches: DocumentSketches,
    pub params: ParameterSheet,
    pub ids: RecipeIdAllocator,
}

impl WireFixture {
    pub fn new() -> Self {
        Self {
            sketches: DocumentSketches::default(),
            params: ParameterSheet::new(UnitsOfMeasure::default()),
            ids: RecipeIdAllocator::default(),
        }
    }

    pub fn cmd(&mut self, method: &str, body: serde_json::Value) -> serde_json::Value {
        let raw = serde_json::to_vec(&body).expect("encode");
        let reply = Sketch3D::dispatch_wire_command(
            &mut self.sketches,
            &self.params,
            &mut self.ids,
            method,
            &raw,
        )
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
        serde_json::from_slice(&reply).expect("decode")
    }

    /// The reason for which the sketch refuses a command.
    pub fn refusal(&mut self, method: &str, body: &serde_json::Value) -> String {
        let raw = serde_json::to_vec(body).expect("encode");
        let (sketches, params, ids) = (&mut self.sketches, &self.params, &mut self.ids);
        let reply = Sketch3D::dispatch_wire_command(sketches, params, ids, method, &raw);
        reply.expect_err("refused").to_string()
    }

    pub fn query(&self, method: &str, body: serde_json::Value) -> serde_json::Value {
        let raw = serde_json::to_vec(&body).expect("encode");
        let reply = Sketch3D::dispatch_wire_query(&self.sketches, "doc-guid-1", method, &raw)
            .unwrap_or_else(|e| panic!("{method} failed: {e}"));
        serde_json::from_slice(&reply).expect("decode")
    }
}
