// SPDX-License-Identifier: GPL-2.0-only
//! The numbers of faces of an old form (#4405).
//!
//! A file can have a number of faces that an old form had no use for: each shape had its least
//! number, and the body had this number without a message. A present form has the number of its
//! recipe, thus an old form gets the number that its body had.
use crate::feature::freeform::FreeformPrimitive;

/// Write the number of faces that the body of `primitive` had.
///
/// # Example
/// ```ignore
/// raise_face_counts(&mut primitive);
/// ```
pub(super) fn raise_face_counts(primitive: &mut FreeformPrimitive) {
    for (count, least) in counts_of(primitive) {
        *count = (*count).max(least);
    }
}

/// Each number of faces with the least number of its old shape.
fn counts_of(primitive: &mut FreeformPrimitive) -> Vec<(&mut u32, u32)> {
    use FreeformPrimitive as P;
    match primitive {
        P::Box(it) => vec![
            (&mut it.length_faces, 2),
            (&mut it.width_faces, 2),
            (&mut it.height_faces, 2),
        ],
        P::Plane(it) => vec![(&mut it.length_faces, 2), (&mut it.width_faces, 2)],
        P::Cylinder(it) => vec![(&mut it.diameter_faces, 6)],
        P::Torus(it) => vec![(&mut it.radius_faces, 6), (&mut it.ring_faces, 4)],
        P::Quadball(it) => vec![(&mut it.faces, 2)],
        // The cage of a sphere still has its own number of faces.
        P::Sphere(_) => Vec::new(),
    }
}

#[cfg(test)]
#[path = "face_counts_tests.rs"]
mod tests;
