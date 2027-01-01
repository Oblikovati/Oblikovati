// SPDX-License-Identifier: GPL-2.0-only
//! Name an extruded surface from the sketch curves that made it (#4432).
use super::{
    result_names::require_unique,
    section_body::{SectionBodyTarget, bind_named_faces_and_edges_section_body},
    *,
};
use crate::identity::SemanticReferenceName;
use crate::kernel::profile_sheet::{ProfileSheet, SourcedShape};

const NAMESPACE: &str = "surface-extrude";
const FACE: u32 = 1;
const EDGE: u32 = 2;
const BODY: u32 = 4;

/// The feature and the sketch that all names of one surface start from.
struct SheetNames {
    document: DocumentGuid,
    feature: FeatureId,
    sketch: u64,
}

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_profile_sheet(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        sketch: u64,
        sheet: ProfileSheet,
    ) -> Result<Self, String> {
        let names = SheetNames::new(document, feature, sketch);
        let faces = names.named(FACE, "side", sheet.faces)?;
        let edges = names.edges(sheet.trims, sheet.sides)?;
        require_unique(&faces)?;
        require_unique(&edges)?;
        let (body, context) = (names.key(BODY, "body", &[])?, (history, document, feature));
        let (resolution, achieved) = (sheet.resolution, Some(sheet.achieved));
        let target = SectionBodyTarget::new(context, body, sheet.shell, resolution, achieved);
        bind_named_faces_and_edges_section_body(target, faces, edges)
    }

    /// The name of the face that `curve` of `sketch` makes in the extruded surface `feature`.
    ///
    /// # Example
    /// `BlendNamedTopology::profile_sheet_face_key(document, FeatureId(1), sketch, curve)?`
    pub(crate) fn profile_sheet_face_key(
        document: DocumentGuid,
        feature: FeatureId,
        sketch: u64,
        curve: u64,
    ) -> Result<Vec<u8>, String> {
        SheetNames::new(document, feature, sketch).key(FACE, "side", &[curve])
    }
}

impl SheetNames {
    fn new(document: DocumentGuid, feature: FeatureId, sketch: u64) -> Self {
        Self {
            document,
            feature,
            sketch,
        }
    }

    fn edges(
        &self,
        [starts, ends]: [Vec<SourcedShape>; 2],
        sides: Vec<SourcedShape>,
    ) -> Result<Vec<(Vec<u8>, Shape)>, String> {
        let mut edges = self.named(EDGE, "start-trim", starts)?;
        edges.extend(self.named(EDGE, "end-trim", ends)?);
        edges.extend(self.named(EDGE, "corner", sides)?);
        Ok(edges)
    }

    fn key(&self, kind: u32, role: &str, sources: &[u64]) -> Result<Vec<u8>, String> {
        let ids = [&[self.sketch], sources].concat();
        let (document, feature) = (self.document, self.feature.0);
        SemanticReferenceName::new(document, feature, kind, NAMESPACE, role, &ids)?.encode()
    }

    fn named(
        &self,
        kind: u32,
        role: &str,
        shapes: Vec<SourcedShape>,
    ) -> Result<Vec<(Vec<u8>, Shape)>, String> {
        let name = |(sources, shape): SourcedShape| Ok((self.key(kind, role, &sources)?, shape));
        shapes.into_iter().map(name).collect()
    }
}
