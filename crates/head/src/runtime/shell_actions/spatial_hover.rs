// SPDX-License-Identifier: GPL-2.0-only
//! The item of a 3D sketch below the pointer, which the view shows in green (#4430).

use super::{SpatialItem, solids::SolidBelow};
use crate::runtime::DesktopRuntime;
use oblikovati_api::types::Rgba;
use oblikovati_command_core::{SketchLineStyle, SketchPointStyle, SketchRenderPrimitive};
use oblikovati_foundation::DocumentId;
use oblikovati_gui::Sketch3DPanelKind;
use oblikovati_viewport::ViewportCamera;
use oblikovati_workspace::DocumentFiles;

/// Bright green, which is different from the selection and from the usual color of each curve.
const HOVER_COLOR: Rgba = Rgba {
    r: 0.15,
    g: 0.9,
    b: 0.3,
    a: 1.0,
};
/// Wider than the outline of a selected item, thus it covers that outline.
const HOVER_WIDTH: f64 = 4.0;

/// Everything that can change the item below the pointer.
#[derive(Clone, Debug, PartialEq)]
struct HoverKey {
    cursor: [i32; 2],
    camera: ViewportCamera,
    document: (DocumentId, u64),
    selected: Vec<String>,
    mark: Option<u64>,
    /// The solid behind the selected sketch item.
    behind: Option<(SolidBelow, String)>,
}

/// The item below the pointer, for the last position of the pointer.
#[derive(Default)]
pub(in crate::runtime) struct SpatialHover {
    key: Option<HoverKey>,
    /// The point or the curve below the pointer.
    item: Option<String>,
    mark: Option<u64>,
    strokes: Vec<SketchRenderPrimitive>,
}

