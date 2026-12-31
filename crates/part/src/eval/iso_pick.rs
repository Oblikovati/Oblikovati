// SPDX-License-Identifier: GPL-2.0-only
//! A click inside a surface selects one of its isoparametric curves (#4405).

use super::evaluated::{EvaluatedPart, eval_err};
use crate::{
    features::wire_helpers::dto::decode_wire_ref,
    kernel::body_queries::iso_curves::{iso_path, nearest_iso},
    surfacing::iso_curve::IsoCurve,
};
use oblikovati_api::wire::ViewportPickedEvent;
use oblikovati_foundation::DomainError;

const LABEL: &str = "isoparametric curve";

impl EvaluatedPart {
    /// The reference `iso:<u or v>:<fraction>:<face key>` of the isoparametric curve that is
    /// nearest to a picked place. The curves are at each tenth of the range. `None` for a face
    /// without a spline surface, which is also each flat face of a solid.
    ///
    /// # Example
    /// ```no_run
    /// # fn f(part: &oblikovati_part::EvaluatedPart, hit: &oblikovati_api::wire::ViewportPickedEvent) {
    /// let _ = part.iso_curve_near(hit);
    /// # }
    /// ```
    pub fn iso_curve_near(&self, hit: &ViewportPickedEvent) -> Result<Option<String>, DomainError> {
        let face = self.face_of(&decode_wire_ref(&hit.face_key, LABEL)?)?;
        let found =
            nearest_iso(&face, hit.uv, hit.point).map_err(|cause| eval_err(LABEL, cause))?;
        let reference = |(constant_v, at)| IsoCurve {
            constant_v,
            at,
            face: hit.face_key.clone(),
        };
        Ok(found.map(|curve| reference(curve).to_string()))
    }

    /// The lines that show an isoparametric curve; `None` for an item of another kind.
    pub(super) fn iso_curve_lines(
        &self,
        item: &str,
    ) -> Result<Option<Vec<[[f64; 3]; 2]>>, DomainError> {
        let Some(curve) = IsoCurve::parse(item) else {
            return Ok(None);
        };
        let curve = curve.map_err(|cause| eval_err(LABEL, cause))?;
        let face = self.face_of(&decode_wire_ref(&curve.face, LABEL)?)?;
        let path = iso_path(&face, curve.constant_v, curve.at);
        let path = path.map_err(|cause| eval_err(LABEL, cause))?;
        Ok(Some(
            path.windows(2).map(|ends| [ends[0], ends[1]]).collect(),
        ))
    }
}
