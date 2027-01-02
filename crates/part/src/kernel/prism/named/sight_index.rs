// SPDX-License-Identifier: GPL-2.0-only
//! The named faces that a view line can meet. A body with a million faces has an exact intersection
//! only for the few faces near the line (#4482).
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

/// The boxes of the faces of a body, and the place of each face in the names of the body.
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
        if self.sight_index.get().is_none() {
            let _ = self.sight_index.set(indexed_faces(&keys, face)?);
        }
        let index = self.sight_index.get();
        let index = index.ok_or("view line: expected the boxes of the faces")?;
        index.nearest_hit(line, span, |place| {
            Ok((keys[place].as_slice(), face(&keys[place])?))
        })
    }
}

/// The boxes of the keys that name a face; the other keys name edges and corners.
fn indexed_faces<'a>(
    keys: &'a [Vec<u8>],
    face: impl Fn(&Vec<u8>) -> Result<&'a Shape, String>,
) -> Result<SightIndex, String> {
    let mut faces = Vec::new();
    for (place, key) in keys.iter().enumerate() {
        if ReferenceEnvelope::decode(key).map_err(text)?.kind == 1 {
            faces.push((place, face(key)?));
        }
    }
    Ok(SightIndex::new(faces.into_iter()))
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

/// A face without a known box gets an exact intersection each time, and it is never lost.
fn item_box(face: &Shape) -> ItemBox {
    let found = bounds(face).ok().filter(|found| !found.is_void());
    found.map_or(ItemBox::EVERYWHERE, |found| {
        let limits = found.limits();
        ItemBox {
            low: [limits.x_min, limits.y_min, limits.z_min],
            high: [limits.x_max, limits.y_max, limits.z_max],
        }
    })
}
