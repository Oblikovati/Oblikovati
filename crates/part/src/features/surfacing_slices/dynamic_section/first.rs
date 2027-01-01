// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces and the plane with which Dynamic Section and Visual Clip start (#4405).

use super::{
    DynamicSectionConfig, NAME,
    panel::{AXES, DEFAULT_STEP, Vec3, add_section_surface, or_text},
};
use crate::{
    document::PartDocument,
    eval::EvaluatedPart,
    features::wire_helpers::wire_err,
    kernel::{NamedSolid, body_queries::hex_key, shape_bounding_box},
    vec3,
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;

impl EvaluatedPart {
    /// The first settings of the tool: one plane across X through the middle of the surfaces. They
    /// are the selected `faces`, or each visible body when the user selected none. The settings of
    /// `draft` stay. A part without a visible body gives them without a surface.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    /// let first = evaluated.first_dynamic_section(&doc, &[], Default::default()).unwrap();
    /// assert!(first.surfaces.is_none(), "the part is empty");
    /// ```
    pub fn first_dynamic_section(
        &self,
        doc: &PartDocument,
        faces: &[String],
        draft: DynamicSectionConfig,
    ) -> Result<DynamicSectionConfig, DomainError> {
        let Some((bodies, middle)) = self.visible_bodies(doc)? else {
            return Ok(draft);
        };
        let mut config = started(draft, bodies, middle);
        let mut add = |face: &String| add_section_surface(&mut config, face);
        faces.iter().for_each(&mut add);
        Ok(config)
    }

    fn visible_bodies(
        &self,
        doc: &PartDocument,
    ) -> Result<Option<(Vec<SurfacingEntityRef>, Vec3)>, DomainError> {
        let (mut keys, mut limits) = (Vec::new(), [f64::MAX, f64::MIN].map(|end| [end; 3]));
        for body in self.evaluation().ordered_bodies() {
            let read = self.key_and_limits(body);
            let (key, own) = read.map_err(|cause| wire_err(NAME, cause))?;
            if doc.body_visible(&key) {
                keys.push(body_reference(key));
                limits = joined(limits, own);
            }
        }
        let middle = vec3::scale(vec3::add(limits[0], limits[1]), 0.5);
        Ok((!keys.is_empty()).then_some((keys, middle)))
    }

    pub(super) fn key_and_limits(&self, body: &NamedSolid) -> Result<(String, [f64; 6]), String> {
        let (scope, document) = (self.scope(), self.document_guid());
        let key = hex_key(body.body_reference_key(scope, document)?);
        Ok((
            key,
            shape_bounding_box(body.native_shape(scope, document)?)?,
        ))
    }
}

pub(super) fn joined([low, high]: [Vec3; 2], own: [f64; 6]) -> [Vec3; 2] {
    [
        [0, 1, 2].map(|axis| low[axis].min(own[axis])),
        [0, 1, 2].map(|axis| high[axis].max(own[axis + 3])),
    ]
}

/// The settings of `draft` for `bodies`. A value that the user gave stays.
fn started(
    draft: DynamicSectionConfig,
    bodies: Vec<SurfacingEntityRef>,
    middle: Vec3,
) -> DynamicSectionConfig {
    let mut config = DynamicSectionConfig {
        surfaces: Some(bodies),
        step_size: or_text(&draft.step_size, DEFAULT_STEP),
        ..draft
    };
    if config.plane_ref.is_empty() {
        config.normal.get_or_insert_with(|| AXES[0].1.to_vec());
        config.origin.get_or_insert_with(|| middle.to_vec());
    }
    config
}

pub(super) fn body_reference(body_key: String) -> SurfacingEntityRef {
    SurfacingEntityRef {
        body_key,
        ..Default::default()
    }
}
