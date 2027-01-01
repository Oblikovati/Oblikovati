// SPDX-License-Identifier: GPL-2.0-only
//! Add Points: each click adds one point after an end of the active curve (#4405).
use super::{BodyInfo, CurveWork, DesktopRuntime, is_curve};
use crate::runtime::blend_curve_tools::front_part;
use oblikovati_foundation::Vec3;
use oblikovati_workspace::DocumentFiles;

const NO_CURVE: &str = "No active curve to add points to.";

/// The feature of the active curve, and the end that the user chose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ExtendedCurve {
    feature: u64,
    at_start: Option<bool>,
}

fn starts_near(ends: [[f64; 3]; 2], at: [f64; 3]) -> bool {
    let [start, end] = ends.map(|end| Vec3::dist(end, at));
    start < end
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The active curve is the selected one, or the last visible one that the user made.
    pub(super) fn start_add_points(&mut self, picked: Option<&BodyInfo>) -> Result<(), String> {
        let feature = match picked {
            Some(body) => Some(body.feature_id),
            None => {
                let bodies = self.listed_bodies()?;
                let mut curves = bodies.iter().filter(|body| body.visible && is_curve(body));
                curves.next_back().map(|body| body.feature_id)
            }
        };
        let Some(feature) = feature else {
            self.report_add_points(NO_CURVE);
            return Ok(());
        };
        match front_part!(self)?.extendable_ends(feature) {
            Ok(_) => self.extend_curve(feature, None),
            Err(reason) => self.report_add_points(&reason),
        }
        Ok(())
    }

    fn report_add_points(&mut self, text: &str) {
        self.status_message = format!("{}: {text}", CurveWork::AddPoints.name());
    }

    fn extend_curve(&mut self, feature: u64, at_start: Option<bool>) {
        self.frame.curve_tools.extended = Some(ExtendedCurve { feature, at_start });
        self.status_message = CurveWork::AddPoints.request();
    }

    /// A click on a curve makes it the active one, and a click beside all curves adds a point.
    pub(super) fn add_point_at(&mut self, pixel: [i32; 2]) -> Result<(), String> {
        let clicked = self.edge_item_at(pixel)?;
        if let Some((_, body)) = clicked.filter(|(_, body)| is_curve(body)) {
            return self.choose_extended_end(body.feature_id, pixel);
        }
        let active = self.frame.curve_tools.extended.ok_or(NO_CURVE)?;
        let at = self.place_in_working_plane(pixel)?;
        let ends = front_part!(self)?.extendable_ends(active.feature)?;
        let at_start = active.at_start.unwrap_or_else(|| starts_near(ends, at));
        let args = front_part!(self)?.extended_curve(active.feature, at_start, at)?;
        self.edit_curve_feature(active.feature, &args)?;
        self.extend_curve(active.feature, Some(at_start));
        Ok(())
    }

    /// The end that is nearest to the click takes the new points.
    fn choose_extended_end(&mut self, feature: u64, pixel: [i32; 2]) -> Result<(), String> {
        let ends = front_part!(self)?.extendable_ends(feature)?;
        let [start, end] = ends.map(|end| self.pixels_to(end, pixel));
        self.extend_curve(feature, Some(start < end));
        Ok(())
    }
}
