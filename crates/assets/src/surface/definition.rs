// SPDX-License-Identifier: GPL-2.0-only
//! The saved settings of one appearance and the rules for a change.

use super::{
    families::{FAMILIES, Family},
    picture::{StoredPicture, supplied},
    schema::{Field, Kind, Rule, Section},
    texture::{SurfaceTexture, sections_of},
    values::{Stored, StoredValues, Values, accept, find_field, wrong_value},
};
use oblikovati_command_core::SurfaceValue;
use std::collections::BTreeMap;

/// The kind of an appearance, the values that differ from a new one, and its textures.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(try_from = "SavedSurface", into = "SavedSurface")]
pub struct SurfaceDefinition {
    pub(super) family: &'static Family,
    pub(super) values: StoredValues,
    pub(super) textures: BTreeMap<String, SurfaceTexture>,
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
struct SavedSurface {
    family: String,
    #[serde(default)]
    values: StoredValues,
    #[serde(default)]
    textures: BTreeMap<String, SurfaceTexture>,
}

impl TryFrom<SavedSurface> for SurfaceDefinition {
    type Error = String;

    fn try_from(saved: SavedSurface) -> Result<Self, String> {
        let family = find_family(&saved.family)?;
        for texture in saved.textures.values() {
            sections_of(&texture.kind)
                .ok_or_else(|| format!("texture {:?}: expected a known kind", texture.kind))?;
        }
        Ok(Self {
            family,
            values: saved.values,
            textures: saved.textures,
        })
    }
}

impl From<SurfaceDefinition> for SavedSurface {
    fn from(definition: SurfaceDefinition) -> Self {
        Self {
            family: definition.family.name.into(),
            values: definition.values,
            textures: definition.textures,
        }
    }
}

fn find_family(name: &str) -> Result<&'static Family, String> {
    let mut known = FAMILIES.iter();
    known.find(|family| family.name == name).ok_or_else(|| {
        let names: Vec<_> = FAMILIES.iter().map(|family| family.name).collect();
        format!("appearance kind {name:?}: expected one of {names:?}")
    })
}

