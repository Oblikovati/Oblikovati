// SPDX-License-Identifier: GPL-2.0-only
//! Name single- and multi-body mirror solid and surface outputs (#4351, #4352).
use super::*;
use crate::identity::SemanticReferenceName;

impl BlendNamedTopology {
    pub(crate) fn from_mirror_solid(
        (history, document): (&DocumentEditHistory, DocumentGuid),
        (feature, output_index): (FeatureId, u64),
        (shape, resolution): (Shape, Option<PrismResolution>),
    ) -> Result<Self, String> {
        Self::from_derived_ordinal(
            history,
            document,
            feature,
            "mirror",
            output_index,
            shape,
            resolution,
        )
    }

    pub(crate) fn from_mirror_preserving_body(
        (history, document): (&DocumentEditHistory, DocumentGuid),
        (feature, output_index): (FeatureId, u64),
        (primary_body, deleted): (Vec<u8>, Vec<Vec<u8>>),
        (shape, resolution): (Shape, Option<PrismResolution>),
    ) -> Result<Self, String> {
        let active_body = mirror_body_key(document, feature, "mirror", output_index)?;
        Self::from_derived_with_bodies(
            history,
            document,
            feature,
            output_index,
            primary_body,
            active_body,
            deleted,
            shape,
            resolution,
        )
    }

    pub(crate) fn from_mirror_shell(
        (history, document): (&DocumentEditHistory, DocumentGuid),
        (feature, output_index): (FeatureId, u64),
        (shape, resolution): (Shape, Option<PrismResolution>),
    ) -> Result<Self, String> {
        let body = mirror_body_key(document, feature, "mirror-surface", output_index)?;
        build_mirror_shell(MirrorShellSpec {
            history,
            document,
            feature,
            output_index,
            primary_body: body.clone(),
            active_body: body,
            deleted: Vec::new(),
            shape,
            resolution,
        })
    }

    pub(crate) fn from_mirror_shell_preserving_body(
        (history, document): (&DocumentEditHistory, DocumentGuid),
        (feature, output_index): (FeatureId, u64),
        (primary_body, deleted): (Vec<u8>, Vec<Vec<u8>>),
        (shape, resolution): (Shape, Option<PrismResolution>),
    ) -> Result<Self, String> {
        let active_body = mirror_body_key(document, feature, "mirror-surface", output_index)?;
        build_mirror_shell(MirrorShellSpec {
            history,
            document,
            feature,
            output_index,
            primary_body,
            active_body,
            deleted,
            shape,
            resolution,
        })
    }
}

struct MirrorShellSpec<'a> {
    history: &'a DocumentEditHistory,
    document: DocumentGuid,
    feature: FeatureId,
    output_index: u64,
    primary_body: Vec<u8>,
    active_body: Vec<u8>,
    deleted: Vec<Vec<u8>>,
    shape: Shape,
    resolution: Option<PrismResolution>,
}

fn mirror_body_key(
    document: DocumentGuid,
    feature: FeatureId,
    tag: &str,
    output_index: u64,
) -> Result<Vec<u8>, String> {
    SemanticReferenceName::new(document, feature.0, 4, tag, "body", &[output_index])?.encode()
}

fn build_mirror_shell(spec: MirrorShellSpec<'_>) -> Result<BlendNamedTopology, String> {
    BlendNamedTopology::from_tagged_shell_with_bodies(
        spec.history,
        spec.document,
        spec.feature,
        "mirror-surface",
        spec.output_index,
        spec.primary_body,
        spec.active_body,
        spec.deleted,
        spec.shape,
        spec.resolution,
    )
}
