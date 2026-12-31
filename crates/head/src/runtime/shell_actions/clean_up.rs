// SPDX-License-Identifier: GPL-2.0-only
//! Clean Up: delete the unused objects of a part by category, in one undo step (#4405).

use super::{WireRequest, body_visibility::is_picked, scene_delete};
use crate::runtime::{DesktopRuntime, prompt_preferences};
use oblikovati_api::wire::{
    BodyCollectionInfo, BodyInfo, CollectionsDeleteArgs, METHOD_COLLECTIONS_DELETE,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::{CLEAN_UP_TITLE, notice_command};
use oblikovati_workspace::DocumentFiles;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, path::Path};

const COMMAND: &str = "Edit.CleanUp";
const NO_PART: &str = "Clean Up: expected an open part";
/// The key in `options.yaml`.
const SECTION: &str = "clean_up";
/// One deletion can make a different object unused.
const MOST_PASSES: usize = 5;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
enum Category {
    EmptyLayers,
    UnusedShaders,
    UnusedCurves,
    Locators,
}

impl Category {
    /// In the sequence of the panel.
    const ALL: [Self; 4] = [
        Self::EmptyLayers,
        Self::UnusedShaders,
        Self::UnusedCurves,
        Self::Locators,
    ];

    /// The text of the switch, which is also the name of its field.
    const fn label(self) -> &'static str {
        match self {
            Self::EmptyLayers => "Delete Empty Layers and Folders",
            Self::UnusedShaders => "Delete Unused Shaders",
            Self::UnusedCurves => "Delete Unused Curves on Surface",
            Self::Locators => "Delete Locators",
        }
    }
}

/// The categories that the user switched off. The profile of the user keeps them.
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(in crate::runtime) struct CleanUpChoice {
    skipped: BTreeSet<Category>,
}

impl CleanUpChoice {
    fn takes(&self, category: Category) -> bool {
        !self.skipped.contains(&category)
    }

    fn switch(&mut self, field: &str, on: bool) {
        let category = Category::ALL.into_iter().find(|it| it.label() == field);
        match category {
            Some(category) if on => drop(self.skipped.remove(&category)),
            Some(category) => drop(self.skipped.insert(category)),
            None => {}
        }
    }

    fn panel(&self) -> PropertyPanelSpec {
        let switches = Category::ALL.map(|category| PanelControlSpec::Toggle {
            id: category.label().into(),
            label: category.label().into(),
            checked: self.takes(category),
        });
        let mut panel = PropertyPanelSpec::new(COMMAND, "Cleanup Options");
        panel.sections = vec![PanelSection {
            id: "categories".into(),
            title: "Categories".into(),
            collapsed: false,
            controls: switches.into(),
        }];
        panel
    }
}

/// The objects that one pass deletes.
#[derive(Debug, Default)]
struct Unused {
    locators: Vec<u64>,
    curves: Vec<DatumFeatureId>,
    shaders: Vec<String>,
    layers: Vec<String>,
}

/// The number of objects of each category.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
struct Counts([usize; 4]);

impl Counts {
    fn of(unused: &Unused) -> Self {
        Self([
            unused.locators.len(),
            unused.curves.len(),
            unused.shaders.len(),
            unused.layers.len(),
        ])
    }

    fn add(&mut self, other: Self) {
        for (sum, more) in self.0.iter_mut().zip(other.0) {
            *sum += more;
        }
    }

    fn text(self) -> String {
        let names = ["locators", "curves on surface", "shaders", "layers"];
        let rows = names.iter().zip(self.0);
        let rows: Vec<String> = rows
            .map(|(name, count)| format!("{count} {name}"))
            .collect();
        rows.join(", ")
    }
}

/// Remove from `bodies` the `curves` that no locator follows and that are not on a locked layer.
fn take_free_curves(
    bodies: &mut Vec<BodyInfo>,
    layers: &[BodyCollectionInfo],
    curves: &[DatumFeatureId],
    followed: &[String],
) -> Vec<DatumFeatureId> {
    // The list of the bodies has no vertices, thus a locator at a vertex keeps all curves.
    if followed.iter().any(|item| item.starts_with("vertex:")) {
        return Vec::new();
    }
    let is_free = |body: &mut BodyInfo| {
        let is_curve = curves.contains(&DatumFeatureId(body.feature_id));
        is_curve && !is_picked(body, followed) && !scene_delete::is_locked(body, layers)
    };
    let free = bodies.extract_if(.., is_free);
    free.map(|body| DatumFeatureId(body.feature_id)).collect()
}

