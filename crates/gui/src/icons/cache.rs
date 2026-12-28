// SPDX-License-Identifier: GPL-2.0-only
use super::{
    IconRoleMasks,
    catalog::{GLYPHS, IconGlyph},
    rasterize_roles,
};
use crate::{GuiAtlas, GuiFrameRequest, GuiTextureKey, GuiTextureResources};
use oblikovati_api::types::{
    TOKEN_CHROME_WINDOW_BG, TOKEN_ICON_BACKGROUND, TOKEN_ICON_PRIMARY, TOKEN_ICON_SECONDARY,
    TOKEN_ICON_TERTIARY,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, OnceLock},
};
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IconSize {
    Small,
    Large,
}
impl IconSize {
    pub(crate) fn for_height(height: f32) -> Self {
        if height >= 40. {
            Self::Large
        } else {
            Self::Small
        }
    }

    pub(crate) fn index(self) -> usize {
        match self {
            Self::Small => 0,
            Self::Large => 1,
        }
    }
}
#[derive(Clone, Debug)]
pub(crate) struct GuiRibbonIcons {
    keys: Arc<[[GuiTextureKey; 2]]>,
    pub logical: [[f32; 2]; 2],
    pub appearance: crate::ribbon_command_layout::RibbonAppearance,
    pub spatial_center_point: bool,
}
impl GuiRibbonIcons {
    pub(crate) fn key(&self, glyph: IconGlyph, size: IconSize) -> GuiTextureKey {
        self.keys[glyph.index()][size.index()]
    }
    pub(crate) fn new() -> Result<Self, String> {
        let keys = GLYPHS
            .iter()
            .map(|glyph| {
                Ok([
                    GuiTextureKey::from_raw(2 + glyph.index() * 2)?,
                    GuiTextureKey::from_raw(3 + glyph.index() * 2)?,
                ])
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Self {
            keys: keys.into(),
            logical: [[18.; 2], [40.; 2]],
            appearance: Default::default(),
            spatial_center_point: false,
        })
    }
}
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IconPreparation {
    pub(crate) edges: [u32; 2],
    pub(crate) colors: [[f32; 4]; 4],
    pub(crate) identity_mode: usize,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct PreparationKey {
    pub(crate) edges: [u32; 2],
    pub(crate) colors: [[u32; 4]; 4],
    pub(crate) identity_mode: usize,
}
impl From<&IconPreparation> for PreparationKey {
    fn from(preparation: &IconPreparation) -> Self {
        Self {
            edges: preparation.edges,
            colors: preparation.colors.map(|color| color.map(f32::to_bits)),
            identity_mode: preparation.identity_mode,
        }
    }
}
type SharedMasks = BTreeMap<(IconGlyph, u32), Arc<IconRoleMasks>>;
type SharedIdentity = BTreeMap<(IconGlyph, u32, usize), GuiAtlas>;
type SharedComposed = BTreeMap<PreparationKey, Arc<Vec<(GuiTextureKey, GuiAtlas)>>>;
pub(crate) fn shared_masks() -> &'static Mutex<SharedMasks> {
    static CACHE: OnceLock<Mutex<SharedMasks>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}
pub(crate) fn shared_identity() -> &'static Mutex<SharedIdentity> {
    static CACHE: OnceLock<Mutex<SharedIdentity>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}
