// SPDX-License-Identifier: GPL-2.0-only

//! The items at the place of a click in the open sketch. The window names the selected one beside
//! the click, and its list offers the others (#4430).

mod corner_relation;

use super::{
    DesktopRuntime,
    part_panels::bounds_contain,
    sketch_pick_rows::{mark_pick_item, pick_entity_row, refused_candidate},
};
use oblikovati_api::types::SketchEntityKind;
use oblikovati_command_core::{GeometryKind, ModelItem, PanelValue};
use oblikovati_foundation::{DocumentId, SketchLocalEntityId as SketchEntityId};
use oblikovati_gui::{
    GuiCommandState, GuiPickCueChoice, GuiShellAction, GuiSketchPickCue, GuiViewportMenuRow,
};
use oblikovati_workspace::DocumentFiles;

/// A relation mark stands beside its point, thus the click on the point also finds the mark.
const MARK_RADIUS_PIXELS: f64 = 8.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PickedItem {
    Entity(u64),
    /// A dimension or a relation.
    Constraint(u64),
    /// A segment of a control polygon or a tangent handle, as its spline and its number.
    SplinePart((SketchEntityId, usize)),
    /// A curve of a visible 3D sketch.
    Spatial(u64),
}

pub(super) struct SketchPick {
    /// An edit or an undo can remove the items, thus the cue is only for this document state.
    state: (DocumentId, u64),
    pixel: [i32; 2],
    items: Vec<(PickedItem, String)>,
    list_open: bool,
    /// The list closed without a choice. The next Escape takes only the cue away (#4430).
    list_dismissed: bool,
    /// The user saw the list, where the selected item has the mark.
    is_chosen: bool,
}