impl SpatialHover {
    pub(in crate::runtime) fn strokes(&self) -> &[SketchRenderPrimitive] {
        &self.strokes
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Find the item below the pointer again; true when the view must show other strokes. An open
    /// menu keeps the item, because the menu is for the place where the user opened it.
    pub(in crate::runtime) fn refresh_spatial_hover(&mut self) -> bool {
        if self.frame.popup_open {
            return self.end_hover_of_chosen_item();
        }
        let key = self.hover_key();
        if key == self.frame.sketches.hover.key {
            return false;
        }
        let hover = self.hover_at(key);
        let changed = self.frame.sketches.hover.strokes != hover.strokes;
        self.frame.sketches.hover = hover;
        changed
    }

    /// The menu of a selected item shows that item in the color of the selection.
    fn end_hover_of_chosen_item(&mut self) -> bool {
        let item = self.frame.sketches.hover.item.as_ref();
        if !item.is_some_and(|item| self.selected_model_items().contains(item)) {
            return false;
        }
        // Without its key, the hover comes back when the menu closes.
        let hover = std::mem::take(&mut self.frame.sketches.hover);
        !hover.strokes.is_empty()
    }

    fn hover_at(&mut self, key: Option<HoverKey>) -> SpatialHover {
        let cursor = key.as_ref().map(|key| key.cursor);
        // A place without a view line has no item; a click there tells the reason.
        let found = cursor.and_then(|at| self.item_below_pointer(at).ok().flatten());
        let (mark, mut items) = self.hovered_items(found);
        let behind = key.as_ref().and_then(|key| key.behind.clone());
        let (solid, front) = behind.unwrap_or_default();
        let item = items.first().filter(|_| mark.is_none()).cloned();
        // The selected item stays blue in front of the solid.
        items.retain(|item| *item != front);
        let [mut green, blue] = self.colored_solid_items(solid, &front);
        green.append(&mut items);
        let strokes = self.hover_strokes(&green, &blue);
        SpatialHover {
            key,
            item,
            mark,
            strokes,
        }
    }

    /// The outlines come from the cache of the document state.
    fn hover_strokes(&mut self, green: &[String], blue: &[String]) -> Vec<SketchRenderPrimitive> {
        let mut strokes = self.strokes_of_items(green, &HOVER_COLOR);
        if let Some(color) = self.selection_color() {
            strokes.extend(self.strokes_of_items(blue, &color));
        }
        strokes
    }

    /// The solid items behind the selected item `front`: the green ones, and those in the color of
    /// the selection.
    fn colored_solid_items(&self, solid: SolidBelow, front: &str) -> [Vec<String>; 2] {
        let edge = Vec::from_iter(solid.edge);
        let face = Vec::from_iter(solid.face);
        if !front.starts_with("edge:") {
            return [face, edge];
        }
        if self.open_spatial_sketch().is_some() {
            return [Vec::new(), edge];
        }
        // In the part environment, an edge from the list also shows its face as chosen.
        [Vec::new(), [edge, face].concat()]
    }

    /// The relation of the open 3D sketch whose mark is below the pointer.
    pub(in crate::runtime) fn hovered_spatial_mark(&self) -> Option<u64> {
        self.frame.sketches.hover.mark
    }

    /// `None` when the pointer is not over the model, or when a command has the mouse.
    fn hover_key(&self) -> Option<HoverKey> {
        let is_free = self.panels_let_hover()
            && self.active_sketch().is_none()
            && self.relation_items().is_none();
        if !is_free || self.spatial_sketches().is_empty() {
            return None;
        }
        Some(HoverKey {
            cursor: self.cursor_over_model().or_else(|| self.cursor_on_mark())?,
            camera: self.current_camera,
            document: self.document_state()?,
            selected: self.selected_model_items().to_vec(),
            mark: self.selected_spatial_mark(),
            behind: self
                .solid_behind_cue()
                .map(|(solid, item)| (solid.clone(), item.to_owned())),
        })
    }

    /// Include Geometry shows the edge that a click takes. The other panels have their own cues.
    fn panels_let_hover(&self) -> bool {
        match self.active_sketch3d_panel() {
            Some(kind) => kind == Sketch3DPanelKind::IncludeGeometry,
            None => {
                let has_tool = self.workspace.repl().active_tool().is_some();
                !has_tool && !self.shell.property_panel().is_open()
            }
        }
    }

    /// The edge or the curve that a click gives to Include Geometry.
    fn included_item_at(&mut self, at: [i32; 2]) -> Option<SpatialItem> {
        let field = self.active_sketch3d_selector()?;
        let picked = self.sketch3d_item(Sketch3DPanelKind::IncludeGeometry, &field, at);
        picked.ok().map(|(item, _)| SpatialItem::Entity(item))
    }

    fn selection_color(&self) -> Option<Rgba> {
        let [r, g, b, a] = self.color_scheme().ok()?.geometry_selection(false);
        Some(Rgba { r, g, b, a })
    }

    fn cursor_on_mark(&self) -> Option<[i32; 2]> {
        let cursor = self.sketch_cursor()?;
        (!self.marks_at(cursor).is_empty()).then_some(cursor)
    }

    fn item_below_pointer(&mut self, at: [i32; 2]) -> Result<Option<SpatialItem>, String> {
        if self.active_sketch3d_panel().is_some() {
            return Ok(self.included_item_at(at));
        }
        if self.open_spatial_sketch().is_some() {
            let items = self.spatial_items_at(at)?;
            return Ok(items.into_iter().next().map(|(item, _)| item));
        }
        let Some(item) = self.sketch_item_at(at)? else {
            return Ok(None);
        };
        // The filter of the selection can refuse the item. The search must not move the cue.
        let cue = self.frame.last_model_pick.take();
        let picked = self.filtered_item_at(at);
        self.frame.last_model_pick = cue;
        let picked = picked?.filter(|picked| *picked == item && is_spatial(picked));
        Ok(picked.map(SpatialItem::Entity))
    }

    /// The mark below the pointer, and the items to show. The items of a mark stay blue when they
    /// are selected; an item directly below the pointer is always green.
    fn hovered_items(&self, found: Option<SpatialItem>) -> (Option<u64>, Vec<String>) {
        match found {
            Some(SpatialItem::Mark(id)) => {
                let mut items = self.items_of_relation(id);
                let selected = self.items_of_spatial_mark().unwrap_or_default();
                items.retain(|item| {
                    !selected.contains(item) && !self.selected_model_items().contains(item)
                });
                (Some(id), items)
            }
            Some(SpatialItem::Entity(item)) => (None, vec![item]),
            Some(SpatialItem::PanelPick(_)) | None => (None, Vec::new()),
        }
    }

    /// An item without an outline, such as a dimension, has no stroke.
    fn strokes_of_items(&mut self, items: &[String], color: &Rgba) -> Vec<SketchRenderPrimitive> {
        let with_outline = items.iter().filter(|item| !item.starts_with("occurrence:"));
        let outlines: Vec<_> = with_outline
            .filter_map(|item| self.outline_of(item).ok())
            .collect();
        outlines
            .iter()
            .flat_map(|lines| strokes_of_outline(lines, color))
            .collect()
    }
}

/// Planar curves, faces, and edges have their own colors in the part environment.
fn is_spatial(item: &str) -> bool {
    item.starts_with("point:") || item.starts_with("entity:")
}

/// A line without length is a point.
fn strokes_of_outline(lines: &[[[f64; 3]; 2]], color: &Rgba) -> Vec<SketchRenderPrimitive> {
    let points = lines.iter().filter(|[start, end]| start == end);
    let mut strokes: Vec<_> = points.map(|[at, _]| point_stroke(*at, color)).collect();
    let segments = lines.iter().filter(|[start, end]| start != end);
    let paths: Vec<_> = segments.map(|line| line.to_vec()).collect();
    if !paths.is_empty() {
        strokes.push(SketchRenderPrimitive::Paths3D {
            paths,
            color: color.clone(),
            line_style: SketchLineStyle::Solid,
            width: HOVER_WIDTH,
            transient: true,
        });
    }
    strokes
}

fn point_stroke(position: [f64; 3], color: &Rgba) -> SketchRenderPrimitive {
    SketchRenderPrimitive::Point3D {
        position,
        style: SketchPointStyle::Dot,
        color: color.clone(),
        transient: true,
    }
}
