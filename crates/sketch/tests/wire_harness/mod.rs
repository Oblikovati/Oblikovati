// SPDX-License-Identifier: GPL-2.0-only
//! Shared in-memory harness for the 2D sketch extra-wire integration tests.
#![allow(
    dead_code,
    reason = "shared by several test binaries; each binary uses a subset of the helpers"
)]

use oblikovati_foundation::{DocumentGuid, RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_sketch::{
    DocumentSketchId, DocumentSketches, Sketch2D, SketchEntityId, SketchPlane, SketchToolSlice,
    SketchWireSession,
};

pub struct Harness {
    pub sketches: DocumentSketches,
    pub alloc: RecipeIdAllocator,
    pub guid: DocumentGuid,
    pub units: UnitsOfMeasure,
    pub session: SketchWireSession,
    pub sketch_id: DocumentSketchId,
}

impl Harness {
    pub fn new() -> Self {
        let mut sketches = DocumentSketches::default();
        let mut alloc = RecipeIdAllocator::default();
        let mut geom = Sketch2D::default();
        let p0 = SketchEntityId(alloc.allocate().expect("p0"));
        let p1 = SketchEntityId(alloc.allocate().expect("p1"));
        let l0 = SketchEntityId(alloc.allocate().expect("l0"));
        geom.add_point(p0, [0.0, 0.0]).expect("add p0");
        geom.add_point(p1, [10.0, 0.0]).expect("add p1");
        geom.add_line(l0, [p0, p1]).expect("add line");
        let sketch_id = DocumentSketchId(alloc.allocate().expect("sk"));
        sketches
            .add(sketch_id, "Sketch1", SketchPlane::xy(), geom)
            .expect("add sketch");
        Self {
            sketches,
            alloc,
            guid: "4f424c4b-5654-4000-8000-000000000001"
                .parse()
                .expect("guid"),
            units: UnitsOfMeasure::default(),
            session: SketchWireSession::default(),
            sketch_id,
        }
    }

    pub fn call<Req: serde::Serialize, Res: serde::de::DeserializeOwned>(
        &mut self,
        method: &str,
        req: &Req,
    ) -> Res {
        let bytes = serde_json::to_vec(req).expect("encode req");
        let raw = SketchToolSlice::dispatch_extra_wire(
            &mut self.sketches,
            &mut self.alloc,
            self.guid,
            self.units.clone(),
            &mut self.session,
            method,
            &bytes,
        )
        .expect("method dispatched")
        .unwrap_or_else(|e| panic!("method {method} failed: {e}"));
        serde_json::from_slice(&raw).expect("decode res")
    }
}

pub fn add_empty_test_sketch(h: &mut Harness, name: &str, plane: SketchPlane) -> i64 {
    let id = DocumentSketchId(h.alloc.allocate().expect("sk id"));
    h.sketches
        .add(id, name, plane, Sketch2D::default())
        .expect("add sketch");
    h.sketches.wire_index(id).expect("position")
}

/// Draw in a sketch with four new identities; the reply is the identity of the curve.
pub fn draw(
    h: &mut Harness,
    sk: i64,
    build: impl FnOnce(&mut Sketch2D, [SketchEntityId; 4]) -> SketchEntityId,
) -> u64 {
    let ids = std::array::from_fn(|_| SketchEntityId(h.alloc.allocate().expect("id")));
    let placed = h.sketches.at_wire_index(sk).expect("sketch");
    let (sketch, mut geometry) = (placed.id(), placed.geometry().clone());
    let curve = build(&mut geometry, ids);
    h.sketches
        .replace_geometry(sketch, geometry)
        .expect("drawn geometry");
    curve.0
}

pub fn seed_circle_entity(h: &mut Harness, sk: i64, center: [f64; 2], radius: f64) -> u64 {
    draw(h, sk, |geometry, [point, circle, ..]| {
        geometry.add_defining_point(point, center).expect("center");
        geometry.add_circle(circle, point, radius).expect("circle");
        circle
    })
}

pub fn seed_arc_entity(h: &mut Harness, sk: i64) -> u64 {
    draw(h, sk, |geometry, [center, start, end, arc]| {
        for (id, at) in [(center, [0.0, 0.0]), (start, [2.0, 0.0]), (end, [0.0, 2.0])] {
            geometry.add_defining_point(id, at).expect("arc point");
        }
        geometry
            .add_arc(arc, center, [start, end], true)
            .expect("arc");
        arc
    })
}

pub fn call_raw_err<Req: serde::Serialize>(h: &mut Harness, method: &str, req: &Req) -> String {
    let bytes = serde_json::to_vec(req).expect("encode");
    SketchToolSlice::dispatch_extra_wire(
        &mut h.sketches,
        &mut h.alloc,
        h.guid,
        h.units.clone(),
        &mut h.session,
        method,
        &bytes,
    )
    .expect("dispatched")
    .expect_err("expected error")
    .0
}