/// The number and the kind of each entity at the click, the nearest one first.
pub(super) type NearEntities = [(u64, SketchEntityKind)];

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Keep what is at `pixel` for the cue of the selection that the click made.
    pub(super) fn note_sketch_pick(&mut self, pixel: [i32; 2], entities: &NearEntities) {
        self.note_sketch_pick_at(pixel, None, entities);
    }

    /// Keep what is at `pixel` for the cue, marking `midpoint` as `"Middle Point"` when hit.
    pub(super) fn note_sketch_pick_at(
        &mut self,
        pixel: [i32; 2],
        midpoint: Option<u64>,
        entities: &NearEntities,
    ) {
        let mut items = self.collect_sketch_pick_items(pixel, midpoint, entities);
        items.extend(self.spline_part_items(pixel));
        items.extend(self.spatial_curve_items(pixel, entities));
        self.frame.sketch_pick = self.document_state().map(|state| SketchPick {
            state,
            pixel,
            items,
            list_open: false,
            list_dismissed: false,
            is_chosen: false,
        });
    }

    /// Keep the items at a right click. A click on a free place keeps the last ones, because the
    /// menu is then for the selection that is already there.
    pub(super) fn note_menu_pick(&mut self, pixel: [i32; 2], point: [f64; 2], radius: f64) {
        let near = self.workspace.sketch_entities_near(point, radius);
        let parts = self.workspace.spline_parts_near(point, radius);
        if !near.is_empty() || !parts.is_empty() {
            self.note_sketch_pick(pixel, &near);
        }
    }

    /// The menu row that offers the other items at the place of the selected one.
    pub(super) fn select_other_group(&self) -> Option<GuiViewportMenuRow> {
        let (pick, active) = self.shown_pick()?;
        let others = pick.items.iter().enumerate();
        let others = others.filter(|(index, _)| *index != active);
        let rows: Vec<_> = others
            .map(|(index, (_, label))| {
                let choice = GuiPickCueChoice::Choose(index);
                GuiViewportMenuRow::new(label, GuiShellAction::SketchPickCue(choice))
            })
            .collect();
        (!rows.is_empty()).then(|| GuiViewportMenuRow::group("Select Other", rows))
    }

    /// True when a planar sketch pick cue is currently active for the current document state.
    pub(super) fn has_shown_sketch_pick(&self) -> bool {
        self.shown_pick().is_some()
    }

    fn collect_sketch_pick_items(
        &self,
        pixel: [i32; 2],
        midpoint: Option<u64>,
        entities: &NearEntities,
    ) -> Vec<(PickedItem, String)> {
        let sketch = self.open_sketch_name();
        let entity = |row: &(u64, SketchEntityKind)| pick_entity_row(row, &sketch, midpoint);
        let points = entities.iter().take_while(|(_, kind)| is_point(kind));
        // A tool cannot use a mark, thus the marks are no candidates for it.
        let [mut items, beside, on_curve] = match self.takes_only_entities() {
            true => Default::default(),
            false => self.marks_around(pixel, entities),
        };
        items.extend(points.map(entity));
        items.extend(beside);
        items.extend(self.curves_in_list_order(entities).iter().map(entity));
        items.extend(on_curve);
        items
    }

    /// True while a tool or Move uses the clicks.
    pub(super) fn takes_only_entities(&self) -> bool {
        self.active_sketch_tool().is_some() || self.frame.sketch_move.is_some()
    }

    /// The segments and the handles come last, because they are only helps for their curve. The
    /// list of a tool tells which segments are there, but Move takes none of them.
    fn spline_part_items(&mut self, pixel: [i32; 2]) -> Vec<(PickedItem, String)> {
        if self.frame.sketch_move.is_some() {
            return Vec::new();
        }
        let Ok((point, radius)) = self.sketch_position(pixel) else {
            return Vec::new();
        };
        let sketch = self.open_sketch_name();
        let for_tool = self.takes_only_entities();
        let parts = self.workspace.spline_parts_near(point, radius).into_iter();
        let row = |part: (SketchEntityId, usize)| {
            let word = match self.workspace.is_spline_handle(part) {
                true if for_tool => return None,
                true => "Spline",
                false => "Curve",
            };
            Some((PickedItem::SplinePart(part), format!("{word} ({sketch})")))
        };
        parts.filter_map(row).collect()
    }

    /// The labels and marks that cover `pixel`, the marks of the points at `pixel`, and without
    /// these the mark on the clicked curve.
    fn marks_around(
        &self,
        pixel: [i32; 2],
        entities: &NearEntities,
    ) -> [Vec<(PickedItem, String)>; 3] {
        let covering = self.covering_marks_at(pixel);
        let beside = self.beside_marks_at(pixel, entities, &covering);
        let is_free = covering.is_empty() && beside.is_empty();
        let on_curve = is_free.then(|| self.relation_on_curve(pixel, entities));
        let on_curve = on_curve.flatten().map(|id| mark_pick_item(id, false));
        [covering, beside, on_curve.into_iter().collect()]
    }

    fn covering_marks_at(&self, pixel: [i32; 2]) -> Vec<(PickedItem, String)> {
        let mut covering: Vec<_> = self
            .frame
            .marks
            .shown
            .iter()
            .filter(|m| m.constraint != 0 && bounds_contain(m.bounds, pixel))
            .map(|m| mark_pick_item(m.constraint, m.dimension))
            .collect();
        for id in self.dimensions_with_line_at(pixel) {
            let item = mark_pick_item(id, true);
            if !covering.contains(&item) {
                covering.push(item);
            }
        }
        covering
    }

    fn beside_marks_at(
        &self,
        pixel: [i32; 2],
        entities: &NearEntities,
        covering: &[(PickedItem, String)],
    ) -> Vec<(PickedItem, String)> {
        let mut beside = Vec::new();
        let mut relations = self.relations_at(pixel, entities);
        if relations.is_empty() && covering.is_empty() {
            relations.extend(self.relation_of_corner(pixel, entities));
        }
        for id in relations {
            let found = mark_pick_item(id, false);
            if id != 0 && !covering.contains(&found) && !beside.contains(&found) {
                beside.push(found);
            }
        }
        beside
    }

    fn relations_at(&self, pixel: [i32; 2], entities: &NearEntities) -> Vec<u64> {
        let centered = self.ellipses_with_center_in(entities);
        let glyphs = self.sketch_relation_glyphs().into_iter();
        let shown = glyphs.filter(|glyph| {
            let mut related = glyph.related.iter();
            is_beside(glyph.pixel, pixel) || related.any(|id| centered.contains(&id.0))
        });
        let hidden = self.coincident_relation_places().into_iter();
        let hidden = hidden.filter(|(_, place)| is_beside(*place, pixel));
        let shown = shown.map(|glyph| glyph.constraint.0);
        shown.chain(hidden.map(|(id, _)| id)).collect()
    }

    /// The mark of an axis relation stands on the axis, far from the center of its ellipse. A click
    /// on the center must also offer the relation (#4430).
    fn ellipses_with_center_in(&self, entities: &NearEntities) -> Vec<u64> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let open = part.zip(self.active_sketch());
        let sketch = open.and_then(|(part, id)| part.document().sketches().get(id).ok());
        let Some(sketch) = sketch.map(|sketch| sketch.geometry()) else {
            return Vec::new();
        };
        let is_near = |center: u64| entities.iter().any(|(id, _)| *id == center);
        let ellipses = sketch.ellipses().iter();
        let centered = ellipses.filter(|ellipse| is_near(ellipse.center().0));
        centered.map(|ellipse| ellipse.id().0).collect()
    }

    pub(super) fn document_state(&self) -> Option<(DocumentId, u64)> {
        let document = self.workspace.active_document()?;
        Some((document.id(), document.generation()))
    }

    pub(super) fn open_sketch_name(&self) -> String {
        let open = self.active_sketch();
        let browser = self.frame.projection.browser();
        let mut rows = browser.iter().flat_map(|browser| &browser.sketches);
        let row = rows.find(|row| Some(row.id.0) == open.map(|sketch| sketch.0));
        row.map_or_else(|| "Sketch".into(), |row| row.name.clone())
    }

    /// The candidate that is the only selected item; without it the cue tells nothing.
    fn selected_candidate(&self, pick: &SketchPick) -> Option<usize> {
        let entities = self.workspace.selected_sketch_entities();
        let constraints = self.workspace.selected_sketch_constraints();
        let parts = self.workspace.selected_spline_parts();
        let selected = match (&entities[..], &constraints[..], &parts[..]) {
            ([entity], [], []) => PickedItem::Entity(*entity),
            ([], [constraint], []) => PickedItem::Constraint(*constraint),
            ([], [], [part]) => PickedItem::SplinePart(*part),
            ([], [], []) => PickedItem::Spatial(self.selected_spatial_curve()?),
            _ => return None,
        };
        pick.items.iter().position(|(item, _)| *item == selected)
    }

    /// The candidate that the active tool took last.
    fn tool_candidate(&self, pick: &SketchPick) -> Option<usize> {
        let taken = self.sketch_picks("entities").pop()?;
        let id = taken.split('@').next()?.parse().ok()?;
        let is_taken = |(item, _): &(PickedItem, String)| *item == PickedItem::Entity(id);
        pick.items.iter().position(is_taken)
    }

    /// The spline that got a point from the last click. Insert Point starts again after each click,
    /// thus the tool has no pick that tells it.
    fn inserted_candidate(&self, pick: &SketchPick) -> Option<usize> {
        pick.items.iter().position(|(item, _)| match item {
            PickedItem::Entity(id) => self.workspace.is_sketch_spline(*id),
            _ => false,
        })
    }

    fn shown_pick(&self) -> Option<(&SketchPick, usize)> {
        let pick = self.frame.sketch_pick.as_ref()?;
        if Some(pick.state) != self.document_state() {
            return None;
        }
        let active = if self.spline_insert_is_active() {
            self.inserted_candidate(pick)?
        } else if self.frame.sketch_move.is_some() {
            let taken = PickedItem::Entity(self.last_move_pick()?);
            pick.items.iter().position(|(item, _)| *item == taken)?
        } else if self.active_sketch_tool().is_some() {
            let first = || self.chamfered_candidate(&pick.items);
            self.tool_candidate(pick).or_else(first)?
        } else {
            let free = self.marks_take_the_mouse();
            self.selected_candidate(pick).filter(|_| free)?
        };
        Some((pick, active))
    }

    pub(super) fn apply_sketch_pick(&self, commands: &mut GuiCommandState) {
        let numbered =
            |(index, (_, label)): (usize, &(PickedItem, String))| format!("{}. {label}", index + 1);
        let planar = self.shown_pick().map(|(pick, active)| GuiSketchPickCue {
            pixel: pick.pixel,
            candidates: pick.items.iter().enumerate().map(numbered).collect(),
            active: self.named_candidate(pick, active),
            list_open: pick.list_open,
        });
        commands.sketch_pick_cue = planar
            .or_else(|| self.frame.sketch_preview.cue.clone())
            .or_else(|| self.point_chooser_cue())
            .or_else(|| self.spatial_pick_cue())
            .or_else(|| self.part_item_pick_cue());
    }

    /// The candidate in the closed cue. A click names the first item at its place, for example the
    /// relation mark beside the selected edge (viewport-entity-interaction). After the user saw the
    /// list, the cue names the selected item.
    fn named_candidate(&self, pick: &SketchPick, selected: usize) -> usize {
        let names_selected = pick.list_open || pick.is_chosen || self.takes_only_entities();
        if names_selected { selected } else { 0 }
    }

    /// Pick cue (`"1. Face"` or `"1. Edge"`) of the selected item in part modeling (#4429, #4432).
    fn part_item_pick_cue(&self) -> Option<GuiSketchPickCue> {
        if !self.is_active_part() || self.active_sketch().is_some() {
            return None;
        }
        let named = |pixel, name: &str| (pixel, name.to_owned());
        let face = self.selected_face_pixel().map(|it| named(it, "1. Face"));
        let edge = || Some(named(self.selected_edge_pixel()?, "1. Edge"));
        let item = face.or_else(edge);
        let (pixel, label) = item.or_else(|| self.closed_sketch_item_cue())?;
        Some(GuiSketchPickCue {
            pixel,
            candidates: vec![label],
            active: 0,
            list_open: false,
        })
    }

    /// Where the user clicked the selected edge. The panel of a command shows its own items.
    fn selected_edge_pixel(&self) -> Option<[i32; 2]> {
        let (item, pixel) = self.frame.last_model_pick.as_ref()?;
        let read = ModelItem::of(item);
        let is_edge = matches!(read, ModelItem::Geometry(part) if part.kind == GeometryKind::Edge);
        (is_edge && self.selected_model_items().contains(item)).then_some(*pixel)
    }

    pub(super) fn use_sketch_pick_cue(&mut self, choice: GuiPickCueChoice) -> Result<(), String> {
        let chosen = self.use_point_chooser(choice);
        if let Some(done) = chosen.or_else(|| self.use_spatial_pick_cue(choice)) {
            return done;
        }
        match choice {
            GuiPickCueChoice::ShowList(open) => {
                self.set_pick_list_open(open);
                Ok(())
            }
            GuiPickCueChoice::Choose(index) => {
                let chosen = self.choose_candidate(index);
                if let Some(pick) = self.frame.sketch_pick.as_mut() {
                    pick.list_dismissed = false;
                }
                chosen
            }
        }
    }

    fn choose_candidate(&mut self, index: usize) -> Result<(), String> {
        let item = self.candidate_at(index)?;
        if self.spline_insert_is_active() || self.chamfer_is_complete() {
            // The click has its result already, thus the list only tells what is there.
            self.set_pick_list_open(false);
            return Ok(());
        }
        if self.takes_only_entities() {
            return self.give_tool_candidate(item);
        }
        self.set_pick_list_open(false);
        if let Some(pick) = self.frame.sketch_pick.as_mut() {
            pick.is_chosen = true;
        }
        self.select_picked_item(item);
        Ok(())
    }

    fn candidate_at(&self, index: usize) -> Result<PickedItem, String> {
        let pick = self.shown_pick().map(|(pick, _)| &pick.items);
        let count = pick.map_or(0, Vec::len);
        let item = pick.and_then(|items| items.get(index));
        item.map(|(item, _)| *item)
            .ok_or_else(|| format!("sketch candidate {index}: expected a number below {count}"))
    }

    /// Put the candidate in the place of the last pick of the active tool.
    fn give_tool_candidate(&mut self, item: PickedItem) -> Result<(), String> {
        let PickedItem::Entity(id) = item else {
            return Err(refused_candidate(item));
        };
        if self.frame.sketch_move.is_some() {
            self.replace_last_move_pick(id);
            self.set_pick_list_open(false);
            return Ok(());
        }
        self.replace_last_tool_pick(id)?;
        self.set_pick_list_open(false);
        self.show_sketch_tool_panel();
        Ok(())
    }

    fn replace_last_tool_pick(&mut self, id: u64) -> Result<(), String> {
        let mut picks = self.sketch_picks("entities");
        picks.pop();
        picks.push(id.to_string());
        let changed = PanelValue::Selection(picks);
        let step = self.workspace.edit_active_tool_field("entities", changed);
        step.error.is_empty().then_some(()).ok_or(step.error)
    }

    fn set_pick_list_open(&mut self, open: bool) {
        if let Some(pick) = self.frame.sketch_pick.as_mut() {
            pick.list_dismissed = !open && (pick.list_open || pick.list_dismissed);
            pick.list_open = open;
            pick.is_chosen |= open;
        }
    }

    /// True when the user opened the list at the last click and took no item from it.
    pub(super) fn pick_list_has_no_answer(&self) -> bool {
        self.shown_pick()
            .is_some_and(|(pick, _)| pick.list_open || pick.list_dismissed)
    }

    /// Escape closes the list before it clears the selection; false when no list is open.
    pub(super) fn close_sketch_pick_list(&mut self) -> bool {
        let open = self.shown_pick().is_some_and(|(pick, _)| pick.list_open);
        self.set_pick_list_open(false);
        open
    }

    /// Escape after a list without a choice: the cue goes away and the item stays selected.
    pub(super) fn dismiss_listed_cue(&mut self) -> bool {
        let shown = self
            .shown_pick()
            .is_some_and(|(pick, _)| pick.list_dismissed);
        if shown {
            self.frame.sketch_pick = None;
        }
        shown
    }

    /// Escape first takes away the cue of the last insertion, and Insert Vertex goes on. Insert
    /// Point of an interpolation spline ends at the first Escape (#4430).
    pub(super) fn dismiss_insert_cue(&mut self) -> bool {
        let inserts_vertex = self.workspace.selected_cv_spline_state().is_some();
        let shown =
            inserts_vertex && self.spline_insert_is_active() && self.has_shown_sketch_pick();
        if shown {
            self.frame.sketch_pick = None;
        }
        shown
    }

    /// Show `"1. Point (<Sketch>)"` after Escape exits `Sketch.Point` when a point was placed.
    pub(super) fn note_placed_point_pick_cue(&mut self) {
        let Some(start) = self.frame.point_tool_start_generation.take() else {
            return;
        };
        if self.document_state() == Some(start) {
            return;
        }
        let Some(id) = self.workspace.newest_sketch_point_id() else {
            return;
        };
        self.workspace.select_sketch_entity(id, false);
        self.note_sketch_pick(
            [400, 300],
            &[(id, oblikovati_api::types::SKETCH_ENTITY_POINT)],
        );
    }
}

pub(super) fn is_point(kind: &SketchEntityKind) -> bool {
    kind.0 == "point"
}

fn is_beside(place: [i32; 2], pixel: [i32; 2]) -> bool {
    let [x, y] = [0, 1].map(|axis| f64::from(place[axis] - pixel[axis]));
    x.hypot(y) <= MARK_RADIUS_PIXELS
}
