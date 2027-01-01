// SPDX-License-Identifier: GPL-2.0-only
//! How smooth the surfaces of a part are where they share an edge (#4405).

use super::{RatedSample, build_seam_ctx, collect_seam_samples, evaluate_edge_tangents};
use crate::{
    eval::EvaluatedPart,
    features::wire_continuity_curve::CurvatureNormMode,
    features::wire_helpers::wire_err,
    kernel::{
        NamedSolid,
        body_queries::{
            edge_stations::{Spacing, station_parts},
            hex_key,
        },
    },
    surfacing::tool_contract::ClassAContinuityTolerances,
    vec3::dist,
};
use oblikovati_foundation::DomainError;

/// The number of places on each edge.
const STATIONS: usize = 20;
/// Two edges are one shared edge up to this distance: ten times the tolerance of G0, thus the
/// user also sees a gap that is too large.
const PAIR_REACH_CM: f64 = 0.01; // tol:sew
const MM_PER_CM: f64 = 10.0;
const PERCENT: f64 = 100.0;

/// The difference of the two surfaces at one place of a shared edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EdgeStation {
    /// The place on the edge (cm).
    pub at: [f64; 3],
    /// The nearest place on the edge of the other surface (cm).
    pub(crate) other: [f64; 3],
    pub gap_mm: f64,
    pub angle_deg: f64,
    /// The difference of the curvatures as a part of the larger one.
    pub curvature_ratio: f64,
    /// The unit normal of the first surface.
    pub(crate) normal: [f64; 3],
    /// The curvature (1/cm) of each surface across the edge, positive to the side of `normal`.
    pub(crate) curvatures: [f64; 2],
}

impl EdgeStation {
    /// The first difference that is too large for the continuity `level` (0 is G0, 2 is G2), as
    /// text with its unit. `None` when the surfaces have that continuity here.
    ///
    /// # Example
    /// `station.miss(1)` is `Some("3.00 deg")` at a break of 3 degrees.
    pub fn miss(&self, level: usize) -> Option<String> {
        self.miss_with(level, ClassAContinuityTolerances::default())
    }

    /// As [`Self::miss`], with other tolerances.
    pub(crate) fn miss_with(
        &self,
        level: usize,
        limits: ClassAContinuityTolerances,
    ) -> Option<String> {
        let checks = [
            (!limits.passes_g0(self.gap_mm)).then(|| format!("{:.3} mm", self.gap_mm)),
            (!limits.passes_g1(self.angle_deg)).then(|| format!("{:.2} deg", self.angle_deg)),
            (!limits.passes_g2(self.curvature_ratio))
                .then(|| format!("{:.0} %", self.curvature_ratio * PERCENT)),
        ];
        checks.into_iter().take(level + 1).flatten().next()
    }

    fn of_sample(rated: &RatedSample) -> Self {
        let sample = &rated.sample;
        Self {
            normal: rated.normal,
            curvatures: rated.joint.curvatures,
            at: sample.point_a,
            other: sample.point_b,
            gap_mm: sample.g0_gap * MM_PER_CM,
            angle_deg: sample.g1_angle_deg,
            curvature_ratio: sample.g2_curv_diff,
        }
    }
}

/// The places on one edge that two surfaces share.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedEdge {
    /// The key of the face on the first side.
    pub(crate) face: String,
    pub stations: Vec<EdgeStation>,
}

/// The keys of the face and of the edge on one side of a shared edge.
pub(crate) type EdgeSide<'a> = [&'a str; 2];

/// Which shared edges to measure, and at which places.
pub(crate) struct EdgeSearch<'a> {
    pub(crate) wants: &'a dyn Fn([EdgeSide<'_>; 2]) -> bool,
    pub(crate) spacing: Spacing,
}

impl SharedEdge {
    /// The largest differences of the edge, at the place in its middle.
    ///
    /// # Example
    /// `edge.worst().miss(1)` is `None` when each station is tangent.
    pub fn worst(&self) -> EdgeStation {
        let at = self.stations[self.stations.len() / 2].at;
        let start = EdgeStation {
            at,
            ..EdgeStation::default()
        };
        self.stations.iter().fold(start, |worst, it| EdgeStation {
            at,
            gap_mm: worst.gap_mm.max(it.gap_mm),
            angle_deg: worst.angle_deg.max(it.angle_deg),
            curvature_ratio: worst.curvature_ratio.max(it.curvature_ratio),
            ..worst
        })
    }
}

/// The shared edges of a part, and the reason for each edge without a result.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SharedEdges {
    pub edges: Vec<SharedEdge>,
    pub problems: Vec<String>,
}

/// An edge that has only one face in its body.
struct Rim<'a> {
    solid: &'a NamedSolid,
    key: String,
    face: String,
    /// The start, the middle, and the end (cm).
    places: [[f64; 3]; 3],
}

