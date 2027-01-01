// SPDX-License-Identifier: GPL-2.0-only
//! The kinds of items that a click selects in the model, in the order of their priority (#4308).

use super::DesktopRuntime;
use oblikovati_command_core::{ModelItem, SelectorKind, WorkFeatureKind};
use oblikovati_gui::{
    GuiCommandState, GuiSelectionFilter, GuiSelectionFilterEntry, GuiSelectionKind,
    GuiSelectionMode, GuiShellAction,
};
use oblikovati_workspace::DocumentFiles;

/// All kinds that a part can pick. The first four are on: the smallest item wins.
const DEFAULT_ORDER: [(GuiSelectionKind, bool); 9] = [
    (GuiSelectionKind::SketchEntity, true),
    (GuiSelectionKind::Edge, true),
    (GuiSelectionKind::WorkPlane, true),
    (GuiSelectionKind::Face, true),
    (GuiSelectionKind::WorkPoint, false),
    (GuiSelectionKind::WorkAxis, false),
    (GuiSelectionKind::Vertex, false),
    (GuiSelectionKind::Profile, false),
    (GuiSelectionKind::Body, false),
];

/// The filter that the user set; it stays for the session.
pub(super) struct PickFilter(GuiSelectionFilter);

impl Default for PickFilter {
    fn default() -> Self {
        Self::with(|_, on| on)
    }
}

impl PickFilter {
    fn with(enabled: impl Fn(GuiSelectionKind, bool) -> bool) -> Self {
        let entries = DEFAULT_ORDER.map(|(kind, on)| GuiSelectionFilterEntry {
            kind,
            enabled: enabled(kind, on),
        });
        Self(GuiSelectionFilter {
            entries: entries.into(),
        })
    }

    fn of(mode: GuiSelectionMode) -> Option<Self> {
        match mode {
            GuiSelectionMode::All => Some(Self::default()),
            GuiSelectionMode::Faces => Some(Self::with(|kind, _| kind == GuiSelectionKind::Face)),
            GuiSelectionMode::Custom => None,
        }
    }

    fn mode(&self) -> GuiSelectionMode {
        let named = [GuiSelectionMode::All, GuiSelectionMode::Faces];
        let same = |mode: &GuiSelectionMode| Self::of(*mode).is_some_and(|it| it.0 == self.0);
        named
            .into_iter()
            .find(same)
            .unwrap_or(GuiSelectionMode::Custom)
    }

    fn set_enabled(&mut self, kind: GuiSelectionKind, enabled: bool) {
        for entry in self.0.entries.iter_mut().filter(|entry| entry.kind == kind) {
            entry.enabled = enabled;
        }
    }

    fn move_kind(&mut self, from: usize, to: usize) -> Result<(), String> {
        let count = self.0.entries.len();
        if from >= count || to >= count {
            return Err(format!(
                "selection filter {from} -> {to}: expected two positions below {count}"
            ));
        }
        let entry = self.0.entries.remove(from);
        self.0.entries.insert(to, entry);
        Ok(())
    }

    /// False for an item of a kind that the user switched off; the list of candidates must not offer
    /// it. A corner and a feature are always offered, because their kinds are off by default.
    ///
    /// # Example
    /// `items.retain(|item| filter.offers(item))`
    pub(super) fn offers(&self, item: &str) -> bool {
        const SKETCH_ITEMS: [&str; 3] = ["point:", "entity:", "sketch:"];
        let kind = if item.starts_with("edge:") {
            GuiSelectionKind::Edge
        } else if ModelItem::of(item).is_own_face() {
            GuiSelectionKind::Face
        } else if SKETCH_ITEMS.iter().any(|word| item.starts_with(word)) {
            GuiSelectionKind::SketchEntity
        } else {
            return true;
        };
        self.active_kinds().contains(&kind)
    }

    fn active_kinds(&self) -> Vec<GuiSelectionKind> {
        let on = self.0.entries.iter().filter(|entry| entry.enabled);
        on.map(|entry| entry.kind).collect()
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The actions of the Select menu and the Selection Filter; `None` for each other action.
    pub(super) fn pick_filter_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let filter = &mut self.frame.pick_filter;
        match action {
            GuiShellAction::SetSelectionMode(mode) => {
                *filter = PickFilter::of(*mode).unwrap_or_default();
            }
            GuiShellAction::SetSelectionEnabled { kind, enabled } => {
                filter.set_enabled(*kind, *enabled);
            }
            GuiShellAction::ResetSelectionFilter => *filter = PickFilter::default(),
            GuiShellAction::MoveSelectionKind { from, to } => {
                return Some(filter.move_kind(*from, *to));
            }
            _ => return None,
        }
        Some(Ok(()))
    }

