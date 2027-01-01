// SPDX-License-Identifier: GPL-2.0-only
//! Named settings of a feature panel, and the settings with which a new feature starts
//! (#4424, #4425, #4401).
//!
//! A preset keeps the values of the panel, but not the selected geometry: a face or a profile
//! belongs to one document, and a preset is for all documents of the user.

use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use serde::{Deserialize, Serialize};
use std::{cmp::Reverse, collections::BTreeMap};

/// One kept value of a panel field.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PresetValue {
    Choice(String),
    Toggle(bool),
    Expression(String),
}

impl From<PresetValue> for PanelValue {
    fn from(value: PresetValue) -> Self {
        match value {
            PresetValue::Choice(option) => Self::Choice(option),
            PresetValue::Toggle(checked) => Self::Toggle(checked),
            PresetValue::Expression(text) => Self::Expression(text),
        }
    }
}

/// The values of a panel by field, without the selected geometry.
pub type PanelSettings = BTreeMap<String, PresetValue>;

/// The settings that a panel shows now.
///
/// # Example
/// ```
/// use oblikovati_command_core::PropertyPanelSpec;
/// use oblikovati_gui::declarative::panel_presets::panel_settings;
/// let panel = PropertyPanelSpec::new("Create.Extrude", "Extrude");
/// assert!(panel_settings(&panel).is_empty(), "the panel has no fields");
/// ```
pub fn panel_settings(panel: &PropertyPanelSpec) -> PanelSettings {
    let controls = panel.sections.iter().flat_map(|section| &section.controls);
    controls.filter_map(kept_value).collect()
}

fn kept_value(control: &PanelControlSpec) -> Option<(String, PresetValue)> {
    let value = match control {
        PanelControlSpec::QuantityInput { expression, .. } => {
            PresetValue::Expression(expression.clone())
        }
        PanelControlSpec::EnumChoice { selected, .. } => PresetValue::Choice(selected.clone()),
        PanelControlSpec::Toggle { checked, .. } => PresetValue::Toggle(*checked),
        _ => return None,
    };
    Some((control.id().to_owned(), value))
}

/// The name that a new preset gets: the behavior of the feature in the order of the panel. The
/// operation is not in the name, because it follows the model.
fn settings_name(panel: &PropertyPanelSpec) -> String {
    let behavior = panel.sections.iter().filter(|it| it.id == "behavior");
    let controls = behavior.flat_map(|section| &section.controls);
    let named = controls.filter(|control| control.id() != "boolean");
    let words = named
        .filter_map(kept_value)
        .filter_map(|(_, value)| match value {
            PresetValue::Choice(text) | PresetValue::Expression(text) => Some(text),
            PresetValue::Toggle(_) => None,
        });
    let words: Vec<_> = words.collect();
    match words.is_empty() {
        true => "Preset".into(),
        false => words.join("_"),
    }
}

/// The order of the names in the list of presets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PresetOrder {
    #[default]
    RecentlyUsed,
    DateCreated,
    Alphanumeric,
    LastModified,
}

impl PresetOrder {
    /// Each order with its name in the menu.
    pub const ALL: [(Self, &'static str); 4] = [
        (Self::RecentlyUsed, "Recently Used"),
        (Self::DateCreated, "Date Created"),
        (Self::Alphanumeric, "Alphanumeric"),
        (Self::LastModified, "Last Modified"),
    ];
}

/// The settings with which the panel of a new feature opens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FirstSettings {
    LastUsed,
    CurrentPreset,
    #[default]
    NoPreset,
}

impl FirstSettings {
    /// Each choice with its name in the menu.
    pub const ALL: [(Self, &'static str); 3] = [
        (Self::LastUsed, "Last Used"),
        (Self::CurrentPreset, "Use Current Preset"),
        (Self::NoPreset, "No Preset"),
    ];
}

/// What the user did in the row of presets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PresetAction {
    /// `None` is "No Preset": the panel keeps its values.
    Select(Option<String>),
    SaveNew,
    SaveCurrent,
    Rename(String),
    DeleteCurrent,
    Sort(PresetOrder),
    StartWith(FirstSettings),
    Hide(bool),
}

/// The row of presets as the panel shows it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PresetRow {
    pub names: Vec<String>,
    pub current: Option<String>,
    pub order: PresetOrder,
    pub first_settings: FirstSettings,
    pub is_hidden: bool,
}

impl PresetRow {
    /// The text of the list when no preset is selected.
    pub const NO_PRESET: &str = "No Preset";
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PanelPreset {
    name: String,
    settings: PanelSettings,
    created: u64,
    modified: u64,
    used: u64,
}

/// The presets of one command.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct CommandPresets {
    presets: Vec<PanelPreset>,
    order: PresetOrder,
    first_settings: FirstSettings,
    /// The preset that "Use Current Preset" gives to a new feature.
    first_preset: Option<String>,
    last_used: PanelSettings,
    /// The number of the last change: it gives an order that no clock of the computer can break.
    changes: u64,
    /// The preset in the open panel.
    #[serde(skip)]
    current: Option<String>,
}

