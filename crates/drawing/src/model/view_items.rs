// SPDX-License-Identifier: GPL-2.0-only
//! The changes of a view under one set of names: breaks, break-outs, crops, slices, overlays, and
//! sketches (#4434).

use super::{DrawingBaseViewDefinition, DrawingDocument, DrawingError, break_view::view_index};
use oblikovati_foundation::{SheetItem, SheetItemKind};

/// Put `new` in the place of the item that has its name.
pub(super) fn replace_named<T>(
    items: &mut [T],
    name_of: impl Fn(&T) -> &str,
    view: &str,
    new: T,
) -> Result<(), DrawingError> {
    let known: Vec<_> = items.iter().map(|item| name_of(item).to_owned()).collect();
    let Some(index) = known.iter().position(|name| name == name_of(&new)) else {
        let name = name_of(&new);
        return Err(DrawingError(format!(
            "item {name:?} of view {view:?}: expected one of {known:?}"
        )));
    };
    items[index] = new;
    Ok(())
}

/// The changes of a view in the order in which the browser shows them.
pub(crate) fn items_of(view: &DrawingBaseViewDefinition) -> Vec<SheetItem> {
    let item = |name: &str, kind| SheetItem::new(&view.name, name, kind);
    let breaks = view.breaks.iter();
    let breaks = breaks.map(|it| item(&it.name, SheetItemKind::Break));
    let slices = view.slices.iter();
    let slices = slices.map(|it| item(&it.name, SheetItemKind::Slice));
    let overlays = view.overlays.iter();
    let overlays = overlays.map(|it| item(&it.name, SheetItemKind::Overlay));
    let sketches = view.sketches.iter().map(|it| SheetItem {
        is_closed: it.has_closed_profile(),
        ..item(&it.name, SheetItemKind::Sketch)
    });
    let items = breaks.chain(bordered_items(view)).chain(slices);
    items.chain(overlays).chain(sketches).collect()
}

/// The break-outs and the crop: a sketch of the view gives their border.
fn bordered_items(view: &DrawingBaseViewDefinition) -> impl Iterator<Item = SheetItem> {
    let break_outs = view.break_outs.iter().map(|it| SheetItem {
        sketch: it.source_sketch.clone(),
        ..SheetItem::new(&view.name, &it.name, SheetItemKind::BreakOut)
    });
    let crop = view.crop.iter().map(|it| SheetItem {
        shows_lines: it.display_cut_lines,
        sketch: it.source_sketch.clone().unwrap_or_default(),
        ..SheetItem::new(&view.name, &it.name, SheetItemKind::Crop)
    });
    break_outs.chain(crop)
}

impl DrawingBaseViewDefinition {
    /// The changes of the view for the browser. Only the sheet knows their lines.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::BASE_VIEW_FRONT;
    /// use oblikovati_drawing::DrawingBaseViewDefinition;
    /// let center = [100.0, 100.0];
    /// let view = DrawingBaseViewDefinition::new("Front", BASE_VIEW_FRONT, 1.0, center).unwrap();
    /// assert!(view.items().is_empty());
    /// ```
    pub fn items(&self) -> Vec<SheetItem> {
        items_of(self)
    }

    /// The type of the change with a name.
    pub(crate) fn item_kind(&self, name: &str) -> Result<SheetItemKind, DrawingError> {
        let items = items_of(self);
        let found = items.iter().find(|item| item.name == name);
        found.map(|item| item.kind).ok_or_else(|| {
            let names: Vec<_> = items.iter().map(|item| item.name.as_str()).collect();
            let view = &self.name;
            DrawingError(format!(
                "item {name:?} of view {view:?}: expected one of {names:?}"
            ))
        })
    }

    /// The change that takes its shape from a sketch of this view.
    fn user_of_sketch(&self, sketch: &str) -> Option<String> {
        let items = items_of(self);
        let mut users = items.into_iter().filter(|item| item.sketch == sketch);
        users.next().map(|item| item.name)
    }
}

impl DrawingDocument {
    /// Remove a change from a view, with the name that the browser shows.
    pub(crate) fn remove_view_item(
        &mut self,
        sheet: usize,
        view: &str,
        item: &str,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, view)?;
        match target.views[index].item_kind(item)? {
            SheetItemKind::Break => self.remove_view_break(sheet, view, item),
            SheetItemKind::BreakOut => self.remove_view_break_out(sheet, view, item),
            SheetItemKind::Crop => self.remove_view_crop(sheet, view),
            SheetItemKind::Slice => self.remove_view_slice(sheet, view, item),
            SheetItemKind::Overlay => self.remove_view_overlay(sheet, view, item),
            SheetItemKind::Sketch => self.remove_view_sketch(sheet, view, item),
        }
    }

    fn remove_view_sketch(
        &mut self,
        sheet: usize,
        view: &str,
        sketch: &str,
    ) -> Result<(), DrawingError> {
        let target = self.sheet_mut(sheet)?;
        let index = view_index(target, view)?;
        let slices = target.views.iter().flat_map(|it| &it.slices);
        let mut slices = slices.filter(|it| it.source_view == view && it.source_sketch == sketch);
        let user = target.views[index].user_of_sketch(sketch);
        if let Some(user) = user.or_else(|| slices.next().map(|it| it.name.clone())) {
            return Err(DrawingError(format!(
                "sketch {sketch:?}: expected a sketch that no item uses, but {user:?} uses it"
            )));
        }
        target.views[index].sketches.retain(|it| it.name != sketch);
        Ok(())
    }
}

#[cfg(test)]
#[path = "view_items_tests.rs"]
mod tests;
