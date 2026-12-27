// SPDX-License-Identifier: GPL-2.0-only
//! Bind the trims of a single periodic profile independently of shell traversal order.
use super::super::section_body::{
    SectionBodyTarget, bind_named_faces_and_edges_section_body, name_open_shell_edges,
};
use super::*;
use crate::kernel::sweep::SurfaceSweepCandidate;

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_surface_sweep(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        sketches: [u64; 2],
        cand: SurfaceSweepCandidate,
    ) -> Result<Self, String> {
        let [(SweepFaceRole::Side { profile, path }, face)] = cand.faces() else {
            return Err("named surface Sweep requires a single swept face".into());
        };
        let sources = [sketches[0], sketches[1], profile.0, path.0];
        let (body, faces, edges) = surface_sweep_entries(document, feature, &sources, face, &cand)?;
        let target = SectionBodyTarget {
            history,
            document,
            feature,
            body,
            shape: cand.shell().clone(),
            resolution: cand.resolution,
            achieved: Some(cand.achieved_tolerance()),
        };
        bind_named_faces_and_edges_section_body(target, faces, edges)
    }
}

type SweepEntries = (Vec<u8>, Vec<(Vec<u8>, Shape)>, Vec<(Vec<u8>, Shape)>);

fn surface_sweep_entries(
    doc: DocumentGuid,
    feat: FeatureId,
    sources: &[u64; 4],
    face: &Shape,
    cand: &SurfaceSweepCandidate,
) -> Result<SweepEntries, String> {
    let name = |kind: u32, role: &str| {
        SemanticReferenceName::new(doc, feat.0, kind, "surface-sweep", role, sources)?.encode()
    };
    let faces = vec![(name(1, "side")?, face.clone())];
    let trims = named_trims(cand.trims(), &name)?;
    let edges = name_open_shell_edges(cand.shell(), trims, &name)?;
    Ok((name(4, "body")?, faces, edges))
}

fn named_trims(
    [start, end]: &[Shape; 2],
    name: &impl Fn(u32, &str) -> Result<Vec<u8>, String>,
) -> Result<[(Vec<u8>, Shape); 2], String> {
    let edge = |wire| {
        let edges = shapes(wire, ShapeEnum::Edge)?;
        let [edge] = edges
            .try_into()
            .map_err(|_| "surface Sweep trim requires a single edge")?;
        Ok::<Shape, String>(edge)
    };
    Ok([
        (name(2, "start")?, edge(start)?),
        (name(2, "end")?, edge(end)?),
    ])
}
