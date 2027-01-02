// SPDX-License-Identifier: GPL-2.0-only
//! The named faces and edges that a view line can meet. A body with a million faces has an exact
//! intersection only for the few faces and edges near the line (#4482).
use super::{
    snapshot::{PICK_TOLERANCE, sight_line},
    surface_pick::{NamedSurfaceHit, face_hit},
    *,
};
use crate::identity::ReferenceEnvelope;
use crate::kernel::{
    box_tree::{BoxProbe, BoxTree, ItemBox},
    overlap::bounds,
};
use std::sync::OnceLock;

/// The kinds of a face and of an edge in a reference key.
const FACE_KIND: u32 = 1;
const EDGE_KIND: u32 = 2;

/// The boxes of the faces or of the edges of a body, and the place of each one in the names of the
/// body.
#[derive(Debug)]
pub(in crate::kernel::prism::named) struct SightIndex {
    tree: BoxTree,
    places: Vec<usize>,
}

impl SightIndex {
    /// # Example
    /// `let index = SightIndex::new(faces.map(|(place, face)| (place, face)));`
    pub(in crate::kernel::prism::named) fn new<'a>(
        faces: impl Iterator<Item = (usize, &'a Shape)>,
    ) -> Self {
        let (places, boxes): (Vec<_>, Vec<_>) =
            faces.map(|(place, face)| (place, item_box(face))).unzip();
        Self {
            tree: BoxTree::new(boxes),
            places,
        }
    }

    /// The nearest hit, and the number of exact intersections that it took. `face_at` gives the key
    /// and the shape of the face at a place. Two faces that meet at the point give the lower key.
    pub(super) fn nearest_hit<'a>(
        &self,
        [point, direction]: [[f64; 3]; 2],
        span: [f64; 2],
        face_at: impl Fn(usize) -> Result<(&'a [u8], &'a Shape), String>,
    ) -> Result<(Option<NamedSurfaceHit>, usize), String> {
        let line = sight_line(point, direction)?;
        let probe = probe_of(point, &line, span);
        let (mut best, mut tests) = (None::<NamedSurfaceHit>, 0);
        self.tree.visit(&probe, |item| {
            let (key, face) = face_at(self.places[item])?;
            tests += 1;
            let hit = face_hit(face, &line, span, key)?;
            if let Some(hit) = hit.filter(|hit| hit.is_nearer(best.as_ref())) {
                best = Some(hit);
            }
            Ok(best.as_ref().map_or(f64::INFINITY, |hit| hit.distance))
        })?;
        Ok((best, tests))
    }

    /// See [`NamedSolid::visit_edges_near`].
    fn visit_near<'a>(
        &self,
        probe: Option<BoxProbe>,
        keys: &[Vec<u8>],
        shape: impl Fn(&Vec<u8>) -> Result<&'a Shape, String>,
        mut look: impl FnMut(&[u8], &Shape, [[f64; 3]; 2]) -> Result<(), String>,
    ) -> Result<usize, String> {
        let mut tests = 0;
        let Some(probe) = probe else {
            return Ok(tests);
        };
        self.tree.visit(&probe, |item| {
            let key = &keys[self.places[item]];
            tests += 1;
            look(key, shape(key)?, segment_of(&probe))?;
            Ok(f64::INFINITY)
        })?;
        Ok(tests)
    }

    /// The part of a ray that passes the boxes, or nothing when there is no box.
    fn cone(
        &self,
        line: [[f64; 3]; 2],
        radius: impl Fn(f64) -> f64,
    ) -> Result<Option<BoxProbe>, String> {
        let reach = self.tree.farthest_reach(line)?;
        Ok(reach.map(|reach| {
            let margin = radius(reach);
            let span = [0.0, reach.max(0.0) + margin];
            BoxProbe { line, span, margin }
        }))
    }
}