/// The saved switches of the user.
pub(in crate::runtime) fn load(options: &Path) -> Result<CleanUpChoice, String> {
    let stored = prompt_preferences::load_section(options, SECTION)?;
    Ok(stored.unwrap_or_default())
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Run a command of this module; `false` when `command` is another command.
    pub(super) fn try_clean_up_command(&mut self, command: &str) -> Result<bool, String> {
        match command {
            COMMAND => self.open_clean_up_panel()?,
            _ if Some(command) == notice_command(CLEAN_UP_TITLE) => self.clean_up()?,
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn open_clean_up_panel(&mut self) -> Result<(), String> {
        if !self.is_active_part() {
            return Err(NO_PART.into());
        }
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        let panel = self.frame.clean_up.panel();
        self.shell.open_property_panel(panel);
        self.status_message = "Select what to delete".into();
        Ok(())
    }

    pub(in crate::runtime) fn clean_up_panel_is_open(&self) -> bool {
        let spec = self.shell.property_panel().active_spec();
        spec.is_some_and(|spec| spec.command_id == COMMAND)
    }

    /// `false` when another panel is open.
    pub(in crate::runtime) fn edit_clean_up_panel(
        &mut self,
        field: &str,
        value: &PanelValue,
    ) -> bool {
        if !self.clean_up_panel_is_open() {
            return false;
        }
        if let PanelValue::Toggle(on) = value {
            self.frame.clean_up.switch(field, *on);
        }
        let panel = self.frame.clean_up.panel();
        self.shell.update_property_panel(panel);
        true
    }

    /// Keep the switches, and ask before the objects go away.
    pub(in crate::runtime) fn commit_clean_up_panel(&mut self) -> bool {
        if !self.clean_up_panel_is_open() {
            return false;
        }
        self.shell.close_property_panel();
        let kept = self.keep_clean_up_choice();
        if let Err(cause) = kept.and_then(|()| self.ask_clean_up()) {
            self.status_message = cause;
        }
        true
    }

    /// Without an options file the switches stay in effect for this session.
    fn keep_clean_up_choice(&self) -> Result<(), String> {
        let Some(options) = &self.frame.prompt_prefs_path else {
            return Ok(());
        };
        prompt_preferences::save_section(options, SECTION, &self.frame.clean_up)
    }

    fn ask_clean_up(&mut self) -> Result<(), String> {
        let counts = Counts::of(&self.unused_objects()?);
        if counts == Counts::default() {
            self.status_message = scene_delete::NOTHING.into();
            return Ok(());
        }
        self.ask_deletion(CLEAN_UP_TITLE, &format!("Delete {}?", counts.text()));
        Ok(())
    }

    fn clean_up(&mut self) -> Result<(), String> {
        self.clear_picked_items()?;
        let mut deleted = Counts::default();
        self.in_one_step(CLEAN_UP_TITLE, |rt| {
            for _ in 0..MOST_PASSES {
                let unused = rt.unused_objects()?;
                let counts = Counts::of(&unused);
                if counts == Counts::default() {
                    break;
                }
                rt.delete_unused(&unused)?;
                deleted.add(counts);
            }
            Ok(())
        })?;
        self.status_message = format!("{} deleted", deleted.text());
        Ok(())
    }

    /// A layer counts as empty when this pass deletes all of its curves. A locked layer stays.
    fn unused_objects(&mut self) -> Result<Unused, String> {
        let choice = self.frame.clean_up.clone();
        let (mut bodies, layers) = (self.listed_bodies()?, self.listed_layers()?);
        let mut unused = self.unused_without_bodies(&choice)?;
        if choice.takes(Category::UnusedCurves) {
            let (curves, mut followed) = self.surface_curves()?;
            if choice.takes(Category::Locators) {
                followed.clear();
            }
            unused.curves = take_free_curves(&mut bodies, &layers, &curves, &followed);
        }
        if choice.takes(Category::EmptyLayers) {
            unused.layers = scene_delete::empty_layers(layers, &bodies);
        }
        Ok(unused)
    }

    fn unused_without_bodies(&self, choice: &CleanUpChoice) -> Result<Unused, String> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let part = part.ok_or(NO_PART)?.document();
        let mut unused = Unused::default();
        if choice.takes(Category::Locators) {
            unused.locators = part.locator_names().iter().map(|it| it.0).collect();
        }
        if choice.takes(Category::UnusedShaders) {
            unused.shaders = part.unused_appearances();
        }
        Ok(unused)
    }

    /// The unused curves on a surface, and the items that the locators follow.
    fn surface_curves(&self) -> Result<(Vec<DatumFeatureId>, Vec<String>), String> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let part = part.ok_or(NO_PART)?.document();
        Ok((part.unused_surface_curves(), part.locator_items()))
    }

    fn delete_all_locators(&mut self, unused: &Unused) -> Result<(), String> {
        let document = self.workspace.active_document_id();
        let document = document.ok_or(NO_PART)?;
        let deleted = self
            .workspace
            .edit_part(document, "Delete Locators", |part| {
                let mut locators = unused.locators.iter();
                locators.try_for_each(|id| part.delete_locator(*id))
            });
        deleted.map(|_| ()).map_err(|cause| cause.to_string())
    }

    fn delete_unused(&mut self, unused: &Unused) -> Result<(), String> {
        if !unused.locators.is_empty() {
            self.delete_all_locators(unused)?;
        }
        for curve in unused.curves.iter().rev() {
            let request = self.feature_deletion(*curve)?;
            self.request_reply(&request)?;
        }
        for shader in &unused.shaders {
            self.workspace.delete_appearance(shader)?;
        }
        for id in unused.layers.iter().cloned() {
            let args = CollectionsDeleteArgs { id };
            self.request_reply(&WireRequest::new(METHOD_COLLECTIONS_DELETE, &args)?)?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "clean_up_tests.rs"]
mod tests;
