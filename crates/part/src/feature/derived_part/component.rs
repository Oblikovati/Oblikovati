// SPDX-License-Identifier: GPL-2.0-only
//! The component of an assembly that a derived body comes from, and the details that it loses
//! (#4433).

use crate::{
    eval_source::PartEvalSnapshot,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        sketch_prism::{PrismBoolean, SketchPrismDefinition, SketchPrismExtent},
        work_geometry::DatumLength,
    },
    tolerances::DIRECTION_TOL,
};
use oblikovati_foundation::{FeatureReadFootprint, FeatureReadKey};
use std::collections::BTreeSet;

/// One component of a simplified assembly.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DerivedComponent {
    /// The file of the assembly.
    pub assembly: String,
    /// The path of names from the assembly to the component.
    pub occurrence: String,
    /// The place in the assembly: a matrix of 4 rows, with lengths in centimeters.
    pub placement: [f64; 16],
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<RemovedDetail>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub fill_voids: bool,
}

/// The features of one kind that the component loses.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RemovedDetail {
    pub kind: DetailKind,
    /// Only the features up to this size; without it, all of them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_cm: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DetailKind {
    Hole,
    Fillet,
    Chamfer,
    /// An extrusion that cuts to a depth.
    Pocket,
    Emboss,
    /// An extrusion that cuts through all.
    Tunnel,
}

impl DerivedComponent {
    fn validate_names(&self) -> Result<(), String> {
        for (field, text) in [
            ("assembly", &self.assembly),
            ("occurrence", &self.occurrence),
        ] {
            if text.trim().is_empty() || text.contains('\0') {
                return Err(format!(
                    "derived component {field} {text:?}: expected a name"
                ));
            }
        }
        Ok(())
    }

    pub(super) fn validate(&self) -> Result<(), String> {
        self.validate_names()?;
        if self.placement.iter().any(|cell| !cell.is_finite()) {
            let cells = self.placement;
            return Err(format!(
                "derived component placement {cells:?}: expected finite numbers"
            ));
        }
        let sizes = self.removed.iter().filter_map(|detail| detail.max_cm);
        match sizes
            .into_iter()
            .find(|max| !(max.is_finite() && *max > 0.0))
        {
            Some(max) => Err(format!(
                "derived component detail size {max} cm: expected a positive length"
            )),
            None => Ok(()),
        }
    }
}

impl RemovedDetail {
    /// A feature without a fixed size, for example a cut to a face, is not in a range.
    fn covers(self, kind: DetailKind, size: Option<f64>) -> bool {
        let is_in_range = |max: f64| size.is_some_and(|size| size <= max + DIRECTION_TOL);
        self.kind == kind && self.max_cm.is_none_or(is_in_range)
    }
}

fn removed_feature_ids(
    geometry: &crate::feature::FeatureSequence<PartFeatureDefinition>,
    source: &PartEvalSnapshot,
    removed: &[RemovedDetail],
) -> Result<BTreeSet<FeatureId>, String> {
    let mut gone = BTreeSet::new();
    for feature in geometry.features() {
        let def = feature.definition();
        let detail = detail_of(def, source)?;
        let is_removed = detail.is_some_and(|(k, s)| removed.iter().any(|it| it.covers(k, s)));
        if is_removed || works_only_on(def, &gone) {
            let _ = gone.insert(feature.id());
        }
    }
    Ok(gone)
}

/// The source without the details. A feature that only repeats or decorates a removed one goes too,
/// because it has nothing left to work on.
pub(crate) fn without_details(
    source: &PartEvalSnapshot,
    removed: &[RemovedDetail],
) -> Result<PartEvalSnapshot, String> {
    let mut geometry = source.effective_work_geometry();
    for id in removed_feature_ids(&geometry, source, removed)? {
        let _ = geometry
            .set_suppressed(id, true)
            .map_err(|c| c.to_string())?;
    }
    Ok(PartEvalSnapshot {
        work_geometry: geometry,
        // The active member is applied above; a second time it would bring the details back.
        model_states: None,
        ipart_factory: None,
        ..source.clone()
    })
}

type Detail = (DetailKind, Option<f64>);

fn prism_cut_detail(
    prism: &SketchPrismDefinition,
    size: impl Fn(DatumLength) -> Result<f64, String>,
) -> Result<Detail, String> {
    Ok(match prism.extent() {
        Some(SketchPrismExtent::ThroughAll { .. }) => (DetailKind::Tunnel, None),
        Some(_) => (DetailKind::Pocket, None),
        None => (DetailKind::Pocket, Some(depth_of(prism, size)?)),
    })
}

fn detail_of(
    definition: &PartFeatureDefinition,
    source: &PartEvalSnapshot,
) -> Result<Option<Detail>, String> {
    let params = &source.parameters;
    let size = |length: DatumLength| length.resolve(params).map_err(|it| it.to_string());
    Ok(Some(match definition {
        PartFeatureDefinition::Hole(hole) => {
            (DetailKind::Hole, Some(size(hole.recipe().diameter)?))
        }
        PartFeatureDefinition::Fillet(fillet) => (DetailKind::Fillet, Some(size(fillet.radius())?)),
        PartFeatureDefinition::Chamfer(chamfer) => {
            (DetailKind::Chamfer, Some(size(chamfer.distance())?))
        }
        PartFeatureDefinition::SketchEmboss(emboss) => {
            (DetailKind::Emboss, Some(size(emboss.depth())?))
        }
        PartFeatureDefinition::SketchPrism(prism) if is_cut(prism) => {
            prism_cut_detail(prism, size)?
        }
        _ => return Ok(None),
    }))
}

fn is_cut(prism: &SketchPrismDefinition) -> bool {
    prism.boolean_operation() == Some(PrismBoolean::Cut)
}

fn depth_of(
    prism: &SketchPrismDefinition,
    size: impl Fn(DatumLength) -> Result<f64, String>,
) -> Result<f64, String> {
    let mut squares = 0.0;
    for length in prism.displacement() {
        squares += size(length)?.powi(2);
    }
    let second = prism.second_depth().map_or(Ok(0.0), size)?;
    Ok(squares.sqrt() + second)
}

fn works_only_on(definition: &PartFeatureDefinition, gone: &BTreeSet<FeatureId>) -> bool {
    let sources = match definition {
        PartFeatureDefinition::RectangularPattern(it) => &it.recipe().sources,
        PartFeatureDefinition::CircularPattern(it) => &it.recipe().sources,
        PartFeatureDefinition::SketchDrivenPattern(it) => &it.recipe().sources,
        PartFeatureDefinition::Mirror(it) => &it.recipe().sources,
        PartFeatureDefinition::Thread(thread) => return reads_any(&thread.reads(), gone),
        _ => return false,
    };
    !sources.is_empty() && sources.iter().all(|source| gone.contains(source))
}

fn reads_any(reads: &FeatureReadFootprint, gone: &BTreeSet<FeatureId>) -> bool {
    let mut keys = reads.keys.iter();
    keys.any(|key| matches!(key, FeatureReadKey::Feature(id) if gone.contains(id)))
}
