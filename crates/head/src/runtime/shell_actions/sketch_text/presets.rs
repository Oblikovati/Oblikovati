// SPDX-License-Identifier: GPL-2.0-only
//! The named texts of the Format Text window, and what a new text starts with (#4429).

use super::content::TextContent;
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_gui::{
    GuiNewTextPreset, GuiSketchTextChoice as Choice, GuiTextPresetOrder, GuiTextPresets,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A name and the content and format that it stands for.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Preset {
    name: String,
    content: TextContent,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
enum NewText {
    #[default]
    Blank,
    LastUsed,
    Named(String),
}

/// What stays for the next start of the application.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct SavedPresets {
    /// The preset that the user used last is the first one.
    presets: Vec<Preset>,
    is_by_name: bool,
    new_text: NewText,
}

/// A text of an open document.
pub(super) type TextKey = (DocumentId, DocumentSketchId, u64);

/// The content of the window together with the name of its preset, which can be empty.
#[derive(Clone, Debug, Default)]
pub(super) struct NamedContent {
    pub content: TextContent,
    pub preset: String,
    pub is_last_used: bool,
}

/// All presets, and the preset of each text that got one.
#[derive(Default)]
pub(super) struct TextPresets {
    pub saved: SavedPresets,
    last_used: Option<NamedContent>,
    owners: BTreeMap<TextKey, String>,
}

fn unknown_control(id: &str, option: &str) -> String {
    format!("Format Text: {id:?} {option:?}: expected a known control")
}

impl TextPresets {
    fn find(&self, name: &str) -> Option<&Preset> {
        self.saved.presets.iter().find(|preset| preset.name == name)
    }

    fn named(&self, name: &str) -> Result<NamedContent, String> {
        let known = || self.saved.presets.iter().map(|it| &it.name);
        let found = self.find(name).ok_or_else(|| {
            let known: Vec<&String> = known().collect();
            format!("Preset {name:?}: expected one of {known:?}")
        })?;
        Ok(NamedContent {
            content: found.content.clone(),
            preset: name.to_owned(),
            is_last_used: false,
        })
    }

    fn last_used(&self) -> NamedContent {
        self.last_used.clone().unwrap_or_default()
    }

    /// What a new text starts with.
    pub(super) fn new_text(&self) -> NamedContent {
        match &self.saved.new_text {
            NewText::Blank => NamedContent::default(),
            NewText::LastUsed => self.last_used(),
            NewText::Named(name) => self.named(name).unwrap_or_default(),
        }
    }

    /// The content for a row of the list. Without a preset the window keeps its content.
    pub(super) fn choose(
        &mut self,
        row: &str,
        current: &TextContent,
    ) -> Result<NamedContent, String> {
        let chosen = match row {
            GuiTextPresets::NO_PRESET => NamedContent {
                content: current.clone(),
                ..Default::default()
            },
            GuiTextPresets::LAST_USED => self.last_used(),
            name => self.named(name)?,
        };
        self.note_use(&chosen.preset);
        Ok(chosen)
    }

    /// Do the command of one preset control; true when the window got a different text.
    pub(super) fn change(
        &mut self,
        id: &str,
        option: &str,
        now: &mut NamedContent,
    ) -> Result<bool, String> {
        match id {
            Choice::PRESET => {
                *now = self.choose(option, &now.content)?;
                return Ok(true);
            }
            Choice::NEW_PRESET => {
                self.save(option, &now.content);
                (now.preset, now.is_last_used) = (option.to_owned(), false);
            }
            id => self.change_list(id, option, now)?,
        }
        Ok(false)
    }

    fn change_list(
        &mut self,
        id: &str,
        option: &str,
        now: &mut NamedContent,
    ) -> Result<(), String> {
        match id {
            Choice::RENAME_PRESET => {
                self.rename(&now.preset, option)?;
                option.clone_into(&mut now.preset);
            }
            Choice::SAVE_PRESET => self.save(&now.preset, &now.content),
            Choice::DELETE_PRESET => self.delete(&std::mem::take(&mut now.preset)),
            Choice::PRESET_ORDER => self.set_order(option),
            Choice::NEW_TEXT_PRESET => self.set_new_text(option, &now.preset),
            id => return Err(unknown_control(id, option)),
        }
        Ok(())
    }

    fn note_use(&mut self, name: &str) {
        let presets = &mut self.saved.presets;
        if let Some(at) = presets.iter().position(|preset| preset.name == name) {
            presets[..=at].rotate_right(1);
        }
    }

    /// Keep the content under a name; a preset that has the name gets the new content.
    pub(super) fn save(&mut self, name: &str, content: &TextContent) {
        self.saved.presets.retain(|preset| preset.name != name);
        let preset = Preset {
            name: name.to_owned(),
            content: content.clone(),
        };
        self.saved.presets.insert(0, preset);
    }

    pub(super) fn rename(&mut self, name: &str, new_name: &str) -> Result<(), String> {
        if name != new_name && self.find(new_name).is_some() {
            return Err(format!(
                "Rename Current {new_name:?}: expected a name that no preset has"
            ));
        }
        let mut presets = self.saved.presets.iter_mut();
        let found = presets.find(|preset| preset.name == name);
        let found = found.ok_or_else(|| format!("Preset {name:?}: expected a saved preset"))?;
        new_name.clone_into(&mut found.name);
        if self.saved.new_text == NewText::Named(name.to_owned()) {
            self.saved.new_text = NewText::Named(new_name.to_owned());
        }
        let last = self.last_used.iter_mut().map(|last| &mut last.preset);
        let names = self.owners.values_mut().chain(last);
        let same = names.filter(|owner| *owner == name);
        same.for_each(|owner| new_name.clone_into(owner));
        Ok(())
    }

    pub(super) fn delete(&mut self, name: &str) {
        self.saved.presets.retain(|preset| preset.name != name);
        self.owners.retain(|_, owner| owner != name);
        if self.saved.new_text == NewText::Named(name.to_owned()) {
            self.saved.new_text = NewText::Blank;
        }
        if let Some(last) = self.last_used.as_mut().filter(|last| last.preset == name) {
            last.preset.clear();
        }
    }

    pub(super) fn set_order(&mut self, row: &str) {
        self.saved.is_by_name = row == GuiTextPresets::NAME_ORDER;
    }

    /// Choose what a new text starts with; `current` is the preset of the window.
    pub(super) fn set_new_text(&mut self, row: &str, current: &str) {
        self.saved.new_text = match row {
            GuiTextPresets::LAST_USED => NewText::LastUsed,
            GuiTextPresets::CURRENT_PRESET => NewText::Named(current.to_owned()),
            _ => NewText::Blank,
        };
    }

    /// The user accepted this content for a text.
    pub(super) fn note_accepted(&mut self, text: TextKey, accepted: NamedContent) {
        self.note_use(&accepted.preset);
        match accepted.preset.is_empty() {
            true => self.owners.remove(&text),
            false => self.owners.insert(text, accepted.preset.clone()),
        };
        self.last_used = Some(NamedContent {
            is_last_used: true,
            ..accepted
        });
    }

    /// The preset that a text got when the user accepted it.
    pub(super) fn owner(&self, text: TextKey) -> String {
        self.owners.get(&text).cloned().unwrap_or_default()
    }

    /// The presets as the window shows them for this content.
    pub(super) fn shown(&self, current: &NamedContent) -> GuiTextPresets {
        let preset = self.find(&current.preset);
        let names = self.saved.presets.iter().map(|preset| preset.name.clone());
        GuiTextPresets {
            names: names.collect(),
            selected: current.preset.clone(),
            is_changed: preset.is_some_and(|it| !it.content.is_same_as(&current.content)),
            is_last_used: current.is_last_used,
            order: match self.saved.is_by_name {
                true => GuiTextPresetOrder::Name,
                false => GuiTextPresetOrder::RecentlyUsed,
            },
            new_text: match &self.saved.new_text {
                NewText::Blank => GuiNewTextPreset::NoPreset,
                NewText::LastUsed => GuiNewTextPreset::LastUsed,
                NewText::Named(name) => GuiNewTextPreset::Named(name.clone()),
            },
        }
    }
}

#[cfg(test)]
#[path = "presets_tests.rs"]
mod tests;
