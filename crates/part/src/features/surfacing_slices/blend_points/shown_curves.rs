// SPDX-License-Identifier: GPL-2.0-only
//! The blend curves that a view shows, and the change that a click on one of them asks for (#4405).

use super::{BlendPoints, CurvePlace};
use serde_json::Value;

/// The curves with the numbers of their features.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendCurves(pub(super) Vec<(u64, BlendPoints)>);

impl BlendCurves {
    /// Each blend point: its feature, its number on the curve, and its place (cm).
    ///
    /// # Example
    /// `let first = curves.points().next();`
    pub fn points(&self) -> impl Iterator<Item = (u64, usize, [f64; 3])> {
        self.0.iter().flat_map(|(feature, curve)| {
            let points = curve.points().iter().enumerate();
            points.map(|(index, at)| (*feature, index, *at))
        })
    }

    /// The feature and its new arguments, with one more point where the `line` of the view meets a
    /// curve. `gap` tells how far a place is from the click, and `reach` is the largest gap.
    ///
    /// # Example
    /// `let (feature, args) = curves.inserted([eye, view], |at| pixels(at), 8.0)?;`
    pub fn inserted(
        &self,
        line: [[f64; 3]; 2],
        gap: impl Fn([f64; 3]) -> f64,
        reach: f64,
    ) -> Result<(u64, Value), String> {
        let (feature, curve, place) = self.hit(line, gap, reach)?;
        Ok((feature, curve.with_point_on_curve(&place)?))
    }

    /// The feature of the curve that the `line` of the view meets. The arguments are the ones of
    /// [`Self::inserted`].
    ///
    /// # Example
    /// `let feature = curves.curve_at([eye, view], |at| pixels(at), 8.0)?;`
    pub fn curve_at(
        &self,
        line: [[f64; 3]; 2],
        gap: impl Fn([f64; 3]) -> f64,
        reach: f64,
    ) -> Result<u64, String> {
        self.hit(line, gap, reach).map(|(feature, ..)| feature)
    }

    fn hit(
        &self,
        [origin, direction]: [[f64; 3]; 2],
        gap: impl Fn([f64; 3]) -> f64,
        reach: f64,
    ) -> Result<(u64, &BlendPoints, CurvePlace), String> {
        let places = self.0.iter().map(|(feature, curve)| {
            let place = curve.nearest_to_line(origin, direction);
            (gap(place.at), place, (*feature, curve))
        });
        let nearest = places.min_by(|a, b| a.0.total_cmp(&b.0));
        let hit = nearest.filter(|(gap, ..)| *gap <= reach);
        let (_, place, (feature, curve)) = hit.ok_or("expected a click on a blend curve")?;
        Ok((feature, curve, place))
    }

    /// The arguments of the curve `feature` with one more point at `at` after its end point `end`.
    ///
    /// # Example
    /// `let args = curves.extended((7, 3), [14.0, 0.0, 0.0])?;`
    pub fn extended(&self, (feature, end): (u64, usize), at: [f64; 3]) -> Result<Value, String> {
        self.curve(feature)?.with_point_after(end, at)
    }

    /// The arguments of the curve `feature` without the points `removed`.
    ///
    /// # Example
    /// `let args = curves.without(7, &[1])?;`
    pub fn without(&self, feature: u64, removed: &[usize]) -> Result<Value, String> {
        self.curve(feature)?.without(removed)
    }

    fn curve(&self, feature: u64) -> Result<&BlendPoints, String> {
        let mut curves = self.0.iter();
        let found = curves.find(|(id, _)| *id == feature);
        let found = found.map(|(_, curve)| curve);
        found.ok_or_else(|| format!("expected a visible blend curve, got the feature {feature}"))
    }
}
