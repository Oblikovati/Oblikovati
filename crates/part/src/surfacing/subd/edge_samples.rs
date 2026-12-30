// SPDX-License-Identifier: GPL-2.0-only
//! Points of the smooth surface along one edge of a cage (#4405).
use super::{
    SubdCage,
    catmull_clark::subdivide_with_chain,
    patch_points::{PatchPoints, Rim},
};
use crate::vec3;

/// The samples of each patch along the edge.
const STEPS: usize = 8;

/// A point of the surface on the edge, and a direction from there across the edge.
#[derive(Clone, Copy, Debug)]
pub(super) struct EdgeSample {
    pub(super) place: [f64; 3],
    pub(super) across: [f64; 3],
}

/// Samples from the first to the second end of a cage edge, on the surface after `levels`.
///
/// Example: `let samples = edge_samples(&cage, 1, [0, 1])?;`
pub(super) fn edge_samples(
    cage: &SubdCage,
    levels: usize,
    edge: [usize; 2],
) -> Result<Vec<EdgeSample>, String> {
    let fine = subdivide_with_chain(cage, levels, edge).map_err(|cause| cause.to_string())?;
    let (fine, chain) = fine;
    let points = PatchPoints::new(&fine).map_err(|cause| cause.to_string())?;
    let mut samples = Vec::new();
    for ends in chain.windows(2) {
        let rim = points.rim(ends[0], ends[1]);
        let rim = rim.ok_or_else(|| format!("vertices {ends:?}: expected an edge of the form"))?;
        let first = usize::from(!samples.is_empty());
        samples.extend((first..=STEPS).map(|at| sample(&rim, at as f64 / STEPS as f64)));
    }
    Ok(samples)
}

/// The cubic with the control points of the rim at `t` from 0 to 1.
fn sample(rim: &Rim, t: f64) -> EdgeSample {
    let s = 1.0 - t;
    let shares = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
    let mix = |points: &[[f64; 3]; 4]| {
        let terms = points.iter().zip(shares);
        terms.fold([0.0; 3], |sum, (point, share)| {
            vec3::add(sum, vec3::scale(*point, share))
        })
    };
    EdgeSample {
        place: mix(&rim.places),
        across: mix(&rim.across),
    }
}
