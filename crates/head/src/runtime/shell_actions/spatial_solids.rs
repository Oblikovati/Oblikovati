// SPDX-License-Identifier: GPL-2.0-only
//! The edges, the faces, and the feature of a solid at a click, for the list of candidates (#4430).
//!
//! Each candidate costs a pick on the solid, thus only a click collects them, and no movement of
//! the pointer.

use super::{SpatialItem, candidates::Row};
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_api::wire::BodyInfo;
use oblikovati_command_core::{ModelItem, SelectorKind};
use oblikovati_workspace::DocumentFiles;

/// tol:screen - the faces that touch a clicked edge or corner have a pixel at this distance.
const CLICK_REACH: [i32; 1] = [8];
/// tol:screen - Select Other also offers the items beside the clicked face.
const WIDE_REACH: [i32; 2] = [12, 24];
/// The directions around a click, in parts of the distance.
const AROUND: [[f64; 2]; 8] = [
    [1.0, 0.0],
    [0.7, 0.7],
    [0.0, 1.0],
    [-0.7, 0.7],
    [-1.0, 0.0],
    [-0.7, -0.7],
    [0.0, -1.0],
    [0.7, -0.7],
];

/// The solid items behind a clicked sketch item, which the view outlines with it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct SolidBelow {
    /// True while the solid is behind the click, also after the second click on the same item.
    pub(super) is_there: bool,
    pub(super) face: Option<String>,
    pub(super) edge: Option<String>,
}

impl SolidBelow {
    /// The same place without the items to outline.
    fn accepted(&self) -> Self {
        Self {
            is_there: self.is_there,
            ..Self::default()
        }
    }

    pub(super) fn edge_row(&self) -> Option<Row> {
        self.edge.clone().map(edge_row)
    }
}

/// The candidates of a solid near a click.
struct SolidItems {
    edge: Option<String>,
    faces: Vec<String>,
    feature: Option<Row>,
}

impl SolidItems {
    fn below(&self) -> SolidBelow {
        SolidBelow {
            is_there: !self.faces.is_empty(),
            face: self.faces.first().cloned(),
            edge: self.edge.clone(),
        }
    }

