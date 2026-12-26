// SPDX-License-Identifier: GPL-2.0-only
//! The font file that a sketch text keeps, thus the document looks the same on each computer (#4426).
use super::{Sketch2D, SketchEntityId, SketchError, SketchRecipe, SketchText2D};
use oblikovati_storage::EmbeddedFile;
use std::collections::BTreeMap;

const FONT_FILE_RECIPE_VERSION: u32 = 26;

/// A font file with its family name. The identity comes from the bytes, thus two texts with the
/// same file share one saved copy.
/// Example: `SketchTextFont::new("Engraving", bytes).family()` returns `"Engraving"`.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchTextFont {
    id: String,
    family: String,
    file: EmbeddedFile,
}

impl SketchTextFont {
    /// Take the bytes of a font file; `family` is the name that the user sees.
    /// Example: `SketchTextFont::new("Engraving", std::fs::read(path)?)`.
    pub fn new(family: &str, bytes: Vec<u8>) -> Self {
        Self {
            id: font_identity(&bytes),
            family: family.to_owned(),
            file: bytes.into(),
        }
    }

    /// The stable name of the file in the document and in the font list of the kernel.
    /// Example: `font.id().starts_with("font-")`.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The family name that a text and the font list show.
    /// Example: `SketchTextFont::new("Engraving", bytes).family()` is `"Engraving"`.
    pub fn family(&self) -> &str {
        &self.family
    }

    /// The contents of the font file, as the user gave them.
    /// Example: `SketchTextFont::new("Engraving", file.clone()).bytes() == file`.
    pub fn bytes(&self) -> &[u8] {
        self.file.bytes()
    }
}

fn font_identity(bytes: &[u8]) -> String {
    format!(
        "font-{}",
        oblikovati_foundation::RecipeDigest::of_recipe(bytes)
    )
}

impl Sketch2D {
    /// Give a text its own font file, or remove it with `None`; the family follows the file.
    /// Example: `sketch.set_text_font(id, Some(font))?`.
    pub fn set_text_font(
        &mut self,
        id: SketchEntityId,
        font: Option<SketchTextFont>,
    ) -> Result<(), SketchError> {
        self.text(id)?;
        for text in self.texts.iter_mut().filter(|text| text.id == id) {
            if let Some(font) = &font {
                text.style.family.clone_from(&font.family);
            }
            text.font.clone_from(&font);
        }
        Ok(())
    }

    /// Move the files out of the texts, thus the recipe has each file one time.
    pub(super) fn capture_text_fonts(&self, recipe: &mut SketchRecipe) {
        let mut files = BTreeMap::new();
        for text in recipe.texts.iter_mut().flatten() {
            if let Some(font) = text.font.take() {
                text.font_file = Some(font.id.clone());
                files.insert(font.id.clone(), font);
            }
        }
        if !files.is_empty() {
            recipe.font_files = Some(files.into_values().collect());
            recipe.version = recipe.version.max(FONT_FILE_RECIPE_VERSION);
        }
    }
}

/// Give a saved text its file again.
pub(super) fn with_saved_font(
    text: &SketchText2D,
    recipe: &SketchRecipe,
) -> Result<SketchText2D, SketchError> {
    let mut text = text.clone();
    let Some(id) = text.font_file.take() else {
        return Ok(text);
    };
    let mut files = recipe.font_files.iter().flatten();
    let found = files.find(|font| font.id == id);
    let sound = found.filter(|font| font_identity(font.bytes()) == id);
    text.font = Some(sound.cloned().ok_or_else(|| {
        SketchError::Definition(format!(
            "font file {id:?} of the sketch text {:?}: expected the unchanged file in the saved sketch",
            text.id
        ))
    })?);
    Ok(text)
}