fn segment_of(probe: &BoxProbe) -> [[f64; 3]; 2] {
    let [point, direction] = probe.line;
    let at = |reach: f64| std::array::from_fn(|i| point[i] + direction[i] * reach);
    probe.span.map(at)
}

impl BlendNamedTopology {
    /// The nearest face on `line`, and the number of exact intersections. The boxes stay with the
    /// body, because a user picks the same body many times.
    pub(super) fn surface_hit(
        &self,
        (history, document): (&DocumentEditHistory, DocumentGuid),
        line: [[f64; 3]; 2],
        span: [f64; 2],
    ) -> Result<(Option<NamedSurfaceHit>, usize), String> {
        let keys = self.bindings.shared_keys(history, document)?;
        let face = |key: &Vec<u8>| self.native_face(history, document, key);
        let index = kept_index(&self.sight_index, || indexed(&keys, FACE_KIND, face))?;
        index.nearest_hit(line, span, |place| {
            Ok((keys[place].as_slice(), face(&keys[place])?))
        })
    }
}

impl NamedSolid {
    /// Give `look` each edge whose box is near `ray`, with its key and the part of the ray that
    /// passes the body. `radius` is the distance that is still near, at a distance from the eye; it
    /// must not become smaller. The answer is the number of the edges.
    pub(super) fn visit_edges_near(
        &self,
        (history, document): (&DocumentEditHistory, DocumentGuid),
        ray: [[f64; 3]; 2],
        radius: impl Fn(f64) -> f64,
        look: impl FnMut(&[u8], &Shape, [[f64; 3]; 2]) -> Result<(), String>,
    ) -> Result<usize, String> {
        let edge = |key: &Vec<u8>| self.native_edge(history, document, key);
        if let Self::Derived(body) = self {
            let keys = body.bindings.shared_keys(history, document)?;
            let index = kept_index(&body.edge_index, || indexed(&keys, EDGE_KIND, edge))?;
            return index.visit_near(index.cone(ray, radius)?, &keys, edge, look);
        }
        let keys = self.subentity_reference_keys(history, document)?;
        let index = indexed(&keys, EDGE_KIND, edge)?;
        index.visit_near(index.cone(ray, radius)?, &keys, edge, look)
    }
}

/// The index of a body, made at the first pick.
fn kept_index(
    kept: &OnceLock<SightIndex>,
    make: impl FnOnce() -> Result<SightIndex, String>,
) -> Result<&SightIndex, String> {
    if kept.get().is_none() {
        let _ = kept.set(make()?);
    }
    let index = kept.get();
    index.ok_or_else(|| "view line: expected the boxes of the body".into())
}

/// The boxes of the keys that name an entity of `kind`.
fn indexed<'a>(
    keys: &'a [Vec<u8>],
    kind: u32,
    shape: impl Fn(&Vec<u8>) -> Result<&'a Shape, String>,
) -> Result<SightIndex, String> {
    let mut items = Vec::new();
    for (place, key) in keys.iter().enumerate() {
        if ReferenceEnvelope::decode(key).map_err(text)?.kind == kind {
            items.push((place, shape(key)?));
        }
    }
    Ok(SightIndex::new(items.into_iter()))
}

fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}

fn probe_of(point: [f64; 3], line: &martensite_tkmath::gp::Line3, span: [f64; 2]) -> BoxProbe {
    BoxProbe {
        line: [point, *line.direction().coordinates()],
        span,
        margin: PICK_TOLERANCE,
    }
}

/// A shape without a known box gets an exact intersection each time, and it is never lost.
fn item_box(shape: &Shape) -> ItemBox {
    let found = bounds(shape).ok().filter(|found| !found.is_void());
    found.map_or(ItemBox::EVERYWHERE, |found| {
        let limits = found.limits();
        ItemBox {
            low: [limits.x_min, limits.y_min, limits.z_min],
            high: [limits.x_max, limits.y_max, limits.z_max],
        }
    })
}
