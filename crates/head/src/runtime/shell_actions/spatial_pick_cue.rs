// SPDX-License-Identifier: GPL-2.0-only
//! A click in the open 3D sketch without a command: it selects the relation mark, the point, or
//! the curve there, and the cue beside the click offers the other ones (#4431).

use super::spatial_dimensions::SPATIAL_DIMENSION;
use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_gui::{GuiPickCueChoice, GuiSketchPickCue, Sketch3DPanelKind};
use oblikovati_workspace::DocumentFiles;

#[path = "spatial_pick_panel_cues.rs"]
mod panel_cues;

#[path = "spatial_candidates.rs"]
mod candidates;
use candidates::Row;

#[path = "spatial_solids.rs"]
mod solids;
use solids::SolidBelow;

#[path = "spatial_hover.rs"]
mod hover;
pub(in crate::runtime) use hover::SpatialHover;

#[derive(Clone, Debug, PartialEq)]
enum SpatialItem {
    Mark(u64),
    /// A point or a curve, in the text of the model selection.
    Entity(String),
    /// A viewport face/geometry cue owned by an active 3D Sketch panel.
    PanelPick(Sketch3DPanelKind),
}

pub(in crate::runtime) struct SpatialPick {
    /// An edit or an undo can remove the items, thus the cue is only for this document state.
    state: (DocumentId, u64),
    pixel: [i32; 2],
    items: Vec<(SpatialItem, String)>,
    active: usize,
    list_open: bool,
    solid: SolidBelow,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Select the first item of the open 3D sketch at `pixel`; false when no item is there.
    pub(in crate::runtime) fn select_in_spatial_sketch(
        &mut self,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<bool, String> {
        if self.panel_takes_items() {
            return Ok(false);
        }
        if self.open_spatial_sketch().is_none() {
            return self.note_part_items(pixel, mode);
        }
        let (items, solid) = self.open_sketch_rows_at(pixel)?;
        let kept = self.selected_spatial_item_index(&items);
        if self.keeps_spatial_selection(mode, kept.is_none(), !items.is_empty()) {
            return Ok(true);
        }
        let active = kept.filter(|_| mode == ClickMode::Keep).unwrap_or(0);
        Ok(self.choose_spatial_row(pixel, mode, (items, solid), active))
    }

    /// Select the row `active` and keep all rows for the cue; false when there is no row.
    fn choose_spatial_row(
        &mut self,
        pixel: [i32; 2],
        mode: ClickMode,
        (items, solid): (Vec<Row>, SolidBelow),
        active: usize,
    ) -> bool {
        let Some((item, _)) = items.get(active).cloned() else {
            self.clear_empty_spatial_pick(mode);
            return false;
        };
        self.choose_spatial_item(item, mode);
        self.store_spatial_pick(pixel, items, active);
        self.note_solid_below(solid);
        true
    }

    /// The items of the open 3D sketch, and then the edge of the solid behind them.
    fn open_sketch_rows_at(&mut self, pixel: [i32; 2]) -> Result<(Vec<Row>, SolidBelow), String> {
        let mut items = self.spatial_items_at(pixel)?;
        let solid = self.solid_below(pixel, !items.is_empty())?;
        items.extend(solid.edge_row());
        Ok((items, solid))
    }

    fn selected_spatial_item_index(&self, items: &[(SpatialItem, String)]) -> Option<usize> {
        items
            .iter()
            .position(|(item, _)| self.is_selected_item(item))
    }

    fn keeps_spatial_selection(&self, mode: ClickMode, miss: bool, hit_item: bool) -> bool {
        mode == ClickMode::Keep
            && miss
            && (!self.selected_model_items().is_empty()
                || (hit_item && self.selected_spatial_mark().is_some()))
    }

    pub(in crate::runtime) fn has_multiple_spatial_pick_candidates(&self) -> bool {
        self.shown_spatial_pick()
            .is_some_and(|pick| pick.items.len() >= 2)
    }

    fn clear_empty_spatial_pick(&mut self, mode: ClickMode) {
        // The context menu on empty space is for the selected item.
        if mode != ClickMode::Keep {
            self.frame.spatial_pick = None;
            self.drop_spatial_mark();
        }
    }

    fn store_spatial_pick(
        &mut self,
        pixel: [i32; 2],
        items: Vec<(SpatialItem, String)>,
        active: usize,
    ) {
        // A cue without an item shows nothing.
        let state = self.document_state().filter(|_| !items.is_empty());
        self.frame.spatial_pick = state.map(|state| SpatialPick {
            state,
            pixel,
            items,
            active,
            list_open: false,
            solid: SolidBelow::default(),
        });
    }

    /// The cue names the face picked by an active 3D Sketch panel (e.g. `"1. Face"`).
    pub(in crate::runtime) fn note_panel_face_pick(&mut self, kind: Sketch3DPanelKind) {
        let item = (SpatialItem::PanelPick(kind), "Face".to_owned());
        self.store_spatial_pick([400, 300], vec![item], 0);
    }

    /// Select an included curve and show its `"1. Curve (3D Sketch*)"` cue after exiting Include Geometry.
    pub(in crate::runtime) fn note_included_curve_cue(&mut self, id: u64) {
        self.click_model_item(format!("entity:{id}"), ClickMode::Replace);
        self.note_relation_pick([400, 300], (id, false));
    }

    /// Show a `"1. Point (3D Sketch*)"` pick cue after placing a Point/Line at a 3D sketch endpoint.
    pub(in crate::runtime) fn note_point_vertex_cue(&mut self, id: u64) {
        let key = format!("point:{id}");
        self.click_model_item(key.clone(), ClickMode::Replace);
        let label = format!("Point ({})", self.spatial_sketch_name());
        self.store_spatial_pick([400, 300], vec![(SpatialItem::Entity(key), label)], 0);
    }

    /// The cue names the item that the running relation command took.
    pub(in crate::runtime) fn note_relation_pick(
        &mut self,
        pixel: [i32; 2],
        (id, is_point): (u64, bool),
    ) {
        let (prefix, word) = if is_point {
            ("point", "Point")
        } else {
            ("entity", "Curve")
        };
        let item = SpatialItem::Entity(format!("{prefix}:{id}"));
        let label = format!("{word} ({})", self.spatial_sketch_name());
        self.store_spatial_pick(pixel, vec![(item, label)], 0);
    }

    /// The cue names the constraints that Show Constraints found at `pixel`.
    pub(in crate::runtime) fn note_explained_marks(
        &mut self,
        pixel: [i32; 2],
        marks: &std::collections::BTreeSet<u64>,
    ) {
        let items: Vec<_> = marks
            .iter()
            .map(|&id| (SpatialItem::Mark(id), CONSTRAINT.to_owned()))
            .collect();
        self.store_spatial_pick(pixel, items, 0);
    }

    fn spatial_sketch_name(&self) -> String {
        self.name_of_spatial_sketch(self.edited_spatial_sketch())
    }

    pub(super) fn name_of_spatial_sketch(&self, open: Option<DocumentSketchId>) -> String {
        let browser = self.frame.projection.browser();
        let mut rows = browser.iter().flat_map(|browser| &browser.sketches);
        if let Some(row) = rows.find(|row| Some(row.id) == open) {
            return row.name.clone();
        }
        let sketches = self.spatial_sketches();
        let pos = open.and_then(|id| sketches.iter().position(|(known, _, _)| *known == id));
        pos.map_or_else(|| "3D Sketch".into(), |i| format!("3D Sketch{}", i + 1))
    }

    fn is_selected_item(&self, item: &SpatialItem) -> bool {
        match item {
            SpatialItem::Mark(id) => self.selected_spatial_mark() == Some(*id),
            SpatialItem::Entity(item) => match self.relation_items() {
                Some(items) => items.contains(item),
                None => self.selected_model_items().contains(item),
            },
            SpatialItem::PanelPick(kind) => self.active_sketch3d_panel() == Some(*kind),
        }
    }

    fn is_chosen(&self, item: &SpatialItem) -> bool {
        match item {
            SpatialItem::Mark(id) => {
                self.is_spatial_mark_focused(*id) || self.is_spatial_mark_visible(*id)
            }
            SpatialItem::Entity(item) => match self.relation_items() {
                Some(items) => items.contains(item),
                None => self.selected_model_items().contains(item),
            },
            SpatialItem::PanelPick(kind) => self.active_sketch3d_panel() == Some(*kind),
        }
    }

    fn choose_spatial_item(&mut self, item: SpatialItem, mode: ClickMode) {
        match item {
            SpatialItem::Mark(id) => self.choose_spatial_mark(id),
            SpatialItem::Entity(item) => {
                let is_reposition = item.starts_with(SPATIAL_DIMENSION)
                    || (mode == ClickMode::Replace && self.is_spatial_line_item(&item));
                self.drop_spatial_mark();
                self.click_model_item(item, mode);
                if is_reposition {
                    self.status_message = "Release to accept position, press ESC to cancel".into();
                }
            }
            SpatialItem::PanelPick(_) => {}
        }
    }

    /// The point or the curve that the last click selected.
    pub(in crate::runtime) fn clicked_spatial_entity(&self) -> Option<u64> {
        let pick = self.shown_spatial_pick()?;
        match &pick.items[pick.active].0 {
            SpatialItem::Entity(item) => item.rsplit_once(':')?.1.parse().ok(),
            SpatialItem::Mark(_) | SpatialItem::PanelPick(_) => None,
        }
    }

    fn shown_spatial_pick(&self) -> Option<&SpatialPick> {
        let pick = self.frame.spatial_pick.as_ref()?;
        let (item, _) = pick.items.get(pick.active)?;
        let current = Some(pick.state) == self.document_state() && self.is_chosen(item);
        pick.items.first().filter(|_| current).map(|_| pick)
    }

    pub(in crate::runtime) fn spatial_pick_cue(&self) -> Option<GuiSketchPickCue> {
        let pick = self.shown_spatial_pick()?;
        let rows = pick.items.iter().enumerate();
        Some(GuiSketchPickCue {
            pixel: pick.pixel,
            candidates: rows
                .map(|(index, (_, label))| format!("{}. {label}", index + 1))
                .collect(),
            active: pick.active,
            list_open: pick.list_open,
        })
    }

    /// Use the cue of the 3D sketch; `None` when it does not show.
    pub(in crate::runtime) fn use_spatial_pick_cue(
        &mut self,
        choice: GuiPickCueChoice,
    ) -> Option<Result<(), String>> {
        if matches!(choice, GuiPickCueChoice::ShowList(_))
            && let Err(cause) = self.offer_items_beside_face()
        {
            return Some(Err(cause));
        }
        let count = self.shown_spatial_pick()?.items.len();
        let pick = self.frame.spatial_pick.as_mut()?;
        let index = match choice {
            GuiPickCueChoice::ShowList(open) => {
                pick.list_open = open;
                return Some(Ok(()));
            }
            GuiPickCueChoice::Choose(index) => index,
        };
        Some(self.choose_spatial_pick_index(index, count))
    }

    fn choose_spatial_pick_index(&mut self, index: usize, count: usize) -> Result<(), String> {
        let pick = self
            .frame
            .spatial_pick
            .as_mut()
            .ok_or_else(|| format!("sketch candidate {index}: expected an active pick"))?;
        let Some((item, _)) = pick.items.get(index).cloned() else {
            return Err(format!(
                "sketch candidate {index}: expected a number below {count}"
            ));
        };
        (pick.active, pick.list_open) = (index, false);
        if matches!(item, SpatialItem::PanelPick(Sketch3DPanelKind::Line)) {
            self.frame.spatial_pick = None;
        } else if self.relation_items().is_none() {
            self.choose_spatial_item(item, ClickMode::Replace);
        }
        Ok(())
    }

    /// Escape closes the list before it clears the selection; false when no list is open.
    pub(in crate::runtime) fn close_spatial_pick_list(&mut self) -> bool {
        let open = self.shown_spatial_pick().is_some_and(|pick| pick.list_open);
        if let Some(pick) = self.frame.spatial_pick.as_mut() {
            pick.list_open = false;
        }
        open
    }

    /// Drop an active constraint pick cue; false when none is shown.
    pub(in crate::runtime) fn clear_spatial_mark_cue(&mut self) -> bool {
        let is_mark = self
            .shown_spatial_pick()
            .is_some_and(|pick| matches!(pick.items[pick.active].0, SpatialItem::Mark(_)));
        if is_mark {
            self.frame.spatial_pick = None;
        }
        is_mark
    }
}

/// The list calls a dimension a constraint also, as it calls a relation.
const CONSTRAINT: &str = "Constraint";
