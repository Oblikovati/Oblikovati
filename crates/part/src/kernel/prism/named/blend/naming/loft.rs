// SPDX-License-Identifier: GPL-2.0-only
use super::{
    section_body::{SectionBodyTarget, bind_section_body, incident_names, name_open_shell_edges},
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
        sections: [SketchLoftSection; 2],
        center_line: Option<SketchLoftCenterLine>,
        cand: crate::kernel::loft::LoftCandidate,
    ) -> Result<Self, String> {
        let (body, entries) = loft_body_and_entries(
            (document, feature),
            sections,
            center_line,
            &cand.shape,
            cand.history,
        )?;
        let ctx = (history, document, feature);
        let target =
            SectionBodyTarget::new(ctx, body, cand.shape, cand.resolution, Some(cand.achieved));
        bind_section_body(target, entries)
    }
}

fn loft_body_and_entries(
    (doc, feat): (DocumentGuid, FeatureId),
    [first, last]: [SketchLoftSection; 2],
    center_line: Option<SketchLoftCenterLine>,
    shape: &Shape,
    history: LoftTopology,
) -> Result<(Vec<u8>, NamedPairs), String> {
    let (f, l) = (
        [first.sketch.0, first.circle.0],
        [last.sketch.0, last.circle.0],
    );
    let sources = loft_source_ids(f, l, center_line);
    let body = loft_name(doc, feat, 4, "body", &sources)?;
    let entries = loft_subentities((doc, feat), (f, l, &sources), shape, history)?;
    Ok((body, entries))
}

fn loft_subentities(
    (doc, feat): (DocumentGuid, FeatureId),
    (first, last, sources): ([u64; 2], [u64; 2], &[u64]),
    shape: &Shape,
    topo: LoftTopology,
) -> Result<NamedPairs, String> {
    let (faces, edges) = match topo {
        LoftTopology::Solid { caps, wall } => {
            loft_solid_faces_edges((doc, feat), (first, last, sources), shape, caps, wall)?
        }
        LoftTopology::Surface { trims, wall } => {
            loft_surface_faces_edges((doc, feat), (first, last, sources), shape, trims, wall)?
        }
    };
    let verts = incident_names(doc, feat, shape, ShapeEnum::Vertex, 3, &edges)?;
    Ok(faces.into_iter().chain(edges).chain(verts).collect())
}

fn loft_solid_faces_edges(
    (doc, feat): (DocumentGuid, FeatureId),
    (first, last, sources): ([u64; 2], [u64; 2], &[u64]),
    shape: &Shape,
    [start, end]: [Shape; 2],
    wall: Shape,
) -> Result<(NamedPairs, NamedPairs), String> {
    let faces = vec![
        (loft_name(doc, feat, 1, "start", &first)?, start),
        (loft_name(doc, feat, 1, "end", &last)?, end),
        (loft_name(doc, feat, 1, "side", sources)?, wall),
    ];
    let edges = incident_names(doc, feat, shape, ShapeEnum::Edge, 2, &faces)?;
    Ok((faces, edges))
}

fn loft_surface_faces_edges(
    (doc, feat): (DocumentGuid, FeatureId),
    (first, last, sources): ([u64; 2], [u64; 2], &[u64]),
    shape: &Shape,
    [start, end]: [Shape; 2],
    wall: Shape,
) -> Result<(NamedPairs, NamedPairs), String> {
    let faces = vec![(loft_name(doc, feat, 1, "side", sources)?, wall)];
    let trims = [
        (loft_name(doc, feat, 2, "start", &first)?, start),
        (loft_name(doc, feat, 2, "end", &last)?, end),
    ];
    let edges = name_open_shell_edges(shape, trims, &|k, r| loft_name(doc, feat, k, r, sources))?;
    Ok((faces, edges))
}

fn loft_source_ids(
    first: [u64; 2],
    last: [u64; 2],
    center_line: Option<SketchLoftCenterLine>,
) -> Vec<u64> {
    let mut sources = vec![first[0], first[1], last[0], last[1]];
    if let Some(path) = center_line {
        sources.extend([path.sketch.0, path.line.0]);
    }
    sources
}

fn loft_name(
    document: DocumentGuid,
    feature: FeatureId,
    kind: u32,
    role: &str,
    ids: &[u64],
) -> Result<Vec<u8>, String> {
    SemanticReferenceName::new(document, feature.0, kind, "loft", role, ids)?.encode()
}

type NamedPairs = Vec<(Vec<u8>, Shape)>;
