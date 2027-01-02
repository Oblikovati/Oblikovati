// SPDX-License-Identifier: GPL-2.0-only
//! The form of an appearance or of a texture with its present values.

use super::{
    definition::SurfaceDefinition,
    schema::{CUSTOM, Field, Kind, Range, Rule, Section},
    texture::SurfaceTexture,
    textures::TEXTURES,
    values::Values,
};
use oblikovati_command_core::{SurfaceControl, SurfaceField, SurfaceNumber, SurfaceSection};
use std::collections::BTreeMap;

const THUMBNAIL_SIDE: u32 = 24;

/// The parts that a control of the form reads.
struct Source<'a> {
    values: Values<'a>,
    textures: Option<&'a BTreeMap<String, SurfaceTexture>>,
    owner: Option<&'a SurfaceTexture>,
}

pub(super) fn of_definition(definition: &SurfaceDefinition) -> Vec<SurfaceSection> {
    let source = Source {
        values: definition.read(),
        textures: Some(&definition.textures),
        owner: None,
    };
    source.sections()
}

pub(super) fn of_texture(texture: &SurfaceTexture) -> Vec<SurfaceSection> {
    let source = Source {
        values: texture.values(),
        textures: None,
        owner: Some(texture),
    };
    source.sections()
}

impl Source<'_> {
    fn sections(&self) -> Vec<SurfaceSection> {
        let sections = self.values.sections.iter();
        sections.map(|section| self.section(section)).collect()
    }

    fn section(&self, section: &Section) -> SurfaceSection {
        let switch = self.values.switch(section);
        let shown = section
            .fields
            .iter()
            .filter(|field| self.values.shows(field));
        SurfaceSection {
            id: section.id.into(),
            title: section.title.into(),
            switch,
            is_open: section.is_open,
            fields: shown
                .map(|field| self.field(field, switch != Some(false)))
                .collect(),
        }
    }

    fn field(&self, field: &Field, is_active: bool) -> SurfaceField {
        SurfaceField {
            id: field.id.into(),
            label: field.label.into(),
            enabled: is_active && self.is_free(field.rule),
            control: self.control(field),
        }
    }

    fn is_free(&self, rule: Rule) -> bool {
        match rule {
            Rule::GrayFor(id, value) => self.values.choice(id) != Some(value),
            Rule::NeedsImage(slot) => self.textures.is_some_and(|it| it.contains_key(slot)),
            Rule::Always | Rule::ShownFor(..) | Rule::ShownWhen(_) => true,
        }
    }

    fn control(&self, field: &Field) -> SurfaceControl {
        let selected = || self.values.choice(field.id).unwrap_or_default().to_owned();
        match field.kind {
            Kind::Choice(options, _) => choice_control(options, selected()),
            Kind::Color(first) => {
                SurfaceControl::Color(self.values.color(field.id).unwrap_or(first))
            }
            Kind::Number(range) => SurfaceControl::Number(self.number(field, range)),
            Kind::Preset(names, _, range) => SurfaceControl::Preset {
                options: preset_options(names),
                selected: selected(),
                number: self.number(field, range),
            },
            Kind::Flag(_) => SurfaceControl::Flag(self.values.flag(field.id)),
            Kind::Ramp => SurfaceControl::Strip(self.owner.map(|it| it.ramp()).unwrap_or_default()),
            Kind::Image(_) => self.image(field),
        }
    }

    fn number(&self, field: &Field, range: Range) -> SurfaceNumber {
        SurfaceNumber {
            value: self.values.number(field.id).unwrap_or(range.first),
            least: range.least,
            most: range.most,
            decimals: range.decimals,
            unit: range.unit,
        }
    }

    fn image(&self, field: &Field) -> SurfaceControl {
        let texture = self.textures.and_then(|it| it.get(field.id));
        SurfaceControl::Image {
            shown: texture.map(|it| (it.name().to_owned(), it.thumbnail(THUMBNAIL_SIDE))),
            is_file: texture.is_some_and(|it| it.picture.is_some()),
            kinds: TEXTURES[1..].iter().map(|it| it.name.to_owned()).collect(),
        }
    }
}

fn choice_control(options: &[&str], selected: String) -> SurfaceControl {
    SurfaceControl::Choice {
        options: options.iter().map(|it| (*it).to_owned()).collect(),
        selected,
    }
}

fn preset_options(names: &[(&str, f64)]) -> Vec<String> {
    let names = names.iter().map(|(name, _)| *name);
    names.chain([CUSTOM]).map(str::to_owned).collect()
}