impl SurfaceDefinition {
    /// The kinds in the order of the creation menu.
    ///
    /// Example: `SurfaceDefinition::kinds().next()` is `Some("Generic")`.
    pub fn kinds() -> impl Iterator<Item = &'static str> {
        FAMILIES.iter().map(|family| family.name)
    }

    /// The first settings of a new appearance; example: `SurfaceDefinition::new("Metal")?`.
    pub fn new(kind: &str) -> Result<Self, String> {
        let family = find_family(kind)?;
        let mut textures = BTreeMap::new();
        for field in family.sections.iter().flat_map(|section| section.fields) {
            if let Kind::Image(Some(name)) = field.kind {
                textures.insert(field.id.to_owned(), supplied(name)?);
            }
        }
        Ok(Self {
            family,
            values: StoredValues::new(),
            textures,
        })
    }

    /// The name of the kind; example: `definition.kind() == "Ceramic"`.
    pub fn kind(&self) -> &'static str {
        self.family.name
    }

    pub(super) fn read(&self) -> Values<'_> {
        Values {
            sections: self.family.sections,
            stored: &self.values,
        }
    }

    /// The texture of a slot whose section has an effect.
    pub(super) fn active_texture(&self, slot: &str) -> Option<&SurfaceTexture> {
        let section = self.section_of(slot)?;
        let field = find_field(self.family.sections, slot)?;
        let is_used = self.read().is_on(section.id) && self.read().shows(field);
        self.textures.get(slot).filter(|_| is_used)
    }

    fn section_of(&self, field: &str) -> Option<&'static Section> {
        let mut sections = self.family.sections.iter();
        sections.find(|section| section.fields.iter().any(|it| it.id == field))
    }

    pub(super) fn put<'a>(&mut self, values: impl IntoIterator<Item = (&'a str, Stored)>) {
        let values = values.into_iter();
        self.values
            .extend(values.map(|(id, value)| (id.to_owned(), value)));
    }

    /// Give a value to a field of the appearance, or to a field of the texture in `slot`. The
    /// answer is an empty image slot that needs a picture file.
    pub(super) fn change(
        &mut self,
        slot: Option<&str>,
        id: &str,
        value: SurfaceValue,
    ) -> Result<Option<String>, String> {
        if let Some(slot) = slot {
            return self.change_texture(slot, id, value);
        }
        if let Some(section) = self.family.sections.iter().find(|s| s.id == id) {
            return self.switch(section, value);
        }
        let field = find_field(self.family.sections, id).ok_or_else(|| {
            format!(
                "appearance field {id:?}: expected a field of {}",
                self.family.name
            )
        })?;
        self.change_field(field, value)
    }

    fn change_field(
        &mut self,
        field: &Field,
        value: SurfaceValue,
    ) -> Result<Option<String>, String> {
        if let Kind::Image(_) = field.kind {
            return self.fill_slot(field, value);
        }
        if let Some(slot) = self.empty_slot_for(field, &value) {
            return Ok(Some(slot.to_owned()));
        }
        self.values.extend(accept(field, value)?);
        Ok(None)
    }

    /// A choice that only a picture gives an effect must not become active without the picture.
    fn empty_slot_for(&self, field: &Field, value: &SurfaceValue) -> Option<&'static str> {
        let SurfaceValue::Choice(chosen) = value else {
            return None;
        };
        let fields = self
            .family
            .sections
            .iter()
            .flat_map(|section| section.fields);
        fields
            .filter(|it| matches!(it.kind, Kind::Image(_)))
            .filter(|it| needs_choice(it, field.id, chosen))
            .map(|it| it.id)
            .find(|slot| !self.textures.contains_key(*slot))
    }

    fn switch(&mut self, section: &Section, value: SurfaceValue) -> Result<Option<String>, String> {
        let SurfaceValue::Flag(is_on) = value else {
            return Err(format!(
                "section {:?} got {value:?}: expected a flag",
                section.id
            ));
        };
        if self.read().switch(section).is_none() {
            return Err(format!(
                "section {:?}: expected a section with a check box",
                section.id
            ));
        }
        self.values.insert(section.id.into(), Stored::Flag(is_on));
        Ok(self.update_leading_slot(section, is_on))
    }

    fn update_leading_slot(&mut self, section: &Section, is_on: bool) -> Option<String> {
        let slot = leading_slot(section)?;
        if !is_on {
            self.textures.remove(slot);
        }
        (is_on && !self.textures.contains_key(slot)).then(|| slot.to_owned())
    }

    fn fill_slot(&mut self, field: &Field, value: SurfaceValue) -> Result<Option<String>, String> {
        let texture = match value {
            SurfaceValue::NoImage => {
                self.textures.remove(field.id);
                return Ok(None);
            }
            SurfaceValue::Texture(kind) => SurfaceTexture::computed(&kind)?,
            SurfaceValue::Picture(name, pixels) => {
                SurfaceTexture::from_picture(StoredPicture::new(name, &pixels)?)
            }
            value => return Err(wrong_value(field, &value)),
        };
        self.textures.insert(field.id.into(), texture);
        // The picture makes the choice active that asked for it.
        if let Rule::ShownFor(list, [only]) = field.rule {
            self.values
                .insert(list.into(), Stored::Text((*only).into()));
        }
        Ok(None)
    }

    fn change_texture(
        &mut self,
        slot: &str,
        id: &str,
        value: SurfaceValue,
    ) -> Result<Option<String>, String> {
        let texture = self.textures.get_mut(slot).ok_or_else(|| {
            format!("image slot {slot:?}: expected a slot with a texture to change {id:?}")
        })?;
        super::texture_edit::change(texture, id, value)?;
        let source = texture.clone();
        if source.values().flag("linked") {
            let others = self.textures.values_mut();
            others.for_each(|other| super::texture_edit::follow(other, &source, id));
        }
        Ok(None)
    }
}

fn needs_choice(image: &Field, list: &str, chosen: &str) -> bool {
    matches!(image.rule, Rule::ShownFor(id, wanted) if id == list && wanted.contains(&chosen))
}

/// An effect whose first field is its picture has no effect without one.
fn leading_slot(section: &Section) -> Option<&'static str> {
    let first = section.fields.first()?;
    matches!((first.kind, first.rule), (Kind::Image(None), Rule::Always)).then_some(first.id)
}
