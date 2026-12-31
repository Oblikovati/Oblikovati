// SPDX-License-Identifier: GPL-2.0-only
//! The text of a plane that no feature gives: the place of a plane that the user deleted (#4405).
//! The Plane field and the `plane` argument have it, thus an edit keeps the place.
use super::super::source_args::SourceArgs;
use crate::{
    features::spec::prelude::*,
    tolerances::SINGULARITY_TOL,
    vec3::{add, cross, normalize, scale},
};

const PREFIX: &str = "storedPlane:";

/// The origin (cm) and the normal of a plane.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StoredPlane {
    pub(super) origin: [f64; 3],
    pub(super) normal: [f64; 3],
}

impl StoredPlane {
    pub(super) fn text(self) -> String {
        let ([x, y, z], [a, b, c]) = (self.origin, self.normal);
        format!("{PREFIX}{x},{y},{z},{a},{b},{c}")
    }

    /// The plane in argument `plane`, or `None` when the argument names a plane of the part.
    pub(super) fn of(source: SourceArgs<'_>) -> Result<Option<Self>, DomainError> {
        let Some(text) = source.text("plane").filter(|text| text.starts_with(PREFIX)) else {
            return Ok(None);
        };
        let read = Self::read(text).ok_or_else(|| {
            wire_err(
                format!("{} {text:?}", source.label("plane")),
                "the origin and the normal of a plane as six finite numbers, with a normal that is \
                 not zero",
            )
        });
        read.map(Some)
    }

    fn read(text: &str) -> Option<Self> {
        let numbers = text
            .strip_prefix(PREFIX)?
            .split(',')
            .map(|part| part.trim().parse::<f64>());
        let numbers: Vec<f64> = numbers.collect::<Result<_, _>>().ok()?;
        let [x, y, z, a, b, c] = <[f64; 6]>::try_from(numbers).ok()?;
        let is_plane = [x, y, z, a, b, c].iter().all(|n| n.is_finite()) && [a, b, c] != [0.0; 3];
        is_plane.then_some(Self {
            origin: [x, y, z],
            normal: [a, b, c],
        })
    }
}

/// Half a side of the square that shows a stored plane (cm).
const HALF_SIDE: f64 = 2.5;

impl PartDocument {
    /// The square that shows the stored plane `item`. `None` for other items.
    pub(crate) fn stored_plane_outline(&self, item: &str) -> Option<Vec<[[f64; 3]; 2]>> {
        let StoredPlane { origin, normal } = StoredPlane::read(item)?;
        let least = (0..3).min_by(|a, b| normal[*a].abs().total_cmp(&normal[*b].abs()))?;
        let axis = std::array::from_fn(|at| f64::from(u8::from(at == least)));
        let x = normalize(cross(axis, normal), SINGULARITY_TOL)?;
        let y = normalize(cross(normal, x), SINGULARITY_TOL)?;
        let corner = |[a, b]: [f64; 2]| {
            let beside = add(scale(x, a * HALF_SIDE), scale(y, b * HALF_SIDE));
            add(origin, beside)
        };
        let ring = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(corner);
        Some((0..4).map(|at| [ring[at], ring[(at + 1) % 4]]).collect())
    }
}

#[cfg(test)]
#[path = "stored_plane_tests.rs"]
mod tests;
