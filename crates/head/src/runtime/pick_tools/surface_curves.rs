// SPDX-License-Identifier: GPL-2.0-only
//! Pick Curve on Surface: the curves that are on a surface, and the segments of a trim (#4405).

use super::{
    BodyKind,
    bodies::body_item,
    groups::PICK_RADIUS_PIXELS,
    kinds::{CURVE_ON_SURFACE, VISUAL_CURVE},
    options::{GEOMETRY, VISUAL},
    pixel_window::{Pixel, PixelWindow, gap_to_line},
};
use crate::runtime::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn surface_curve_at(&mut self, at: Pixel) -> Result<Vec<String>, String> {
        let mut nearest: Option<(f64, String)> = None;
        for item in self.curves_on_surfaces()? {
            let lines = self.pixel_lines(&item)?.into_iter();
            let gap = lines
                .map(|line| gap_to_line(at, line))
                .fold(f64::INFINITY, f64::min);
            if nearest.as_ref().is_none_or(|(known, _)| gap < *known) {
                nearest = Some((gap, item));
            }
        }
        let hit = nearest.filter(|(gap, _)| *gap <= PICK_RADIUS_PIXELS);
        Ok(hit.map(|(_, item)| item).into_iter().collect())
    }

    pub(super) fn surface_curves_in(&mut self, window: PixelWindow) -> Result<Vec<String>, String> {
        let mut found = Vec::new();
        for item in self.curves_on_surfaces()? {
            if window.takes(&self.pixel_lines(&item)?) {
                found.push(item);
            }
        }
        Ok(found)
    }

    /// Visual curves only show a place. All other curves, and the sides of a trimmed surface, are
    /// a part of the geometry.
    fn curves_on_surfaces(&mut self) -> Result<Vec<String>, String> {
        let options = &self.frame.pick_tools.options;
        let [visual, geometry] = [VISUAL, GEOMETRY].map(|name| options.is_on(name));
        let kinds = self.feature_kinds()?;
        let mut items = Vec::new();
        for body in self.bodies_of(BodyKind::Normal)? {
            match kinds.get(&body.feature_id).map(String::as_str) {
                Some(VISUAL_CURVE) => items.extend(visual.then(|| body_item(&body))),
                Some(CURVE_ON_SURFACE) => items.extend(geometry.then(|| body_item(&body))),
                _ if geometry && body.kind == "surface" => {
                    items.extend(self.trim_segments(&body)?);
                }
                _ => {}
            }
        }
        Ok(super::groups::without_repeats(items))
    }
}
