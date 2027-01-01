// SPDX-License-Identifier: GPL-2.0-only
//! The directions of the surface at a control vertex (CV), for tools that move CVs (#4405).

use crate::{
    PartDocument, feature::surfacing_feature::local_cv_uvn_frame,
    surfacing::primary_surfaces::NurbsSurfacePatch,
};
use oblikovati_api::types::BSplineSurfaceDef;

/// The values of a net, one list for each row.
fn rows<T: Clone>(values: &[T], columns: usize) -> Vec<Vec<T>> {
    values.chunks(columns.max(1)).map(<[T]>::to_vec).collect()
}

fn count(value: i64) -> Result<usize, String> {
    usize::try_from(value).map_err(|_| format!("{value}: expected a number that is 0 or more"))
}

fn patch_of(surface: &BSplineSurfaceDef) -> Result<NurbsSurfacePatch, String> {
    let columns = count(surface.poles_v)?;
    let poles = surface.poles.iter().flatten();
    let poles: Vec<_> = poles.map(|pole| [pole.x, pole.y, pole.z]).collect();
    let weights = surface.weights.as_ref().filter(|it| !it.is_empty());
    let patch = NurbsSurfacePatch::new(
        count(surface.degree_u)?,
        count(surface.degree_v)?,
        surface.knots_u.clone().unwrap_or_default(),
        surface.knots_v.clone().unwrap_or_default(),
        rows(&poles, columns),
        weights.map(|weights| rows(weights, columns)),
    );
    patch.map_err(|cause| cause.to_string())
}

impl PartDocument {
    /// The unit directions of U, of V and of the normal at the CV in row `u` and column `v`. A CV
    /// Sculpt feature uses the same directions.
    ///
    /// # Example
    /// ```ignore
    /// let [along_u, along_v, normal] = part.cv_directions(&surface, [1, 2])?;
    /// ```
    pub fn cv_directions(
        &self,
        surface: &BSplineSurfaceDef,
        [u, v]: [usize; 2],
    ) -> Result<[[f64; 3]; 3], String> {
        let patch = patch_of(surface)?;
        let size = [patch.poles_u(), patch.poles_v()];
        if u >= size[0] || v >= size[1] {
            return Err(format!("CV {:?}: expected a CV of a {size:?} net", [u, v]));
        }
        let (along_u, along_v, normal) = local_cv_uvn_frame(&patch, u, v);
        Ok([along_u, along_v, normal])
    }
}

#[cfg(test)]
#[path = "cv_frames_tests.rs"]
mod tests;
