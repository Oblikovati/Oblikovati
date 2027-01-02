// SPDX-License-Identifier: GPL-2.0-only
//! The open edit of one document appearance.

use super::{definition::SurfaceDefinition, form, look::Look, record, render};
use crate::assets::{AppearanceMetadata, DocumentAssets};
use oblikovati_api::wire::AppearanceInfo;
use oblikovati_command_core::{
    AppearanceEditing, PreviewLight, PreviewScene, SurfaceInformation, SurfacePicture,
    SurfaceSection, SurfaceValue,
};

/// The settings of an appearance while a user edits them. The document changes only with
/// [`AppearanceDraft::apply`].
#[derive(Clone, Debug)]
pub struct AppearanceDraft {
    id: String,
    now: Settings,
    applied: Settings,
    is_touched: bool,
}

#[derive(Clone, Debug, PartialEq)]
struct Settings {
    information: SurfaceInformation,
    definition: SurfaceDefinition,
}

impl AppearanceDraft {
    /// Open a document appearance; one without settings opens as Generic.
    ///
    /// Example: `AppearanceDraft::open(document.assets(), "custom-default-metal")?`.
    pub fn open(assets: &DocumentAssets, id: &str) -> Result<Self, String> {
        let settings = load_settings(assets, id)?;
        Ok(Self {
            id: id.into(),
            now: settings.clone(),
            applied: settings,
            is_touched: false,
        })
    }

    /// The identity of the edited appearance; example: `draft.id()`.
    pub fn id(&self) -> &str {
        &self.id
    }

    pub(super) fn definition(&self) -> &SurfaceDefinition {
        &self.now.definition
    }

    /// Write the edit into `assets`; the draft has no open changes after that.
    ///
    /// Example: `draft.apply(&mut assets)?`.
    pub fn apply(&mut self, assets: &mut DocumentAssets) -> Result<(), String> {
        let current = assets.appearances().get(&self.id).ok_or_else(|| {
            format!(
                "appearance {:?}: expected an appearance of the document",
                self.id
            )
        })?;
        store(assets, current.info(), &self.now)?;
        self.applied = self.now.clone();
        self.is_touched = false;
        Ok(())
    }
}

fn load_settings(assets: &DocumentAssets, id: &str) -> Result<Settings, String> {
    let asset = assets
        .appearances()
        .get(id)
        .ok_or_else(|| format!("appearance {id:?}: expected an appearance of the document"))?;
    let info = asset.info();
    let metadata = assets.appearance_metadata(id).cloned().unwrap_or_default();
    let definition = metadata.surface.map_or_else(|| record::read(&info), Ok)?;
    Ok(Settings {
        information: SurfaceInformation {
            name: info.display_name,
            description: metadata.description,
            keywords: metadata.keywords,
        },
        definition,
    })
}

fn store(
    assets: &mut DocumentAssets,
    mut info: AppearanceInfo,
    settings: &Settings,
) -> Result<(), String> {
    let info_meta = &settings.information;
    if info_meta.name.trim().is_empty() {
        return Err(format!(
            "appearance name {:?}: expected some text",
            info_meta.name
        ));
    }
    let id = info.id.clone();
    info.display_name = info_meta.name.clone();
    record::write(&settings.definition, &mut info);
    assets.embed_appearance(&crate::assets::AppearanceAsset::from_info(info)?)?;
    assets.set_appearance_metadata(&id, appearance_metadata(settings))
}

fn appearance_metadata(settings: &Settings) -> AppearanceMetadata {
    AppearanceMetadata {
        description: settings.information.description.clone(),
        keywords: settings.information.keywords.clone(),
        surface: Some(settings.definition.clone()),
    }
}

/// Add an appearance with the first settings of `kind`, and give its identity.
///
/// Example: `create_appearance(&mut assets, "Metal")?` adds `Default Metal`.
pub(crate) fn create_appearance(assets: &mut DocumentAssets, kind: &str) -> Result<String, String> {
    let definition = SurfaceDefinition::new(kind)?;
    add(assets, &format!("Default {kind}"), definition)
}

