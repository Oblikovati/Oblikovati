// SPDX-License-Identifier: GPL-2.0-only
//! The space that the shells of the bodies enclose (#4405).

use crate::{
    eval::EvaluatedPart,
    kernel::{body_queries::collect_unique_shapes, face_outline::free_edges},
    vec3::{add, scale},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::brep_gprop::BRepGProp;

/// The volume in cm³ of a closed shell with its sign, and the center in cm of that volume.
type Enclosed = (f64, [f64; 3]);

fn enclosed(shell: &Shape) -> Result<Option<Enclosed>, String> {
    // The flag of a shell is not set on each closed one, thus its edges decide.
    if !free_edges(shell)?.is_empty() {
        return Ok(None);
    }
    let mut properties = GProps::new();
    BRepGProp::volume_properties(shell, &mut properties, true, false, false)
        .map_err(|cause| format!("volume of a shell: expected an integral, got {cause}"))?;
    let center = properties.centre_of_mass();
    Ok(Some((
        properties.mass(),
        [center.x(), center.y(), center.z()],
    )))
}

/// The cavities of a hollow body, or the inside of a body with one shell. A cavity has a volume
/// below zero, because its normals point into it. `None` tells that a shell is open.
fn interior_of(body: &Shape) -> Result<Option<Vec<Enclosed>>, String> {
    let shells = collect_unique_shapes(body, ShapeEnum::Shell, ShapeEnum::Shape)?;
    let found: Result<Option<Vec<_>>, _> = shells.iter().map(enclosed).collect();
    let Some(found) = found?.filter(|shells| !shells.is_empty()) else {
        return Ok(None);
    };
    let (cavities, outer): (Vec<_>, Vec<_>) = found.into_iter().partition(|it| it.0 < 0.0);
    // One surface whose normals point in is the boundary of its inside also.
    let inside = if cavities.is_empty() { outer } else { cavities };
    Ok(Some(inside))
}

fn joined(parts: &[Enclosed]) -> Option<Enclosed> {
    let volume: f64 = parts.iter().map(|(volume, _)| volume.abs()).sum();
    if !volume.is_finite() || volume <= 0.0 {
        return None;
    }
    let moment = parts.iter().fold([0.0; 3], |sum, (volume, center)| {
        add(sum, scale(*center, volume.abs()))
    });
    Some((volume, scale(moment, volume.recip())))
}

impl EvaluatedPart {
    /// The space inside the shells of the part: the cavities of a hollow body, and the inside of a
    /// body without a cavity, as its volume in cm³ and its centroid in cm. `None` tells that a body is open, thus it encloses nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert_eq!(evaluated.shell_interior(), Ok(None), "the part has no body");
    /// ```
    pub fn shell_interior(&self) -> Result<Option<(f64, [f64; 3])>, String> {
        let mut parts = Vec::new();
        for body in self.evaluation().ordered_bodies() {
            let shape = body.native_shape(self.scope(), self.document_guid())?;
            match interior_of(shape)? {
                Some(inside) => parts.extend(inside),
                None => return Ok(None),
            }
        }
        Ok(joined(&parts))
    }
}