impl CommandPresets {
    fn find(&self, name: Option<&String>) -> Option<&PanelPreset> {
        self.presets
            .iter()
            .find(|preset| Some(&preset.name) == name)
    }

    fn require_current(&mut self) -> Result<&mut PanelPreset, String> {
        let name = self.current.clone();
        let mut presets = self.presets.iter_mut();
        let found = presets.find(|preset| Some(&preset.name) == name.as_ref());
        found.ok_or_else(|| format!("preset: expected a selected preset, got {name:?}"))
    }

    fn names(&self) -> Vec<String> {
        let mut presets: Vec<_> = self.presets.iter().collect();
        match self.order {
            PresetOrder::RecentlyUsed => presets.sort_by_key(|it| Reverse(it.used)),
            PresetOrder::DateCreated => presets.sort_by_key(|it| Reverse(it.created)),
            PresetOrder::LastModified => presets.sort_by_key(|it| Reverse(it.modified)),
            PresetOrder::Alphanumeric => {
                presets.sort_by_cached_key(|it| (it.name.to_lowercase(), it.name.clone()));
            }
        }
        presets.into_iter().map(|it| it.name.clone()).collect()
    }

    fn save_new(&mut self, panel: &PropertyPanelSpec) {
        let wanted = settings_name(panel);
        let is_free = |name: &String| self.find(Some(name)).is_none();
        let numbered = (2_u32..).map(|number| format!("{wanted} ({number})"));
        let mut names = std::iter::once(wanted.clone()).chain(numbered);
        let name = names.find(is_free).unwrap_or(wanted);
        let now = self.changes;
        self.presets.push(PanelPreset {
            name: name.clone(),
            settings: panel_settings(panel),
            created: now,
            modified: now,
            used: now,
        });
        self.current = Some(name);
    }

    fn rename(&mut self, name: &str) -> Result<(), String> {
        let name = name.trim().to_owned();
        let is_current = self.current.as_ref() == Some(&name);
        let is_taken = !is_current && self.find(Some(&name)).is_some();
        // The list shows this text when no preset is selected.
        if name.is_empty() || name == PresetRow::NO_PRESET || is_taken {
            return Err(format!("preset name: expected a new name, got {name:?}"));
        }
        let before = self.current.clone();
        let now = self.changes;
        let preset = self.require_current()?;
        (preset.name, preset.modified) = (name.clone(), now);
        if self.first_preset == before {
            self.first_preset = Some(name.clone());
        }
        self.current = Some(name);
        Ok(())
    }

    fn select(&mut self, name: Option<String>) -> Result<PanelSettings, String> {
        let before = std::mem::replace(&mut self.current, name);
        if self.current.is_none() {
            return Ok(PanelSettings::new());
        }
        let now = self.changes;
        let chosen = self.require_current().map(|preset| {
            preset.used = now;
            preset.settings.clone()
        });
        if chosen.is_err() {
            self.current = before;
        }
        chosen
    }

    fn delete_current(&mut self) -> Result<(), String> {
        let name = self.require_current()?.name.clone();
        self.presets.retain(|preset| preset.name != name);
        self.current = None;
        if self.first_preset.as_ref() == Some(&name) {
            (self.first_preset, self.first_settings) = (None, FirstSettings::NoPreset);
        }
        Ok(())
    }

    fn save_current(&mut self, panel: &PropertyPanelSpec) -> Result<(), String> {
        let now = self.changes;
        let preset = self.require_current()?;
        (preset.settings, preset.modified) = (panel_settings(panel), now);
        Ok(())
    }

    fn start_with(&mut self, first: FirstSettings) -> Result<(), String> {
        if first == FirstSettings::CurrentPreset {
            self.first_preset = Some(self.require_current()?.name.clone());
        }
        self.first_settings = first;
        Ok(())
    }
}

/// The presets of all commands, as the profile of the user keeps them.
///
/// # Example
/// ```
/// use oblikovati_command_core::PropertyPanelSpec;
/// use oblikovati_gui::declarative::panel_presets::{PanelPresets, PresetAction};
/// let mut presets = PanelPresets::default();
/// let panel = PropertyPanelSpec::new("Create.Extrude", "Extrude");
/// presets.apply(&PresetAction::SaveNew, &panel).unwrap();
/// let row = presets.row("Create.Extrude");
/// assert_eq!(row.current.as_ref(), row.names.first());
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct PanelPresets {
    is_hidden: bool,
    commands: BTreeMap<String, CommandPresets>,
}