/// Add a copy of a document appearance, and give its identity.
///
/// Example: `duplicate_appearance(&mut assets, "custom-steel", false)?`.
pub(crate) fn duplicate_appearance(
    assets: &mut DocumentAssets,
    id: &str,
    as_generic: bool,
) -> Result<String, String> {
    let source = AppearanceDraft::open(assets, id)?.now;
    let definition = if as_generic {
        record::as_generic(&source.definition)?
    } else {
        source.definition
    };
    add(assets, &source.information.name, definition)
}

fn add(
    assets: &mut DocumentAssets,
    wanted: &str,
    definition: SurfaceDefinition,
) -> Result<String, String> {
    let name = free_name(assets, wanted);
    let id = free_id(assets, &name);
    let settings = Settings {
        information: SurfaceInformation {
            name,
            ..SurfaceInformation::default()
        },
        definition,
    };
    store(assets, new_document_info(id.clone()), &settings)?;
    Ok(id)
}

fn new_document_info(id: String) -> AppearanceInfo {
    AppearanceInfo {
        id,
        source: oblikovati_api::types::ASSET_DOCUMENT.0.into_owned(),
        ..AppearanceInfo::default()
    }
}

fn free_id(assets: &DocumentAssets, name: &str) -> String {
    let base_id = format!("custom-{}", crate::wire::asset_slug(name));
    free(
        &base_id,
        |it| assets.appearances().get(it).is_some(),
        |id, it| format!("{id}-{it}"),
    )
}

/// `Default Ceramic`, then `Default Ceramic(1)`, then `Default Ceramic(2)`.
fn free_name(assets: &DocumentAssets, wanted: &str) -> String {
    let is_used = |name: &str| {
        let mut known = assets.appearances().ordered();
        known.any(|asset| asset.info().display_name == name)
    };
    let base = wanted
        .strip_suffix(')')
        .and_then(|it| it.rsplit_once('('))
        .filter(|(_, count)| count.parse::<u32>().is_ok())
        .map_or(wanted, |(base, _)| base);
    if is_used(wanted) {
        free(base, is_used, |base, count| format!("{base}({count})"))
    } else {
        wanted.to_owned()
    }
}

fn free(
    base: &str,
    is_used: impl Fn(&str) -> bool,
    numbered: impl Fn(&str, u32) -> String,
) -> String {
    let mut candidate = base.to_owned();
    let mut count = 0;
    while is_used(&candidate) {
        count += 1;
        candidate = numbered(base, count);
    }
    candidate
}

impl AppearanceEditing for AppearanceDraft {
    fn family(&self) -> &str {
        self.now.definition.kind()
    }

    fn information(&self) -> &SurfaceInformation {
        &self.now.information
    }

    fn set_information(&mut self, information: SurfaceInformation) {
        self.now.information = information;
    }

    fn form(&self, slot: Option<&str>) -> Vec<SurfaceSection> {
        let Some(slot) = slot else {
            return form::of_definition(&self.now.definition);
        };
        let texture = self.now.definition.textures.get(slot);
        texture.map(form::of_texture).unwrap_or_default()
    }

    fn change(
        &mut self,
        slot: Option<&str>,
        field: &str,
        value: SurfaceValue,
    ) -> Result<Option<String>, String> {
        let outcome = self.now.definition.change(slot, field, value)?;
        // A request for a picture is an edit also when the user then selects no file.
        self.is_touched |= outcome.is_some();
        Ok(outcome)
    }

    fn preview(&self, scene: PreviewScene, light: PreviewLight, side: u32) -> SurfacePicture {
        render::picture(&Look::of(&self.now.definition), scene, light, side)
    }

    fn texture(&self, slot: &str, side: u32) -> Option<(SurfacePicture, [f64; 2])> {
        let texture = self.now.definition.textures.get(slot)?;
        Some((texture.flat_view(side), texture.sample_size()))
    }

    fn texture_name(&self, slot: &str) -> Option<String> {
        let texture = self.now.definition.textures.get(slot)?;
        Some(texture.name().to_owned())
    }

    fn scene(&self) -> PreviewScene {
        self.now.definition.family.scene
    }

    fn is_changed(&self) -> bool {
        self.is_touched || self.now != self.applied
    }
}
