// SPDX-License-Identifier: GPL-2.0-only
//! The check of the knots inside each selected surface (#4405).

use super::LocatorAnchor;
use crate::{
    eval::EvaluatedPart,
    features::wire_continuity::shared::{EdgeStation, SharedEdge},
    kernel::body_queries::{
        edge_stations::Spacing,
        knot_lines::{KnotStation, knot_lines},
    },
};

/// The switch that also checks the inside of the surfaces. Then one surface is sufficient.
pub(super) const INTERIOR: &str = "Check Interior";
pub(super) const NO_KNOTS: &str = "The surface has no knot inside it";

impl EvaluatedPart {
    /// Each knot line inside the surfaces of `anchors`, with its stations. An edge has no inside.
    pub(super) fn checked_knot_lines(
        &self,
        anchors: &[LocatorAnchor],
        spacing: Spacing,
    ) -> Result<Vec<SharedEdge>, String> {
        let mut found = Vec::new();
        for anchor in anchors {
            let LocatorAnchor::Face(key) = anchor else {
                continue;
            };
            let face = self.locator_face(key)?;
            for line in knot_lines(&face)? {
                let stations = line.stations(&face, spacing)?;
                let stations: Vec<_> = stations.iter().map(edge_station).collect();
                let face = key.clone();
                found.extend((!stations.is_empty()).then_some(SharedEdge { face, stations }));
            }
        }
        Ok(found)
    }
}

fn edge_station(found: &KnotStation) -> EdgeStation {
    EdgeStation {
        at: found.at,
        other: found.at,
        gap_mm: found.gap_cm * super::continuity::MM_PER_CM,
        angle_deg: found.joint.angle_deg,
        curvature_ratio: found.joint.curvature_ratio,
        normal: found.normal,
        curvatures: found.joint.curvatures,
    }
}