impl Rim<'_> {
    fn continues_in(&self, other: &Self) -> bool {
        let near = |a: usize, b: usize| dist(self.places[a], other.places[b]) <= PAIR_REACH_CM;
        near(1, 1) && ((near(0, 0) && near(2, 2)) || (near(0, 2) && near(2, 0)))
    }
}

impl EvaluatedPart {
    /// Measure the continuity at each edge that two surfaces share: in one surface body, and
    /// between two bodies with edges at the same place.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let part = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// assert!(part.shared_edges().edges.is_empty(), "the part has no surfaces");
    /// ```
    pub fn shared_edges(&self) -> SharedEdges {
        self.find_shared_edges(&EdgeSearch {
            wants: &|_| true,
            spacing: Spacing::Count(STATIONS),
        })
    }

    /// Measure only the shared edges that the `search` wants.
    pub(crate) fn find_shared_edges(&self, search: &EdgeSearch<'_>) -> SharedEdges {
        let mut found = SharedEdges::default();
        let mut rims = Vec::new();
        let bodies = self.evaluation().ordered_bodies();
        for solid in bodies.filter(|body| body.is_surface()) {
            let keys = solid.edge_reference_keys(self.scope(), self.document_guid());
            for key in found.keep(keys).unwrap_or_default() {
                let rim = self.read_edge(solid, hex_key(&key), (search, &mut found));
                rims.extend(found.keep(rim).flatten());
            }
        }
        self.measure_rims(&rims, (search, &mut found));
        found
    }

    /// Measure an edge with two faces. The result is the edge when it has one face.
    fn read_edge<'a>(
        &self,
        solid: &'a NamedSolid,
        key: String,
        (search, found): (&EdgeSearch<'_>, &mut SharedEdges),
    ) -> Result<Option<Rim<'a>>, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        let mut faces = solid.incident_face_keys_for_edge(scope, guid, &key)?;
        let Some(face) = faces.pop() else {
            return Ok(None);
        };
        if let Some(other) = faces.pop() {
            if (search.wants)([[&face, &key], [&other, &key]]) {
                let edge = self.measure_edge([solid, solid], (face, other), [&key, ""], search);
                found.edges.push(edge.map_err(|cause| cause.to_string())?);
            }
            return Ok(None);
        }
        self.read_rim(solid, key, face).map(Some)
    }

    fn read_rim<'a>(
        &self,
        solid: &'a NamedSolid,
        key: String,
        face: String,
    ) -> Result<Rim<'a>, String> {
        let read = evaluate_edge_tangents(solid, self, &key, &[0.0, 0.5, 1.0]);
        let (_, places, _) = read.map_err(|cause| cause.to_string())?;
        let places = std::array::from_fn(|at| std::array::from_fn(|axis| places[at * 3 + axis]));
        Ok(Rim {
            solid,
            key,
            face,
            places,
        })
    }

    fn measure_rims(&self, rims: &[Rim<'_>], (search, found): (&EdgeSearch<'_>, &mut SharedEdges)) {
        let is_wanted = |a: &Rim<'_>, b: &Rim<'_>| {
            (search.wants)([[&a.face, &a.key], [&b.face, &b.key]]) && a.continues_in(b)
        };
        for (index, a) in rims.iter().enumerate() {
            for b in rims[index + 1..].iter().filter(|b| is_wanted(a, b)) {
                let faces = (a.face.clone(), b.face.clone());
                let edge = self.measure_edge([a.solid, b.solid], faces, [&a.key, &b.key], search);
                let edge = found.keep(edge.map_err(|cause| cause.to_string()));
                found.edges.extend(edge);
            }
        }
    }

    fn measure_edge(
        &self,
        [a, b]: [&NamedSolid; 2],
        faces: (String, String),
        [edge_a, edge_b]: [&str; 2],
        search: &EdgeSearch<'_>,
    ) -> Result<SharedEdge, DomainError> {
        let parts = self
            .locator_edge(edge_a)
            .and_then(|edge| station_parts(&edge, search.spacing));
        let parts = parts.map_err(|cause| wire_err("shared edge", cause))?;
        // A ratio to the larger curvature stays a ratio also where one side is flat.
        let face = faces.0.clone();
        let seam = build_seam_ctx(a, b, self, faces, edge_b, CurvatureNormMode::Max);
        let samples = collect_seam_samples(&seam, edge_a, &parts)?;
        let stations = samples.iter().map(EdgeStation::of_sample);
        let stations = stations.collect();
        Ok(SharedEdge { face, stations })
    }
}

impl SharedEdges {
    fn keep<T>(&mut self, result: Result<T, String>) -> Option<T> {
        result.map_err(|cause| self.problems.push(cause)).ok()
    }
}

#[cfg(test)]
#[path = "wire_continuity_shared_tests.rs"]
mod tests;
