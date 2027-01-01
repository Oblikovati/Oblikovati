// SPDX-License-Identifier: GPL-2.0-only
//! The color, the line type, and the width of the curves of a 3D sketch (#4430).

use super::entity_style::{api_color, format_line_style, positive_weight, weight_width};
use super::types::{SketchLineStyle, SketchOverlayPalette};
use crate::sketch::SketchEntityId;
use crate::spatial_sketch::SpatialSketch;
use oblikovati_api::types::{OVERRIDE_COLOR_SOURCE, Rgba, SketchEntityFormat};
use std::collections::{BTreeMap, BTreeSet};

/// The curves of one sketch that do not have the usual look.
pub(super) struct SpatialCurveLooks<'a> {
    sketch: &'a SpatialSketch,
    construction: BTreeSet<SketchEntityId>,
    /// The curves that follow the model: copies of edges, and intersections of surfaces.
    linked: BTreeSet<SketchEntityId>,
    formats: BTreeMap<SketchEntityId, &'a SketchEntityFormat>,
}

/// How one curve is drawn.
pub(super) struct SpatialCurveLook {
    pub(super) color: Rgba,
    pub(super) line_style: SketchLineStyle,
    pub(super) width: f64,
}

impl<'a> SpatialCurveLooks<'a> {
    /// Show Format off hides the formats that the user gave.
    pub(super) fn read(sketch: &'a SpatialSketch, formats_hidden: bool) -> Self {
        let formats = sketch.curve_formats().iter().filter(|_| !formats_hidden);
        let linked = linked_curves(sketch);
        // Include Geometry marks its copies as construction, but they are solid lines.
        let construction = &sketch.construction_curves() - &linked;
        Self {
            sketch,
            construction,
            linked,
            formats: formats.map(|it| (it.curve, &it.format)).collect(),
        }
    }

    fn usual_color<'p>(
        &self,
        curve: SketchEntityId,
        palette: &'p SketchOverlayPalette,
    ) -> &'p Rgba {
        match self.construction.contains(&curve) {
            _ if self.linked.contains(&curve) => &palette.projected,
            true => &palette.construction,
            false => free_or_fixed(self.sketch, curve, palette),
        }
    }

    pub(super) fn of(
        &self,
        curve: SketchEntityId,
        palette: &SketchOverlayPalette,
    ) -> SpatialCurveLook {
        let is_construction = self.construction.contains(&curve);
        let format = self.formats.get(&curve);
        let own_color = format.map(|format| &format.override_color);
        let own_color = own_color.filter(|color| color.source == OVERRIDE_COLOR_SOURCE);
        let usual = self.usual_color(curve, palette);
        let line_type = format.map_or("", |format| format.line_type.0.trim());
        SpatialCurveLook {
            color: own_color.map_or_else(|| usual.clone(), api_color),
            line_style: format_line_style(line_type, is_construction, false),
            width: weight_width(positive_weight(format.map(|format| format.line_weight))),
        }
    }
}

/// A fixed item has the color of planar geometry that cannot move (sketch3d/fix).
pub(super) fn free_or_fixed<'p>(
    sketch: &SpatialSketch,
    item: SketchEntityId,
    palette: &'p SketchOverlayPalette,
) -> &'p Rgba {
    match sketch.is_entity_fixed(item) {
        true => &palette.fully_constrained,
        false => &palette.geometry,
    }
}

/// A construction curve that the user made from an intersection keeps the look of construction.
fn linked_curves(sketch: &SpatialSketch) -> BTreeSet<SketchEntityId> {
    let copies = sketch.included_curves().iter();
    let copies = copies.filter(|it| !it.link_broken).map(|it| it.id);
    let crossings = sketch.intersection_curves().iter();
    let crossings = crossings.filter(|it| !it.construction).map(|it| it.id);
    copies.chain(crossings).collect()
}

#[cfg(test)]
#[path = "spatial_style_tests.rs"]
mod tests;