impl PanelPresets {
    /// The row that the panel of `command` shows.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::panel_presets::PanelPresets;
    /// let row = PanelPresets::default().row("Create.Extrude");
    /// assert!(row.names.is_empty() && row.current.is_none());
    /// ```
    pub fn row(&self, command: &str) -> PresetRow {
        let own = self.commands.get(command).cloned().unwrap_or_default();
        PresetRow {
            names: own.names(),
            current: own.current,
            order: own.order,
            first_settings: own.first_settings,
            is_hidden: self.is_hidden,
        }
    }

    /// Do what the user asked in the row of `panel`, and give the settings that the panel must
    /// take. An error leaves the presets as they were.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::declarative::panel_presets::{PanelPresets, PresetAction};
    /// let panel = PropertyPanelSpec::new("Create.Extrude", "Extrude");
    /// let mut presets = PanelPresets::default();
    /// presets.apply(&PresetAction::SaveNew, &panel).unwrap();
    /// assert!(presets.apply(&PresetAction::Rename(String::new()), &panel).is_err());
    /// ```
    pub fn apply(
        &mut self,
        action: &PresetAction,
        panel: &PropertyPanelSpec,
    ) -> Result<PanelSettings, String> {
        let mut next = self
            .commands
            .get(&panel.command_id)
            .cloned()
            .unwrap_or_default();
        next.changes += 1;
        let taken = self.apply_to_command(&mut next, action, panel)?;
        self.commands.insert(panel.command_id.clone(), next);
        Ok(taken)
    }

    fn apply_to_command(
        &mut self,
        next: &mut CommandPresets,
        action: &PresetAction,
        panel: &PropertyPanelSpec,
    ) -> Result<PanelSettings, String> {
        let mut taken = PanelSettings::new();
        match action {
            PresetAction::Select(name) => taken = next.select(name.clone())?,
            PresetAction::SaveNew => next.save_new(panel),
            PresetAction::SaveCurrent => next.save_current(panel)?,
            PresetAction::Rename(name) => next.rename(name)?,
            PresetAction::DeleteCurrent => next.delete_current()?,
            PresetAction::Sort(order) => next.order = *order,
            PresetAction::StartWith(first) => next.start_with(*first)?,
            PresetAction::Hide(hidden) => self.is_hidden = *hidden,
        }
        Ok(taken)
    }

    /// Keep the settings of a feature that the user accepted.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::panel_presets::{FirstSettings, PanelPresets, PanelSettings, PresetAction};
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// let panel = PropertyPanelSpec::new("Create.Extrude", "Extrude");
    /// let mut presets = PanelPresets::default();
    /// let last_used = PresetAction::StartWith(FirstSettings::LastUsed);
    /// presets.apply(&last_used, &panel).unwrap();
    /// presets.note_used("Create.Extrude", PanelSettings::new());
    /// assert!(presets.first_settings("Create.Extrude").is_empty());
    /// ```
    pub fn note_used(&mut self, command: &str, settings: PanelSettings) {
        let own = self.commands.entry(command.to_owned()).or_default();
        own.last_used = settings;
    }

    /// Open each panel with its default values again. The named presets stay.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::panel_presets::{PanelPresets, PanelSettings};
    /// let mut presets = PanelPresets::default();
    /// presets.note_used("Create.Extrude", PanelSettings::new());
    /// presets.forget_used();
    /// assert!(presets.first_settings("Create.Extrude").is_empty());
    /// ```
    pub fn forget_used(&mut self) {
        for own in self.commands.values_mut() {
            own.last_used.clear();
            (own.first_settings, own.first_preset) = Default::default();
            own.current = None;
        }
    }

    /// The settings for the panel of a new feature. The row shows the preset that gives them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::declarative::panel_presets::PanelPresets;
    /// let mut presets = PanelPresets::default();
    /// assert!(presets.first_settings("Create.Extrude").is_empty());
    /// ```
    pub fn first_settings(&mut self, command: &str) -> PanelSettings {
        let Some(own) = self.commands.get_mut(command) else {
            return PanelSettings::new();
        };
        own.current = None;
        match own.first_settings {
            FirstSettings::NoPreset => PanelSettings::new(),
            FirstSettings::LastUsed => own.last_used.clone(),
            FirstSettings::CurrentPreset => {
                own.current.clone_from(&own.first_preset);
                own.find(own.first_preset.as_ref())
                    .map(|preset| preset.settings.clone())
                    .unwrap_or_default()
            }
        }
    }

    /// The panel of an existing feature opens with the values of the feature.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::PropertyPanelSpec;
    /// use oblikovati_gui::declarative::panel_presets::{PanelPresets, PresetAction};
    /// let panel = PropertyPanelSpec::new("Create.Extrude", "Extrude");
    /// let mut presets = PanelPresets::default();
    /// presets.apply(&PresetAction::SaveNew, &panel).unwrap();
    /// presets.show_no_preset("Create.Extrude");
    /// assert_eq!(presets.row("Create.Extrude").current, None);
    /// ```
    pub fn show_no_preset(&mut self, command: &str) {
        if let Some(own) = self.commands.get_mut(command) {
            own.current = None;
        }
    }
}
