// SPDX-License-Identifier: GPL-2.0-only
//! How a face cuts the length of an extrusion (#4432).
use super::{trim::split_prism_solids, *};
use crate::feature::sketch_prism::{CurvedEnd, EndFaceUse};

/// A cap of the swept profile is nearer than this to the end of the sweep (cm).
const CAP_TOL: f64 = 1e-2; // tol:metric

/// The options of the end faces, and the size of a face that continues past its border.
#[derive(Clone, Copy)]
pub(in super::super) struct FaceTrim {
    pub(in super::super) half_size: f64,
    pub(in super::super) end_faces: EndFaceUse,
}

impl FaceTrim {
    /// The surface that cuts the swept profile.
    pub(super) fn tool_of(self, face: &Shape) -> Shape {
        if self.end_faces.own_border {
            return face.clone();
        }
        extend_analytic_bound_face(face, self.half_size)
    }

    /// Cut the swept profile, and keep the part from the sketch to the selected side of the face.
    pub(in super::super) fn split(
        self,
        swept: &Shape,
        tools: &[Shape],
        (origin, normal): ([f64; 3], [f64; 3]),
        (low, high): (f64, f64),
    ) -> Result<Shape, String> {
        if self.end_faces.curved != Some(CurvedEnd::Farther) {
            return split_keep_near_sketch(swept, tools, origin, normal, low, high);
        }
        let mut kept = swept.clone();
        for piece in split_prism_solids(swept, tools)? {
            if is_past_the_face(&piece, (origin, normal), (low, high))? {
                kept = without(&kept, &piece)?;
            }
        }
        Ok(kept)
    }
}

/// The piece that has the free end of the sweep. The other end is on the sketch.
fn is_past_the_face(
    piece: &Shape,
    (origin, normal): ([f64; 3], [f64; 3]),
    (low, high): (f64, f64),
) -> Result<bool, String> {
    let bounds = analytic_bounds(piece, "extrude split piece")?;
    let [bottom, top] = project_box_on_axis(bounds, origin, normal);
    let goes_up = low.abs() < CAP_TOL;
    let distance = if goes_up { top - high } else { bottom - low };
    Ok(distance.abs() < CAP_TOL)
}

fn without(solid: &Shape, piece: &Shape) -> Result<Shape, String> {
    let cut = BRepAlgoAPICut::from_shapes(solid, piece)
        .map_err(|cause| format!("extrude to the farther side of a face: {cause}"))?;
    let rest = collect_solids(&cut.shape().to_shape())?;
    let count = rest.len();
    let [only] = <[Shape; 1]>::try_from(rest).map_err(|_| {
        format!("extrude to the farther side of a face: expected one solid, got {count}")
    })?;
    Ok(only)
}