    /// The first item at the pixel of a kind that is on. The cue of the selected item keeps the
    /// pixel.
    pub(super) fn filtered_item_at(&mut self, at: [i32; 2]) -> Result<Option<String>, String> {
        let item = self.item_in_filter(at)?;
        // A right click on nothing keeps the selection, thus it also keeps the cue.
        if let Some(item) = &item {
            self.frame.last_model_pick = Some((item.clone(), at));
        }
        Ok(item)
    }

    /// The filter is for parts; a click in an assembly selects a component.
    fn item_in_filter(&mut self, at: [i32; 2]) -> Result<Option<String>, String> {
        if !self.is_active_part() {
            return self.item_at(SelectorKind::AnyEntity, at);
        }
        if self.section_view_awaits_plane() {
            return self.section_plane_at(at);
        }
        if self.model_measure_runs() {
            return self.measured_item_at(at);
        }
        let mut item = self.boxed_item_at(at);
        if item.is_none() {
            item = self.item_of_kinds(at)?;
            item = self.seen_item(item, at);
        }
        Ok(self.taken_item(item))
    }

    fn item_of_kinds(&mut self, at: [i32; 2]) -> Result<Option<String>, String> {
        let kinds = self.frame.pick_filter.active_kinds();
        let takes_faces = kinds.contains(&GuiSelectionKind::Face);
        for kind in kinds {
            let (selector, accepts) = pick_of(kind);
            let item = match kind {
                GuiSelectionKind::SketchEntity => self.sketch_item_at(at)?,
                GuiSelectionKind::WorkPlane if takes_faces => self.item_beside_plane(at)?,
                _ => self.item_at(selector, at)?,
            };
            let item = item.filter(|item| accepts(&ModelItem::of(item)));
            let item = item.filter(|item| !self.is_of_hidden_kind(item));
            if let Some(item) = self.allowed_item(item)? {
                return Ok(Some(item));
            }
        }
        Ok(None)
    }

    /// Measure has a size only for an edge, a curve of a sketch, and a face, thus a click ignores
    /// each other item.
    fn measured_item_at(&mut self, at: [i32; 2]) -> Result<Option<String>, String> {
        if let Some(edge) = self.item_at(SelectorKind::Edge, at)? {
            return Ok(Some(edge));
        }
        match self.sketch_curve_at(at)? {
            Some(curve) => Ok(Some(curve)),
            None => self.item_at(SelectorKind::Face, at),
        }
    }

    /// The work plane at the pixel; or the face, also a curved one, that a plane only covers.
    fn item_beside_plane(&mut self, at: [i32; 2]) -> Result<Option<String>, String> {
        let plane = self.item_at(SelectorKind::WorkPlane, at)?;
        if plane
            .as_deref()
            .is_none_or(|it| ModelItem::of(it).is_own_face())
        {
            return Ok(plane);
        }
        let first = self.item_at(SelectorKind::AnyEntity, at)?;
        let covered = first.filter(|it| ModelItem::of(it).is_own_face());
        Ok(covered.or(plane))
    }

    /// A face is before a work plane as the plane of a section view.
    fn section_plane_at(&mut self, at: [i32; 2]) -> Result<Option<String>, String> {
        match self.item_at(SelectorKind::Face, at)? {
            Some(face) => Ok(Some(face)),
            None => self.item_at(SelectorKind::WorkPlane, at),
        }
    }

    pub(super) fn apply_pick_filter(&self, commands: &mut GuiCommandState) {
        let filter = &self.frame.pick_filter;
        commands.selection_mode = filter.mode();
        commands.selection_filter = self.is_active_part().then(|| filter.0.clone());
        self.apply_pick_window(commands);
    }
}

/// The selector that finds a kind. Some selectors take also other kinds: the selector for planes
/// gives the nearest of a flat face and a work plane.
fn pick_of(kind: GuiSelectionKind) -> (SelectorKind, fn(&ModelItem<'_>) -> bool) {
    match kind {
        GuiSelectionKind::SketchEntity => (SelectorKind::SketchEntity, |_| true),
        GuiSelectionKind::Edge => (SelectorKind::Edge, |_| true),
        GuiSelectionKind::Face => (SelectorKind::Face, |_| true),
        GuiSelectionKind::Profile => (SelectorKind::Profile, |_| true),
        GuiSelectionKind::Body => (SelectorKind::Body, |_| true),
        GuiSelectionKind::WorkPlane => (SelectorKind::WorkPlane, |item| !item.is_own_face()),
        GuiSelectionKind::WorkAxis => (SelectorKind::Axis, |item| {
            item.datum_kind() == Some(WorkFeatureKind::Axis)
        }),
        GuiSelectionKind::WorkPoint => (SelectorKind::Vertex, |item| {
            item.datum_kind() == Some(WorkFeatureKind::Point)
        }),
        GuiSelectionKind::Vertex => (SelectorKind::Vertex, |item| {
            item.datum_kind() != Some(WorkFeatureKind::Point)
        }),
    }
}
