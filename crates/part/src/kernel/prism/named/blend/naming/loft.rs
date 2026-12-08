// SPDX-License-Identifier: GPL-2.0-only
use super::{
    section_body::{bind_section_body, incident_names, name_open_shell_edges},
    *,
};
use crate::kernel::loft::LoftTopology;
use crate::{
    feature::sketch_loft::{SketchLoftCenterLine, SketchLoftSection},
    identity::SemanticReferenceName,
};

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_loft(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        [first, last]: [SketchLoftSection; 2],
        center_line: Option<SketchLoftCenterLine>,
        candidate: crate::kernel::loft::LoftCandidate,
    ) -> Result<Self, String> {
        let first = [first.sketch.0, first.circle.0];
        let last = [last.sketch.0, last.circle.0];
        let mut sources = vec![first[0], first[1], last[0], last[1]];
        if let Some(path) = center_line {
            sources.extend([path.sketch.0, path.line.0]);
        }
        let name = |kind, role: &str, ids: &[u64]| {
            SemanticReferenceName::new(document, feature.0, kind, "loft", role, ids)?.encode()
        };
        let body = name(4, "body", &sources)?;
        let (faces, edges) = match candidate.history {
            LoftTopology::Solid {
                caps: [start, end],
                wall,
            } => {
                let faces = vec![
                    (name(1, "start", &first)?, start),
                    (name(1, "end", &last)?, end),
                    (name(1, "side", &sources)?, wall),
                ];
                let edges = incident_names(
                    document,
                    feature,
                    &candidate.shape,
                    ShapeEnum::Edge,
                    2,
                    &faces,
                )?;
                (faces, edges)
            }
            LoftTopology::Surface {
                trims: [start, end],
                wall,
            } => {
                let faces = vec![(name(1, "side", &sources)?, wall)];
                let trims = [
                    (name(2, "start", &first)?, start),
                    (name(2, "end", &last)?, end),
                ];
                let edges = name_open_shell_edges(&candidate.shape, trims, &|kind, role| {
                    name(kind, role, &sources)
                })?;
                (faces, edges)
            }
        };
        let vertices = incident_names(
            document,
            feature,
            &candidate.shape,
            ShapeEnum::Vertex,
            3,
            &edges,
        )?;
        bind_section_body(
            history,
            document,
            body,
            candidate.shape,
            candidate.resolution,
            Some(candidate.achieved),
            faces.into_iter().chain(edges).chain(vertices).collect(),
        )
    }
}