    fn face_rows(&self) -> impl Iterator<Item = Row> {
        let faces = self.faces.iter().cloned();
        faces.map(|face| (SpatialItem::Entity(face), "Face".to_owned()))
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The solid behind the items of the open 3D sketch. Without such an item, the click is not for
    /// the solid.
    pub(super) fn solid_below(
        &mut self,
        pixel: [i32; 2],
        has_item: bool,
    ) -> Result<SolidBelow, String> {
        if !has_item {
            return Ok(SolidBelow::default());
        }
        let around = around(pixel, &CLICK_REACH);
        let face = self.faces_at(&around)?.0.into_iter().next();
        Ok(SolidBelow {
            is_there: face.is_some(),
            face,
            edge: self.item_at(SelectorKind::Edge, pixel)?,
        })
    }

    pub(super) fn note_solid_below(&mut self, solid: SolidBelow) {
        if let Some(pick) = self.frame.spatial_pick.as_mut() {
            pick.solid = solid;
        }
    }

    /// The solid items to outline while an item in front of them, or their edge, is the selected
    /// one.
    pub(super) fn solid_behind_cue(&self) -> Option<(&SolidBelow, &str)> {
        let pick = self.shown_spatial_pick()?;
        let (SpatialItem::Entity(item), _) = &pick.items[pick.active] else {
            return None;
        };
        let mut words = ["point:", "entity:", "sketch:", "edge:"].iter();
        let has_solid = pick.solid.is_there && words.any(|word| item.starts_with(word));
        has_solid.then_some((&pick.solid, item))
    }

    /// Keep the candidates of a click in the part environment for the cue. The usual click then
    /// selects the first one, but a corner is selected here; the answer is true for a corner.
    pub(super) fn note_part_items(
        &mut self,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<bool, String> {
        if mode == ClickMode::Keep {
            return Ok(false);
        }
        self.frame.spatial_pick = None;
        if mode == ClickMode::Toggle || !self.offers_part_items() {
            return Ok(false);
        }
        // The filter of the selection can refuse an item, thus its answer is the first candidate.
        let first = self.filtered_item_at(pixel)?;
        match first.filter(|item| !ModelItem::of(item).is_own_face()) {
            Some(first) => self.note_items_behind(pixel, first),
            None => Ok(false),
        }
    }

    /// Keep the candidates of a click that selects `first`; true when it selects a corner instead.
    fn note_items_behind(&mut self, pixel: [i32; 2], first: String) -> Result<bool, String> {
        let corner = self.corner_at(pixel, &first)?;
        let (mut items, solid) = self.part_rows_at(pixel, corner.as_deref())?;
        items.retain(|(item, _)| self.is_offered(item));
        let first = corner.clone().unwrap_or(first);
        let is_kept = self.keep_part_items(pixel, first, items, solid);
        let Some(corner) = corner.filter(|_| is_kept) else {
            return Ok(false);
        };
        self.click_model_item(corner, ClickMode::Replace);
        Ok(true)
    }

    fn is_offered(&self, item: &SpatialItem) -> bool {
        match item {
            SpatialItem::Entity(item) => self.frame.pick_filter.offers(item),
            SpatialItem::Mark(_) | SpatialItem::PanelPick(_) => true,
        }
    }

    /// Keep the candidates with `first` in front. The answer is false when it is not one of them.
    fn keep_part_items(
        &mut self,
        pixel: [i32; 2],
        first: String,
        mut items: Vec<Row>,
        solid: SolidBelow,
    ) -> bool {
        let first = SpatialItem::Entity(first);
        let Some(index) = items.iter().position(|(item, _)| *item == first) else {
            return false;
        };
        items[..=index].rotate_right(1);
        // The second click accepts the item, thus the view stops to show what is behind it.
        let is_again = self.is_selected_item(&first);
        self.store_spatial_pick(pixel, items, 0);
        self.note_solid_below(if is_again { solid.accepted() } else { solid });
        true
    }

    /// A command, a measurement, and a section view take the clicks for themselves.
    fn offers_part_items(&self) -> bool {
        self.is_active_part()
            && self.active_sketch().is_none()
            && self.frame.model_measure.is_none()
            && !self.section_view_awaits_plane()
            && !self.shell.property_panel().is_open()
            && self.sketch3d_panels.active_panel().is_none()
            && self.workspace.repl().active_tool().is_none()
    }

    /// The corner of a solid at the pixel where a click finds the edge `first`. The point of a 2D
    /// sketch has the same text, thus there is no corner where such a point is.
    fn corner_at(&mut self, pixel: [i32; 2], first: &str) -> Result<Option<String>, String> {
        if !first.starts_with("edge:") {
            return Ok(None);
        }
        let corner = self.item_at(SelectorKind::Vertex, pixel)?;
        let corner = corner.filter(|item| is_position(item));
        let has_sketch = corner.is_some() && !self.planar_rows_at(pixel)?.is_empty();
        Ok(corner.filter(|_| !has_sketch))
    }

    /// A curve that goes through the click is in front of the edge. A curve that only ends at a
    /// corner is behind it.
    fn part_rows_at(
        &mut self,
        pixel: [i32; 2],
        corner: Option<&str>,
    ) -> Result<(Vec<Row>, SolidBelow), String> {
        let point = self.own_spatial_item(SelectorKind::Vertex, "point:", pixel)?;
        let mut items: Vec<Row> = corner.map(corner_row).into_iter().collect();
        items.extend(point.map(|id| self.point_row(id)));
        let closed = self.closed_curves_at(pixel)?;
        items.extend(closed.through);
        let planar = self.planar_rows_at(pixel)?.into_iter();
        items.extend(planar.filter(|(_, name)| name.starts_with("Curve")));
        let solid = self.solid_items_at(pixel, &CLICK_REACH)?;
        items.extend(solid.edge.clone().map(edge_row));
        items.extend(closed.ending);
        items.extend(solid.face_rows());
        items.extend(solid.feature.clone());
        Ok((items, solid.below()))
    }

    /// Select Other on a selected face: the faces, the feature, and the edge near the click.
    pub(super) fn offer_items_beside_face(&mut self) -> Result<(), String> {
        let pixel = self.selected_face_pixel();
        let Some(pixel) = pixel.filter(|_| self.offers_part_items()) else {
            return Ok(());
        };
        if self.shown_spatial_pick().is_some() || self.open_spatial_sketch().is_some() {
            return Ok(());
        }
        let solid = self.solid_items_at(pixel, &WIDE_REACH)?;
        let mut items: Vec<Row> = solid.face_rows().collect();
        items.extend(solid.feature.clone());
        items.extend(solid.edge.clone().map(edge_row));
        self.store_spatial_pick(pixel, items, 0);
        Ok(())
    }

    fn solid_items_at(&mut self, pixel: [i32; 2], reach: &[i32]) -> Result<SolidItems, String> {
        let around = around(pixel, reach);
        let (faces, on_face) = self.faces_at(&around)?;
        // The ring of a usual click is inside the pick radius of an edge.
        let edge = match reach == CLICK_REACH {
            true => self.item_at(SelectorKind::Edge, pixel)?,
            false => self.first_edge_at(&around)?,
        };
        let feature = match on_face {
            Some(at) => self.feature_of_body_at(at)?,
            None => None,
        };
        Ok(SolidItems {
            edge,
            faces,
            feature,
        })
    }

    fn first_edge_at(&mut self, pixels: &[[i32; 2]]) -> Result<Option<String>, String> {
        for at in pixels {
            if let Some(edge) = self.item_at(SelectorKind::Edge, *at)? {
                return Ok(Some(edge));
            }
        }
        Ok(None)
    }

    /// The different faces at the pixels, and the first pixel that has one.
    fn faces_at(&mut self, pixels: &[[i32; 2]]) -> Result<(Vec<String>, Option<[i32; 2]>), String> {
        let (mut faces, mut first) = (Vec::new(), None);
        for at in pixels {
            let Some(face) = self.item_at(SelectorKind::Face, *at)? else {
                continue;
            };
            first = first.or(Some(*at));
            if !faces.contains(&face) {
                faces.push(face);
            }
        }
        Ok((faces, first))
    }

    /// The browser row of the feature that made the body at the pixel.
    fn feature_of_body_at(&mut self, pixel: [i32; 2]) -> Result<Option<Row>, String> {
        let body = self
            .body_row_at(pixel)?
            .filter(|body| !body.feature_name.is_empty());
        Ok(body.map(|body| {
            let item = SpatialItem::Entity(format!("feature:{}", body.feature_id));
            (item, body.feature_name)
        }))
    }

    pub(in crate::runtime) fn body_row_at(
        &mut self,
        pixel: [i32; 2],
    ) -> Result<Option<BodyInfo>, String> {
        let body = self.item_at(SelectorKind::Body, pixel)?;
        let index = body.and_then(|body| body.strip_prefix("body/")?.parse::<i64>().ok());
        let mut bodies = self.active_body_rows()?.into_iter();
        Ok(bodies.find(|body| Some(body.index) == index))
    }
}

fn corner_row(corner: &str) -> Row {
    (SpatialItem::Entity(corner.to_owned()), "Vertex".to_owned())
}

fn edge_row(edge: String) -> Row {
    (SpatialItem::Entity(edge), "Edge".to_owned())
}

/// The pixel, and then the pixels around it at each distance.
fn around([x, y]: [i32; 2], reach: &[i32]) -> Vec<[i32; 2]> {
    let rings = reach.iter().flat_map(|reach| {
        let part = |side: f64| (side * f64::from(*reach)).round() as i32;
        AROUND.map(|[right, down]| [x + part(right), y + part(down)])
    });
    std::iter::once([x, y]).chain(rings).collect()
}

/// The text of a corner is its position; each other item has a word in its text.
fn is_position(item: &str) -> bool {
    item.split(',')
        .filter(|part| part.parse::<f64>().is_ok())
        .count()
        == 3
}