pub(crate) fn shared_composed() -> &'static Mutex<SharedComposed> {
    static CACHE: OnceLock<Mutex<SharedComposed>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(BTreeMap::new()))
}
pub(crate) struct GuiIconCache {
    masks: BTreeMap<(IconGlyph, u32), Arc<IconRoleMasks>>,
    prepared: Option<IconPreparation>,
    defaults: [[f32; 4]; 4],
    default_identity_mode: usize,
    pub resources: GuiTextureResources,
    pub presentation: GuiRibbonIcons,
}
impl GuiIconCache {
    pub(crate) fn new(font: GuiAtlas) -> Result<Self, String> {
        Ok(Self {
            masks: BTreeMap::new(),
            prepared: None,
            defaults: role_colors(oblikovati_command_core::ThemeDefinition::dark()?.palette()),
            default_identity_mode: 0,
            resources: GuiTextureResources::new(font, [])?,
            presentation: GuiRibbonIcons::new()?,
        })
    }
    /// Retain the startup palette when a frame has no theme snapshot; example: `cache.set_theme(theme)`.
    pub(crate) fn set_theme(&mut self, theme: &oblikovati_command_core::ThemeDefinition) {
        self.defaults = role_colors(theme.palette());
        self.default_identity_mode = identity_mode(theme.palette());
    }
    /// Prepare owned pixels; true means ribbon geometry changed, not only its colors.
    pub(crate) fn prepare(
        &mut self,
        request: &GuiFrameRequest,
        font: &GuiAtlas,
    ) -> Result<bool, String> {
        let first_preparation = self.prepared.is_none();
        let preparation = self.build_preparation(request)?;
        let previous_logical = self.presentation.logical;
        self.presentation.logical = preparation
            .edges
            .map(|edge| std::array::from_fn(|axis| edge as f32 / request.layout_scale()[axis]));
        if self.prepared.as_ref() == Some(&preparation) {
            self.sync_font(font)?;
            return Ok(previous_logical != self.presentation.logical);
        }
        let images = self.compose_images(&preparation)?;
        self.resources = GuiTextureResources::new(font.clone(), images)?;
        self.prepared = Some(preparation);
        Ok(first_preparation || previous_logical != self.presentation.logical)
    }
    fn build_preparation(&self, request: &GuiFrameRequest) -> Result<IconPreparation, String> {
        let theme = request.commands.theme.as_ref().map(|theme| theme.palette());
        Ok(IconPreparation {
            edges: physical_edges(request)?,
            colors: theme.map_or(self.defaults, role_colors),
            identity_mode: theme.map_or(self.default_identity_mode, identity_mode),
        })
    }
    fn sync_font(&mut self, font: &GuiAtlas) -> Result<(), String> {
        if self.resources.source(GuiTextureKey::FONT)?.pixels() != font {
            self.resources = self.resources.with_font(font.clone())?;
        }
        Ok(())
    }
    fn compose_images(
        &mut self,
        preparation: &IconPreparation,
    ) -> Result<Vec<(GuiTextureKey, GuiAtlas)>, String> {
        let key = PreparationKey::from(preparation);
        if let Some(cached) = lookup_shared_composed(&key) {
            self.populate_masks_from_shared(preparation.edges);
            return Ok((*cached).clone());
        }
        let disk_dir = super::disk_cache::default_dir();
        let filename = super::disk_cache::cache_filename(key.edges, key.colors, key.identity_mode);
        if let Some(bank) =
            super::disk_cache::load_from_optional_dir(disk_dir.as_deref(), &filename)
        {
            return Ok(self.install_cached_bank(key, bank));
        }
        self.compose_and_cache(preparation, key, disk_dir.as_deref(), &filename)
    }
    fn compose_and_cache(
        &mut self,
        preparation: &IconPreparation,
        key: PreparationKey,
        disk_dir: Option<&std::path::Path>,
        filename: &str,
    ) -> Result<Vec<(GuiTextureKey, GuiAtlas)>, String> {
        let images = self.compose_all_glyph_sizes(preparation)?;
        let bank = super::disk_cache::CachedBank {
            images: images.iter().map(|(_, atlas)| atlas.clone()).collect(),
            masks: self.collect_masks_for_edges(preparation.edges),
        };
        super::disk_cache::save_to_optional_dir(disk_dir, filename, &bank);
        crate::declarative::icon_bank_cache::record_portable_bank(key, filename, &bank);
        insert_shared_composed(key, Arc::new(images.clone()));
        Ok(images)
    }
    fn compose_all_glyph_sizes(
        &mut self,
        preparation: &IconPreparation,
    ) -> Result<Vec<(GuiTextureKey, GuiAtlas)>, String> {
        crate::declarative::icon_bank_cache::prewarm_parallel(preparation)?;
        let mut images = Vec::new();
        for glyph in GLYPHS {
            for size in [IconSize::Small, IconSize::Large] {
                let edge = preparation.edges[size.index()];
                let image = self.compose_icon(*glyph, edge, preparation)?;
                images.push((self.presentation.key(*glyph, size), image));
            }
        }
        Ok(images)
    }
    fn install_cached_bank(
        &mut self,
        key: PreparationKey,
        bank: super::disk_cache::CachedBank,
    ) -> Vec<(GuiTextureKey, GuiAtlas)> {
        self.install_cached_masks(bank.masks);
        let mut images = Vec::with_capacity(bank.images.len());
        let mut atlases = bank.images.into_iter();
        for glyph in GLYPHS {
            for size in [IconSize::Small, IconSize::Large] {
                if let Some(atlas) = atlases.next() {
                    images.push((self.presentation.key(*glyph, size), atlas));
                }
            }
        }
        insert_shared_composed(key, Arc::new(images.clone()));
        images
    }
    fn install_cached_masks(&mut self, masks: Vec<(IconGlyph, u32, Arc<IconRoleMasks>)>) {
        let mut shared = shared_masks().lock().unwrap_or_else(|p| p.into_inner());
        for (glyph, edge, mask) in masks {
            shared.entry((glyph, edge)).or_insert_with(|| mask.clone());
            self.masks.entry((glyph, edge)).or_insert(mask);
        }
    }
    fn collect_masks_for_edges(
        &self,
        edges: [u32; 2],
    ) -> Vec<(IconGlyph, u32, Arc<IconRoleMasks>)> {
        let mut out = Vec::new();
        for glyph in GLYPHS {
            for edge in edges {
                if let Some(mask) = self.masks.get(&(*glyph, edge)) {
                    out.push((*glyph, edge, mask.clone()));
                }
            }
        }
        out
    }
    fn populate_masks_from_shared(&mut self, edges: [u32; 2]) {
        let shared = shared_masks()
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        for glyph in GLYPHS {
            for edge in edges {
                if let Some(masks) = shared.get(&(*glyph, edge)) {
                    self.masks
                        .entry((*glyph, edge))
                        .or_insert_with(|| masks.clone());
                }
            }
        }
    }
    fn compose_icon(
        &mut self,
        glyph: IconGlyph,
        edge: u32,
        preparation: &IconPreparation,
    ) -> Result<GuiAtlas, String> {
        if let Some(svg) = super::identity_sources::source(glyph, preparation.identity_mode == 1) {
            return compose_identity_icon(glyph, edge, preparation.identity_mode, svg);
        }
        self.masks_for(glyph, edge)?.compose(preparation.colors)
    }
    fn masks_for(&mut self, glyph: IconGlyph, edge: u32) -> Result<Arc<IconRoleMasks>, String> {
        if let Some(masks) = self.masks.get(&(glyph, edge)) {
            return Ok(masks.clone());
        }
        let masks = load_or_rasterize_masks(glyph, edge)?;
        self.masks.insert((glyph, edge), masks.clone());
        Ok(masks)
    }
}
fn lookup_shared_composed(key: &PreparationKey) -> Option<Arc<Vec<(GuiTextureKey, GuiAtlas)>>> {
    shared_composed()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .get(key)
        .cloned()
}
fn insert_shared_composed(key: PreparationKey, images: Arc<Vec<(GuiTextureKey, GuiAtlas)>>) {
    shared_composed()
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .insert(key, images);
}
fn compose_identity_icon(
    glyph: IconGlyph,
    edge: u32,
    mode: usize,
    svg: &str,
) -> Result<GuiAtlas, String> {
    let key = (glyph, edge, mode);
    if let Some(cached) = lookup_shared_identity(&key) {
        return Ok(cached);
    }
    let atlas = rasterize_identity_glyph(glyph, edge, mode, svg)?;
    shared_identity()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(key, atlas.clone());
    Ok(atlas)
}
fn lookup_shared_identity(key: &(IconGlyph, u32, usize)) -> Option<GuiAtlas> {
    shared_identity()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get(key)
        .cloned()
}
fn rasterize_identity_glyph(
    glyph: IconGlyph,
    edge: u32,
    mode: usize,
    svg: &str,
) -> Result<GuiAtlas, String> {
    let result = if glyph == IconGlyph::BrandWordmark {
        super::raster::rasterize_identity_at_size(svg, [edge * 216 / 40, edge], mode)
    } else {
        super::raster::rasterize_identity(svg, edge, mode)
    };
    result.map_err(|cause| format!("identity icon {:?}: {cause}", glyph.name()))
}
fn load_or_rasterize_masks(glyph: IconGlyph, edge: u32) -> Result<Arc<IconRoleMasks>, String> {
    if let Some(masks) = shared_masks()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get(&(glyph, edge))
        .cloned()
    {
        return Ok(masks);
    }
    let masks = Arc::new(
        rasterize_roles(glyph.source(), edge)
            .map_err(|cause| format!("icon {:?}: {cause}", glyph.name()))?,
    );
    shared_masks()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert((glyph, edge), masks.clone());
    Ok(masks)
}
fn identity_mode(palette: &oblikovati_command_core::ThemePalette) -> usize {
    let background = &palette[&TOKEN_CHROME_WINDOW_BG];
    let lightness = background.r.max(background.g).max(background.b);
    if lightness < 0.01 {
        2
    } else {
        usize::from(lightness > 0.5)
    }
}
fn physical_edges(request: &GuiFrameRequest) -> Result<[u32; 2], String> {
    let backing = request.framebuffer_scale.into_iter().fold(0., f32::max);
    let factor = request.commands.ui_scale.unwrap_or_default().icon();
    let edges = [18., 40.].map(|base| (base * factor * backing).round());
    if edges
        .iter()
        .any(|edge| !edge.is_finite() || !(1. ..=512.).contains(edge))
    {
        return Err(format!(
            "icon pixel edges {edges:?}: expected finite pixel sizes in 1..=512"
        ));
    }
    Ok(edges.map(|edge| edge as u32))
}
fn role_colors(palette: &oblikovati_command_core::ThemePalette) -> [[f32; 4]; 4] {
    let tokens = [
        TOKEN_ICON_BACKGROUND,
        TOKEN_ICON_TERTIARY,
        TOKEN_ICON_SECONDARY,
        TOKEN_ICON_PRIMARY,
    ];
    let mut colors = tokens.map(|token| {
        let color = &palette[&token];
        [color.r, color.g, color.b, color.a]
    });
    // Keep legacy icon backgrounds transparent so commands sit cleanly on transparent-at-rest chrome.
    colors[0][3] = 0.;
    colors
}

#[cfg(test)]
#[path = "cache/tests.rs"]
mod tests;
