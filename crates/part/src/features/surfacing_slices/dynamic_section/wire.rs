// SPDX-License-Identifier: GPL-2.0-only
//! `dynamicSection.get`, `dynamicSection.set`, and `dynamicSection.clear` (#4405).

use super::ShownDynamicSection;
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    features::wire_ext::{decode_json, encode_json},
};
use oblikovati_api::wire::{
    DynamicSectionCurve, DynamicSectionSetArgs, DynamicSectionState, METHOD_DYNAMIC_SECTION_CLEAR,
    METHOD_DYNAMIC_SECTION_GET, METHOD_DYNAMIC_SECTION_SET,
};
use oblikovati_foundation::DomainError;

/// Answer a method of the dynamic section; `None` for each other method.
pub(crate) fn try_dispatch_dynamic_section(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    let changed = match method {
        METHOD_DYNAMIC_SECTION_GET => Ok(()),
        METHOD_DYNAMIC_SECTION_SET => set(doc, eval, json),
        METHOD_DYNAMIC_SECTION_CLEAR => doc.set_dynamic_section(None),
        _ => return None,
    };
    Some(changed.and_then(|()| encode_json(&state(doc, eval)?)))
}

/// A surface that the part does not have must not replace the current settings.
fn set(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<(), DomainError> {
    let args: DynamicSectionSetArgs = decode_json(METHOD_DYNAMIC_SECTION_SET, json)?;
    let config = args.dynamic_section_config;
    eval.evaluate(doc)?.dynamic_section(doc, &config)?;
    doc.set_dynamic_section(Some(config))
}

fn state(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<DynamicSectionState, DomainError> {
    let Some(config) = doc.dynamic_section().cloned() else {
        return Ok(DynamicSectionState::default());
    };
    let shown = eval.evaluate(doc)?.dynamic_section(doc, &config)?;
    Ok(DynamicSectionState {
        active: true,
        dynamic_section_config: config,
        curves: Some(curves(&shown)),
    })
}

fn curves(shown: &ShownDynamicSection) -> Vec<DynamicSectionCurve> {
    let curve = |section: &super::ShownSection| DynamicSectionCurve {
        plane_index: section.plane as i64,
        surface_index: section.surface as i64,
        length: section.length,
        quill_count: section.quills.len() as i64,
        max_curvature: section.max_curvature,
    };
    shown.sections.iter().map(curve).collect()
}
