// SPDX-License-Identifier: GPL-2.0-only
//! The settings of the dynamic section in the part document, and their limits (#4405).

use super::{
    super::{contour, source_args::SourceArgs},
    DEFAULT_SAMPLES, DynamicSectionConfig, NAME,
};
use crate::{
    document::PartDocument, feature::surfacing_feature::SectionPlanes,
    features::wire_helpers::wire_err,
};
use oblikovati_foundation::DomainError;
use serde_json::Value;
use std::ops::RangeInclusive;

const PLANES: RangeInclusive<usize> = 1..=1000;
const SAMPLES: RangeInclusive<usize> = 2..=1000;

/// The lines that show the curvature of the sections.
pub(super) struct CombSettings {
    pub(super) scale: f64,
    pub(super) samples: usize,
    pub(super) is_shown: bool,
}

/// The settings with the usual values in the empty places.
pub(super) struct SectionSettings {
    pub(super) planes: SectionPlanes,
    pub(super) comb: CombSettings,
    /// The distance of the clip plane from the first plane, when the view has a clip.
    pub(super) clip_offset: Option<f64>,
}

impl SectionSettings {
    pub(super) fn read(
        doc: &PartDocument,
        config: &DynamicSectionConfig,
    ) -> Result<Self, DomainError> {
        let args = arguments(config)?;
        let source = SourceArgs {
            args: &args,
            kind: NAME,
        };
        require_surface(source, config)?;
        let offset = || source.length_or(doc, "clipOffset", 0.0);
        Ok(Self {
            planes: section_planes(doc, source)?,
            comb: comb_settings(source, config)?,
            clip_offset: config.visual_clip.then(offset).transpose()?,
        })
    }
}

fn comb_settings(
    source: SourceArgs<'_>,
    config: &DynamicSectionConfig,
) -> Result<CombSettings, DomainError> {
    Ok(CombSettings {
        scale: comb_scale(source)?,
        samples: comb_samples(source)?,
        is_shown: config.show_comb.as_deref().copied().unwrap_or(true),
    })
}

fn require_surface(
    source: SourceArgs<'_>,
    config: &DynamicSectionConfig,
) -> Result<(), DomainError> {
    let refuse = || wire_err(source.label("surfaces"), "one surface or more, got none");
    let has_surface = config.surfaces.iter().flatten().next().is_some();
    has_surface.then_some(()).ok_or_else(refuse)
}

fn section_planes(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<SectionPlanes, DomainError> {
    let planes = contour::planes_of_request(doc, source)?;
    within(source, "planeCount", planes.count, &PLANES)?;
    Ok(planes)
}

fn comb_samples(source: SourceArgs<'_>) -> Result<usize, DomainError> {
    let samples = source.count("curvatureSamples", DEFAULT_SAMPLES)?;
    within(source, "curvatureSamples", samples, &SAMPLES)?;
    Ok(samples)
}

/// The settings as the arguments of a call, because Contour reads its planes from these.
pub(super) fn arguments(config: &DynamicSectionConfig) -> Result<Value, DomainError> {
    serde_json::to_value(config).map_err(|cause| wire_err(NAME, cause))
}

fn within(
    source: SourceArgs<'_>,
    key: &str,
    count: usize,
    limits: &RangeInclusive<usize>,
) -> Result<(), DomainError> {
    let expected = || format!("{} to {}, got {count}", limits.start(), limits.end());
    let refuse = || wire_err(source.label(key), expected());
    limits.contains(&count).then_some(()).ok_or_else(refuse)
}

fn comb_scale(source: SourceArgs<'_>) -> Result<f64, DomainError> {
    let scale = source.number("curvatureScale", 1.0)?;
    let refuse = || {
        let cause = format!("a number of more than zero, got {scale}");
        wire_err(source.label("curvatureScale"), cause)
    };
    (scale.is_finite() && scale > 0.0)
        .then_some(scale)
        .ok_or_else(refuse)
}

impl PartDocument {
    /// The settings of the dynamic section, or `None` when the part shows none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.dynamic_section().is_none());
    /// ```
    pub fn dynamic_section(&self) -> Option<&DynamicSectionConfig> {
        self.extras.dynamic_section.as_ref()
    }

    /// Show the sections of `config`, or no sections. Settings out of their limits change nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_api::wire::DynamicSectionConfig;
    /// use oblikovati_part::{PartDocument};
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let no_surface = DynamicSectionConfig::default();
    /// assert!(doc.set_dynamic_section(Some(no_surface)).is_err());
    /// ```
    pub fn set_dynamic_section(
        &mut self,
        config: Option<DynamicSectionConfig>,
    ) -> Result<(), DomainError> {
        if let Some(config) = &config {
            SectionSettings::read(self, config)?;
        }
        if self.extras.dynamic_section != config {
            self.extras.dynamic_section = config;
            self.bump_generation();
        }
        Ok(())
    }
}
