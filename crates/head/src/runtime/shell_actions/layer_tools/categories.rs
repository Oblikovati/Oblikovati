// SPDX-License-Identifier: GPL-2.0-only
//! Categories Lister: named sets of layers that the user shows, hides and deletes together (#4405).
//! A layer can be in more than one category. The API has no category, thus the document keeps the
//! categories as one attribute of its own: undo, save and reopen include them.

use super::{DesktopRuntime, NAME, WireRequest, options_panel, text_field, text_of};
use crate::runtime::body_flags::BodyAttribute;
use oblikovati_api::{
    types::VariantValue,
    wire::{BodyCollectionInfo, CollectionsSetPropertiesArgs, METHOD_COLLECTIONS_SET_PROPERTIES},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_workspace::DocumentFiles;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub(super) const COMMAND: &str = "Layers.CategoriesLister";
const TITLE: &str = "Categories Lister";
const CATEGORY: &str = "Category";
const NEW: &str = "New Category";
const DELETE: &str = "Delete";
const HIDE: &str = "Hide";
const SHOW: &str = "Show";
const CATEGORIES: BodyAttribute = ["oblikovati.layers", "categories"];

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct LayerCategory {
    name: String,
    hidden: bool,
    /// The identities of the layers.
    members: BTreeSet<String>,
}

impl LayerCategory {
    fn take_or_drop(&mut self, layer: &str, value: &PanelValue) {
        match value {
            PanelValue::Toggle(true) => self.members.insert(layer.into()),
            _ => self.members.remove(layer),
        };
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub(super) struct LayerCategories(Vec<LayerCategory>);

impl LayerCategories {
    fn named(&mut self, name: &str) -> Result<&mut LayerCategory, String> {
        let found = self.0.iter_mut().find(|it| it.name == name);
        found.ok_or_else(|| format!("{CATEGORY} {name:?}: expected a category of the part"))
    }

    fn has_name(&self, name: &str) -> bool {
        self.0.iter().any(|it| it.name == name)
    }

    fn free_name(&self) -> String {
        let mut names = (1..).map(|number: u64| format!("Category{number}"));
        names.find(|name| !self.has_name(name)).unwrap_or_default()
    }

    /// Add an empty category, and return its name.
    fn add(&mut self) -> String {
        let name = self.free_name();
        self.0.push(LayerCategory {
            name: name.clone(),
            ..Default::default()
        });
        name
    }

    /// A layer is hidden when one of its categories is hidden.
    fn hides(&self, layer: &str) -> bool {
        let mut hidden = self.0.iter().filter(|it| it.hidden);
        hidden.any(|it| it.members.contains(layer))
    }

    /// The name of the shown category after the user typed it; empty before the first category.
    fn take_typed_name(&mut self, open: &PropertyPanelSpec) -> Result<String, String> {
        let shown = shown_category(open);
        if shown.is_empty() {
            return Ok(shown);
        }
        let name = text_of(open, NAME)?;
        self.rename(&shown, name)?;
        Ok(name.into())
    }

    fn rename(&mut self, old: &str, new: &str) -> Result<(), String> {
        if old == new {
            return Ok(());
        }
        if new.is_empty() || self.has_name(new) {
            return Err(format!("{CATEGORY} name {new:?}: expected a new name"));
        }
        self.named(old)?.name = new.into();
        Ok(())
    }
}

fn button(label: &str) -> PanelControlSpec {
    PanelControlSpec::Button {
        id: label.into(),
        label: label.into(),
        enabled: true,
    }
}

fn panel(
    categories: &LayerCategories,
    layers: &[BodyCollectionInfo],
    shown: &str,
) -> PropertyPanelSpec {
    let mut controls = vec![button(NEW)];
    let found = categories.0.iter().find(|it| it.name == shown);
    if let Some(found) = found.or(categories.0.first()) {
        controls.extend(category_fields(categories, found));
        controls.extend(layers.iter().map(|layer| layer_switch(layer, found)));
        controls.extend([
            button(if found.hidden { SHOW } else { HIDE }),
            button(DELETE),
        ]);
    }
    options_panel([COMMAND, TITLE], controls)
}

/// The Model Browser has a row with only the name of the layer.
fn layer_switch(layer: &BodyCollectionInfo, category: &LayerCategory) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: layer.id.clone(),
        label: format!("Layer {}", layer.name),
        checked: category.members.contains(&layer.id),
    }
}

fn category_fields(categories: &LayerCategories, shown: &LayerCategory) -> [PanelControlSpec; 2] {
    let list = PanelControlSpec::EnumChoice {
        id: CATEGORY.into(),
        label: CATEGORY.into(),
        options: categories.0.iter().map(|it| it.name.clone()).collect(),
        selected: shown.name.clone(),
        radio: false,
    };
    [list, text_field(NAME, shown.name.clone())]
}

fn visibility(layer: String, visible: bool) -> Result<WireRequest, String> {
    let args = CollectionsSetPropertiesArgs {
        id: layer,
        visible: Some(Box::new(visible)),
        ..Default::default()
    };
    WireRequest::new(METHOD_COLLECTIONS_SET_PROPERTIES, &args)
}

/// The category that the open panel shows; empty before the first category.
fn shown_category(panel: &PropertyPanelSpec) -> String {
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    let found = controls.find_map(|control| match control {
        PanelControlSpec::EnumChoice { id, selected, .. } if id == CATEGORY => Some(selected),
        _ => None,
    });
    found.cloned().unwrap_or_default()
}

/// Do what `field` asks on the category `shown`. Returns the category that the panel shows then.
fn changed(
    categories: &mut LayerCategories,
    shown: String,
    (field, value): (&str, &PanelValue),
) -> Result<String, String> {
    match field {
        NEW => return Ok(categories.add()),
        DELETE => categories.0.retain(|it| it.name != shown),
        HIDE => categories.named(&shown)?.hidden = true,
        SHOW => categories.named(&shown)?.hidden = false,
        layer => categories.named(&shown)?.take_or_drop(layer, value),
    }
    Ok(shown)
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn layer_categories(&mut self) -> Result<LayerCategories, String> {
        let Some(VariantValue::String(text)) = self.body_attributes(CATEGORIES)?.remove("") else {
            return Ok(LayerCategories::default());
        };
        let parsed = serde_json::from_str(&text);
        parsed.map_err(|cause| format!("layer categories {text:?}: expected a list: {cause}"))
    }

    pub(super) fn open_categories(&mut self) -> Result<(), String> {
        let panel = panel(&self.layer_categories()?, &self.listed_layers()?, "");
        self.open_layer_panel(panel);
        Ok(())
    }

    /// The name waits for OK or for the next button; all other fields work at once.
    pub(in crate::runtime) fn edit_category_panel(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        let spec = self.shell.property_panel().active_spec().cloned();
        let Some(open) = spec.filter(|it| it.command_id == COMMAND && field != NAME) else {
            return false;
        };
        let done = match (field, value) {
            (CATEGORY, PanelValue::Choice(name)) => self.show_layer_category(name),
            _ => self.change_category(&open, Some((field, value))),
        };
        if let Err(cause) = done {
            self.status_message = cause;
        }
        self.refresh_layer_rows();
        true
    }

    fn show_layer_category(&mut self, name: &str) -> Result<(), String> {
        let panel = panel(&self.layer_categories()?, &self.listed_layers()?, name);
        self.shell.update_property_panel(panel);
        Ok(())
    }

    /// Take the typed name, and then do what the `field` asks, as one undo step.
    pub(super) fn change_category(
        &mut self,
        open: &PropertyPanelSpec,
        field: Option<(&str, &PanelValue)>,
    ) -> Result<(), String> {
        let old = self.layer_categories()?;
        let mut new = old.clone();
        let mut shown = new.take_typed_name(open)?;
        if let Some(field) = field {
            shown = changed(&mut new, shown, field)?;
        }
        if old != new {
            self.in_one_step(TITLE, |rt| rt.write_categories(&old, &new))?;
            self.sync_display_from_workspace()?;
        }
        self.show_layer_category(&shown)
    }

    fn write_categories(
        &mut self,
        old: &LayerCategories,
        new: &LayerCategories,
    ) -> Result<(), String> {
        let text = serde_json::to_string(new).map_err(|cause| format!("{TITLE}: {cause}"))?;
        let value = (!new.0.is_empty()).then_some(VariantValue::String(text));
        self.write_body_attribute(CATEGORIES, "", value)?;
        for layer in self.listed_layers()? {
            let hides = new.hides(&layer.id);
            if old.hides(&layer.id) != hides {
                self.request_reply(&visibility(layer.id, !hides)?)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "categories_tests.rs"]
mod tests;
