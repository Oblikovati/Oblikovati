// SPDX-License-Identifier: GPL-2.0-only
//! The colored maps of the locators in the view, and their legends (#4405).

use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::ViewportLegendSpec;
use oblikovati_gui::GuiViewportLegend;
use oblikovati_viewport::{ViewportCorner, ViewportGraphic, ViewportGraphicShape};
use oblikovati_workspace::DocumentFiles;

const HATCH: [f32; 4] = [0.2, 0.2, 0.2, 1.0];
/// The map comes in front of the surface that it colors, and the strips in front of the map. The
/// depths of a large and of a small triangle in one plane are different by some steps, thus a distance
/// of one step is not sufficient.
const MAP_LAYER: i64 = 16;
const HATCH_LAYER: i64 = 32;

/// The colors that the part gives to a surface.
#[derive(Default)]
pub(super) struct DrawnMap {
    triangles: Triangles,
    /// The strips where the map has no value.
    hatches: Hatches,
    legend: Option<GuiViewportLegend>,
}

/// The title, the colors, and the texts at their places.
type Bar = (String, Vec<[f32; 4]>, Vec<(f64, String)>);
type Hatches = Vec<[[f64; 3]; 3]>;
type Triangles = Vec<[([f64; 3], [f32; 4]); 3]>;

impl DrawnMap {
    /// The map of the locator `id`. The labels of its bar tell the values, thus the bar goes from 0
    /// to 1.
    pub(super) fn new(
        id: u64,
        (triangles, hatches): (Triangles, Hatches),
        bar: Option<Bar>,
    ) -> Self {
        Self {
            triangles,
            hatches,
            legend: bar.map(|bar| map_legend(id, bar)),
        }
    }
}

fn map_legend(id: u64, (title, colors, labels): Bar) -> GuiViewportLegend {
    GuiViewportLegend {
        spec: ViewportLegendSpec {
            id: format!("host.locator.{id}"),
            title,
            max: 1.0,
            ..Default::default()
        },
        colors,
        labels,
    }
}

fn corner((at, color): ([f64; 3], [f32; 4])) -> ViewportCorner {
    ViewportCorner {
        at,
        normal: None,
        color,
    }
}

fn map_graphics(drawn: &DrawnMap) -> [ViewportGraphic; 2] {
    let triangles = drawn.triangles.iter();
    let hatches = drawn.hatches.iter();
    let map = ViewportGraphicShape::Triangles(triangles.map(|it| it.map(corner)).collect());
    let hatch = hatches.map(|it| it.map(|at| corner((at, HATCH))));
    let hatch = ViewportGraphicShape::Triangles(hatch.collect());
    [(map, MAP_LAYER), (hatch, HATCH_LAYER)].map(|(shape, priority)| ViewportGraphic {
        shape,
        on_top: false,
        priority,
    })
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(in crate::runtime) fn locator_graphics(&self) -> impl Iterator<Item = ViewportGraphic> {
        self.shown_maps().flat_map(map_graphics)
    }

    pub(in crate::runtime) fn locator_legends(&self) -> impl Iterator<Item = GuiViewportLegend> {
        self.shown_maps().filter_map(|map| map.legend.clone())
    }

    fn shown_maps(&self) -> impl Iterator<Item = &DrawnMap> {
        let drawn = self.visible_locators().chain(&self.frame.locators.preview);
        let maps = drawn.map(|locator| &locator.map);
        maps.filter(|map| !map.triangles.is_empty())
    }

    pub(in crate::runtime) fn locator_revision(&self) -> u64 {
        self.frame.locators.revision
    }
}

#[cfg(test)]
#[path = "locator_paint_tests.rs"]
mod tests;
