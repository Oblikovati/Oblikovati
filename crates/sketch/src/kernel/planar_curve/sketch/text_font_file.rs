// SPDX-License-Identifier: GPL-2.0-only
//! Make the font file of a sketch text known to the kernel (#4426).
use crate::sketch::{SketchText2D, SketchTextFont};
use martensite_tkernel::tcollection::AsciiString;
use martensite_tkservice::font::{FontFontAspect, FontFontMgr};
use oblikovati_api::types::SketchTextStyle;
use std::{
    borrow::Cow,
    collections::BTreeSet,
    path::Path,
    sync::{Arc, Mutex, PoisonError},
};

/// The files that the font list of the kernel has. The list is one for the process.
static KNOWN: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// Read a font file of the computer and make sure that the kernel can use it.
/// Example: `read_font_file("/usr/share/fonts/Engraving.ttf")?.family()`.
pub fn read_font_file(path: &str) -> Result<SketchTextFont, String> {
    let bytes = std::fs::read(path)
        .map_err(|cause| format!("font file {path:?}: expected a readable font file: {cause}"))?;
    let font = SketchTextFont::new(&family_of(path), bytes);
    make_known(&font).map_err(|cause| format!("font file {path:?}: {cause}"))?;
    Ok(font)
}

/// The family that the file declares; its file name when the platform cannot read the name table.
fn family_of(path: &str) -> String {
    let declared = FontFontMgr::get_instance().check_font(&AsciiString::from(path));
    let declared = declared.ok();
    let name = declared.as_ref().and_then(|font| font.get());
    name.map_or_else(
        || {
            let stem = Path::new(path).file_stem().unwrap_or_default();
            stem.to_string_lossy().into_owned()
        },
        |font| String::from_utf8_lossy(font.font_name().as_bytes()).into_owned(),
    )
}

/// The style with the family name under which the kernel has the file of the text. A family of
/// the computer with the same name can have different letters.
pub(super) fn drawable_style(text: &SketchText2D) -> Result<Cow<'_, SketchTextStyle>, String> {
    let Some(font) = &text.font else {
        return Ok(Cow::Borrowed(&text.style));
    };
    make_known(font)?;
    Ok(Cow::Owned(SketchTextStyle {
        family: font.id().to_owned(),
        ..text.style.clone()
    }))
}

fn make_known(font: &SketchTextFont) -> Result<(), String> {
    let mut known = KNOWN.lock().unwrap_or_else(PoisonError::into_inner);
    if known.contains(font.id()) {
        return Ok(());
    }
    let (name, bytes) = (AsciiString::from(font.id()), Arc::from(font.bytes()));
    FontFontMgr::get_instance()
        .register_font_bytes(&name, FontFontAspect::Regular, bytes)
        .map_err(|cause| {
            let family = font.family();
            format!("font {family:?}: expected a TrueType, OpenType, or WOFF font: {cause}")
        })?;
    known.insert(font.id().to_owned());
    Ok(())
}
