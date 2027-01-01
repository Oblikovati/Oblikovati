// SPDX-License-Identifier: GPL-2.0-only
//! The attached points of blend curves, and the arguments that change the continuity of one or that
//! free it: Constraint Continuity and Detach Constraint (#4405).

use super::{super::curve_kept::settings_of, master::own_ends, refused};
use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{CurveSnapRecipe, SurfacingFeatureDefinition, SurfacingGeometryRef},
    },
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const SNAPS: [&str; 2] = ["startSnap", "endSnap"];
const BLEND_CONTINUITY: [&str; 2] = ["continuityA", "continuityB"];

/// What holds the point.
#[derive(Clone, Debug, PartialEq)]
enum Holder {
    /// A curve of a blend between two curves. Such a blend has no free end.
    Blend,
    /// The attachment of a curve through points, with the arguments of it and the points.
    Snap {
        snap: Result<Value, String>,
        points: Value,
    },
}

impl Holder {
    fn of(snap: Result<Value, String>, points: &[[f64; 3]]) -> Self {
        let points = json!(points);
        Self::Snap { snap, points }
    }
}

/// One attached end point of a blend curve.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendAttachment {
    feature: u64,
    end: usize,
    at: [f64; 3],
    holder: Holder,
}

impl PartDocument {
    /// The attached end points of the blend curves among the features `shown`.
    ///
    /// # Example
    /// `let attached = part.blend_attachments(&[7].into())?;`
    pub fn blend_attachments(
        &self,
        shown: &BTreeSet<u64>,
    ) -> Result<Vec<BlendAttachment>, DomainError> {
        let blends = self.blend_handles(shown)?.into_iter();
        let blends = blends.map(|handle| BlendAttachment {
            feature: handle.feature(),
            end: usize::from(!handle.is_start()),
            at: handle.at(),
            holder: Holder::Blend,
        });
        let mut attached: Vec<_> = blends.collect();
        for feature in shown {
            attached.extend(self.snapped_ends(*feature)?);
        }
        Ok(attached)
    }

    /// The attached end point with the smallest `gap` of at most `reach`.
    ///
    /// # Example
    /// `let attached = part.nearest_attachment(&[7].into(), pixels_to, 8.0)?;`
    pub fn nearest_attachment(
        &self,
        shown: &BTreeSet<u64>,
        gap: impl Fn([f64; 3]) -> f64,
        reach: f64,
    ) -> Result<BlendAttachment, DomainError> {
        let attached = self.blend_attachments(shown)?.into_iter();
        let near = attached.map(|point| (gap(point.at), point));
        let near = near.filter(|(gap, _)| *gap <= reach);
        let nearest = near.min_by(|a, b| a.0.total_cmp(&b.0));
        nearest
            .map(|(_, point)| point)
            .ok_or_else(|| refused("nothing to change; expected an attached blend point"))
    }

    fn snapped_ends(&self, feature: u64) -> Result<Vec<BlendAttachment>, DomainError> {
        let Some(points) = self.blend_points(feature)? else {
            return Ok(Vec::new());
        };
        let found = self.features().get(FeatureId(feature));
        let Ok(PartFeatureDefinition::Surfacing(curve)) = found.map(|it| it.definition()) else {
            return Ok(Vec::new());
        };
        Ok(attached_ends(feature, curve, points.points()))
    }
}

fn attached_ends(
    feature: u64,
    curve: &SurfacingFeatureDefinition,
    points: &[[f64; 3]],
) -> Vec<BlendAttachment> {
    let ends = curve.curve_edit_recipe().map_or([None; 2], own_ends);
    let attached = ends.into_iter().enumerate().filter_map(|(end, snap)| {
        let holder = Holder::of(snap_arguments(curve, snap?), points);
        let at = points[[0, points.len() - 1][end]];
        Some(BlendAttachment {
            feature,
            end,
            at,
            holder,
        })
    });
    attached.collect()
}

/// The attachment as the API takes it, thus an edit can change one field of it.
fn snap_arguments(
    curve: &SurfacingFeatureDefinition,
    snap: CurveSnapRecipe,
) -> Result<Value, String> {
    let targets = &curve.input_refs().sketch_curve_refs;
    let target = targets.get(snap.target_ref_index);
    let mut arguments = settings_of(snap);
    arguments["target"] = target
        .and_then(edge_argument)
        .ok_or_else(|| format!("expected an attachment to a curve or an edge, got {target:?}"))?;
    Ok(arguments)
}

fn edge_argument(target: &SurfacingGeometryRef) -> Option<Value> {
    let SurfacingGeometryRef::ModelEdge {
        reference_key,
        feature_id,
        ..
    } = target
    else {
        return None;
    };
    let key = reference_key
        .as_ref()
        .map(|key| json!({ "referenceKey": key }));
    key.or_else(|| feature_id.map(|id| json!({ "featureId": id.0 })))
}

impl BlendAttachment {
    /// The feature of the blend curve. Example: `let feature = attached.feature();`
    pub fn feature(&self) -> u64 {
        self.feature
    }

    /// The place of the point (cm). Example: `let place = attached.at();`
    pub fn at(&self) -> [f64; 3] {
        self.at
    }

    /// The arguments that give the point the `continuity` "g0", "g1", "g2", or "g3".
    ///
    /// # Example
    /// `let args = attached.with_continuity("g2")?;`
    pub fn with_continuity(&self, continuity: &str) -> Result<Value, DomainError> {
        match &self.holder {
            Holder::Blend => Ok(json!({ BLEND_CONTINUITY[self.end]: continuity })),
            Holder::Snap { snap, .. } => {
                let mut snap = snap.clone().map_err(|cause| refused(&cause))?;
                snap["continuity"] = json!(continuity);
                Ok(json!({ SNAPS[self.end]: snap }))
            }
        }
    }

    /// The arguments that free the point. It keeps its place, and the curve can change its shape.
    ///
    /// # Example
    /// `let args = attached.detached()?;`
    pub fn detached(&self) -> Result<Value, DomainError> {
        match &self.holder {
            Holder::Blend => Err(refused(
                "a blend between two curves has no free end; expected a curve through points",
            )),
            Holder::Snap { points, .. } => Ok(json!({ "points": points, SNAPS[self.end]: null })),
        }
    }
}

#[cfg(test)]
#[path = "attachment_tests.rs"]
mod tests;
