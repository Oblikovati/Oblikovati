// SPDX-License-Identifier: GPL-2.0-only
//! Blend Pt Make Master: two curves share a blend point, and the point of one curve follows the
//! other one. The change turns this around, and it keeps both shapes (#4405).

use super::{BlendPoints, refused};
use crate::{
    document::PartDocument,
    feature::{
        FeatureId, FeatureReadKey,
        part::PartFeatureDefinition,
        surfacing_feature::{CurveEditRecipe, CurveSnapAt, CurveSnapRecipe},
    },
    surfacing::ContinuityOrder,
};
use oblikovati_foundation::DomainError;
use serde_json::{Value, json};
use std::collections::BTreeSet;

const SNAPS: [&str; 2] = ["startSnap", "endSnap"];
const AT: [&str; 2] = ["start", "end"];

/// The three changes of the features, in this order. Together they are one step for the user.
#[derive(Clone, Debug, PartialEq)]
pub struct MasterChange {
    /// The curve that followed, and its new arguments.
    pub freed: (u64, Value),
    /// The feature that must come at a new place in the history, thus no curve reads a later one.
    pub moved: (u64, usize),
    /// The curve that was the master, and its new arguments.
    pub attached: (u64, Value),
}

/// The end of a blend curve that follows a different curve.
#[derive(Clone, Copy, Debug)]
struct Link {
    follower: u64,
    end: usize,
    master: u64,
    snap: CurveSnapRecipe,
}

impl PartDocument {
    /// The changes that make the follower at the blend point `(feature, index)` the master.
    ///
    /// # Example
    /// `let change = part.master_change(&[7, 9].into(), (7, 3))?;`
    pub fn master_change(
        &self,
        shown: &BTreeSet<u64>,
        point: (u64, usize),
    ) -> Result<MasterChange, DomainError> {
        self.find_master_change(shown, point)
            .map_err(|cause| refused(&cause))
    }

    fn find_master_change(
        &self,
        shown: &BTreeSet<u64>,
        point: (u64, usize),
    ) -> Result<MasterChange, String> {
        let links = shown.iter().flat_map(|feature| self.links(*feature));
        let mut at_point = Vec::new();
        for link in links {
            if self.has_point(&link, point)? {
                at_point.push(link);
            }
        }
        let [link] = at_point.as_slice() else {
            return Err(format!(
                "expected a point of a curve that follows one other blend curve, got {} that follow",
                at_point.len()
            ));
        };
        self.reversed(link)
    }

    fn links(&self, feature: u64) -> Vec<Link> {
        let found = self.features().get(FeatureId(feature));
        let Ok(PartFeatureDefinition::Surfacing(surface)) = found.map(|it| it.definition()) else {
            return Vec::new();
        };
        let ends = surface.curve_edit_recipe().map_or([None; 2], own_ends);
        let refs = &surface.input_refs().sketch_curve_refs;
        let link = |(end, snap): (usize, Option<CurveSnapRecipe>)| {
            let snap = snap?;
            Some(Link {
                follower: feature,
                end,
                master: refs.get(snap.target_ref_index)?.bound_feature_id()?.0,
                snap,
            })
        };
        ends.into_iter().enumerate().filter_map(link).collect()
    }

    /// The link is at the point when the point is the end of the follower or of the master.
    fn has_point(&self, link: &Link, (feature, index): (u64, usize)) -> Result<bool, String> {
        let end = match feature {
            it if it == link.follower => Some(link.end),
            it if it == link.master => master_end(link.snap),
            _ => None,
        };
        let Some(end) = end else {
            return Ok(false);
        };
        let last = self.curve_points(feature)?.points().len() - 1;
        Ok(index == [0, last][end])
    }

    fn curve_points(&self, feature: u64) -> Result<BlendPoints, String> {
        let points = self.blend_points(feature);
        let points = points.map_err(|cause| cause.to_string())?;
        points.ok_or_else(|| format!("expected a blend curve, got the feature {feature}"))
    }

    fn reversed(&self, link: &Link) -> Result<MasterChange, String> {
        let master_end = self.require_reversible(link)?;
        let points = self.curve_points(link.follower)?;
        let snap = json!({ "target": { "featureId": link.follower }, "at": AT[link.end] });
        Ok(MasterChange {
            freed: (
                link.follower,
                json!({ "points": points.points(), SNAPS[link.end]: null }),
            ),
            moved: self.new_place(link)?,
            attached: (link.master, json!({ SNAPS[master_end]: snap })),
        })
    }

    /// The end of the master that the follower holds afterwards.
    fn require_reversible(&self, link: &Link) -> Result<usize, String> {
        if link.snap.continuity != ContinuityOrder::G0Position {
            let continuity = link.snap.continuity;
            return Err(format!(
                "both curves keep their shapes only with G0 at the shared point, got {continuity:?}"
            ));
        }
        let end = master_end(link.snap).ok_or(
            "the point is inside the other curve; expected a point at an end of both curves",
        )?;
        if self.curve_points(link.master)?.is_attached[end] {
            return Err("the master is attached to one more curve; detach it there first".into());
        }
        let others = self.links(link.follower).into_iter();
        let mut others = others.filter(|other| other.end != link.end);
        match others.any(|other| other.master == link.master) {
            true => Err("both ends follow the same curve; detach the other end first".into()),
            false => Ok(end),
        }
    }

    /// The master goes directly behind the follower. When a feature between them reads the master,
    /// the follower goes directly before the master.
    fn new_place(&self, link: &Link) -> Result<(u64, usize), String> {
        let features = self.features().features();
        let place = |id: u64| {
            let found = features.iter().position(|it| it.id().0 == id);
            found.ok_or_else(|| format!("expected the feature {id} in the part"))
        };
        let (master, follower) = (place(link.master)?, place(link.follower)?);
        let key = FeatureReadKey::Feature(FeatureId(link.master));
        let between = features.iter().take(follower).skip(master + 1);
        let is_free = !between
            .into_iter()
            .any(|it| it.reads().keys().contains(&key));
        Ok(match is_free {
            true => (link.master, follower),
            false => (link.follower, master),
        })
    }
}

pub(super) fn own_ends(recipe: &CurveEditRecipe) -> [Option<CurveSnapRecipe>; 2] {
    match recipe {
        CurveEditRecipe::Snapped {
            is_edit_point: true,
            start_snap,
            end_snap,
            ..
        } => [*start_snap, *end_snap],
        _ => [None; 2],
    }
}

/// The end of the other curve that the attachment is at; `None` inside that curve.
fn master_end(snap: CurveSnapRecipe) -> Option<usize> {
    match snap.at {
        CurveSnapAt::Start => Some(0),
        CurveSnapAt::End => Some(1),
        CurveSnapAt::Param(_) => None,
    }
}

#[cfg(test)]
#[path = "master_tests.rs"]
mod tests;
