// SPDX-License-Identifier: GPL-2.0-only
//! The pixels of the images in the sketches, for the view (#4430).
//!
//! The view asks again after each change of the document. An image that did not change keeps its
//! pixels, thus it is not decoded again and the device keeps its texture.

use crate::{sketch_picture_file::decode_picture, types::WorkspaceError, workspace::Workspace};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::RgbaImage;
use oblikovati_command_core::{
    SketchOverlayPalette, SketchOverlaySampler, SketchRenderBatch, SketchRenderDecline,
    SketchRenderItem, SketchRenderPlane, SketchRenderPrimitive,
};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{EvaluatedPart, PartDocument};
use oblikovati_sketch::{DocumentSketchId, SketchImage};
use oblikovati_storage::DocumentFiles;
use std::{
    collections::BTreeMap,
    hash::{DefaultHasher, Hash, Hasher},
    path::{Path, PathBuf},
    sync::Arc,
};

/// More pictures than this are forgotten together, and the view decodes its own ones again.
const MAXIMUM_PICTURES: usize = 64;

/// The width, the height, and the pixels as the view shows them.
type Pixels = ([u32; 2], Arc<[u8]>);
type Picture = Result<Pixels, String>;

/// The files that the images follow, and the pixels of the images that the view showed last.
#[derive(Default)]
pub(crate) struct SketchPictureStore {
    files: BTreeMap<String, Vec<u8>>,
    shown: BTreeMap<u64, Picture>,
}

impl SketchPictureStore {
    fn picture(&mut self, image: &SketchImage) -> Picture {
        let file = self.files.get(&image.reference);
        let key = content_key(image, file);
        if self.shown.len() >= MAXIMUM_PICTURES && !self.shown.contains_key(&key) {
            self.shown.clear();
        }
        let made = self.shown.entry(key);
        made.or_insert_with(|| pixels_of(image, file)).clone()
    }
}

/// Everything that changes the pixels of an image.
fn content_key(image: &SketchImage, file: Option<&Vec<u8>>) -> u64 {
    let mut hasher = DefaultHasher::new();
    match file {
        Some(bytes) => bytes.hash(&mut hasher),
        None => image.embedded_bytes_base64.hash(&mut hasher),
    }
    let look = (
        image.orientation,
        image.use_mask,
        image.chroma_key,
        image.opacity,
    );
    format!("{look:?}").hash(&mut hasher);
    hasher.finish()
}

fn pixels_of(image: &SketchImage, file: Option<&Vec<u8>>) -> Picture {
    let missing = || {
        format!(
            "{:?}: expected the picture file, found none",
            image.reference
        )
    };
    let decoded = match (file, &image.embedded_bytes_base64) {
        (Some(bytes), _) => decode_picture(bytes)?,
        (None, Some(text)) => {
            let bytes = STANDARD.decode(text).map_err(|cause| cause.to_string())?;
            decode_picture(&bytes)?
        }
        (None, None) => return Err(missing()),
    };
    Ok(oriented(image, &decoded.to_rgba8()))
}

fn oriented(image: &SketchImage, source: &RgbaImage) -> Pixels {
    let turn = image.orientation;
    let (across, down) = source.dimensions();
    let (across, down) = (across as usize, down as usize);
    let (width, height) = turn.output_dimensions(across, down);
    let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
    let rgba = places.flat_map(|(x, y)| {
        let (x, y) = turn.map_screen_to_source(x, y, across, down);
        shown_pixel(image, source.get_pixel(x as u32, y as u32).0)
    });
    ([width as u32, height as u32], rgba.collect())
}

/// The mask and the transparency of the image change only the alpha.
fn shown_pixel(image: &SketchImage, [r, g, b, a]: [u8; 4]) -> [u8; 4] {
    let is_hidden = image.use_mask && image.chroma_key == Some([r, g, b]);
    let opacity = if is_hidden { 0.0 } else { image.opacity };
    let alpha = f64::from(a) * opacity.clamp(0.0, 1.0);
    [r, g, b, alpha.round() as u8]
}

/// The strokes of the sketches with the images before them.
#[derive(Debug)]
struct ImagesAndStrokes {
    images: Vec<SketchRenderItem>,
    declines: Vec<SketchRenderDecline>,
    strokes: Arc<dyn SketchOverlaySampler>,
}

impl ImagesAndStrokes {
    fn push(&mut self, key: (u64, u64), shown: Result<SketchRenderPrimitive, String>) {
        match shown {
            Ok(primitive) => self.images.push(SketchRenderItem {
                entity_key: Some(key),
                is_text: false,
                primitive,
            }),
            Err(cause) => self.declines.push(SketchRenderDecline {
                sketch: key.0,
                entity: key.1,
                cause,
            }),
        }
    }
}

impl SketchOverlaySampler for ImagesAndStrokes {
    fn sample(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let strokes = self.strokes.sample(deflection, palette)?;
        Ok(self.below(strokes))
    }

    fn sample_without_handles(
        &self,
        deflection: f64,
        palette: &SketchOverlayPalette,
    ) -> Result<SketchRenderBatch, String> {
        let strokes = self.strokes.sample_without_handles(deflection, palette)?;
        Ok(self.below(strokes))
    }
}

impl ImagesAndStrokes {
    /// The images below these strokes.
    fn below(&self, mut strokes: SketchRenderBatch) -> SketchRenderBatch {
        strokes.items.splice(0..0, self.images.iter().cloned());
        strokes.declines.extend(self.declines.iter().cloned());
        strokes
    }
}

impl SketchPictureStore {
    /// Add the visible images of the visible sketches to `strokes`.
    pub(crate) fn with_sketch_images(
        &mut self,
        (evaluated, part): (&EvaluatedPart, &PartDocument),
        strokes: Arc<dyn SketchOverlaySampler>,
    ) -> Arc<dyn SketchOverlaySampler> {
        let mut all = ImagesAndStrokes {
            images: Vec::new(),
            declines: Vec::new(),
            strokes,
        };
        for (sketch, image) in visible_images(part) {
            let axes = evaluated.sketch_axes(part, sketch);
            let shown = axes.and_then(|axes| self.image_primitive(axes, image));
            all.push((sketch.0, image.id.0), shown);
        }
        Arc::new(all)
    }

    fn image_primitive(
        &mut self,
        [origin, x_axis, y_axis]: [[f64; 3]; 3],
        image: &SketchImage,
    ) -> Result<SketchRenderPrimitive, String> {
        let (extent, rgba) = self.picture(image)?;
        let plane = SketchRenderPlane {
            origin,
            x_axis,
            y_axis,
        };
        Ok(SketchRenderPrimitive::Image2D {
            plane,
            corners: image.outline(),
            extent,
            rgba,
        })
    }
}

fn visible_images(part: &PartDocument) -> impl Iterator<Item = (DocumentSketchId, &SketchImage)> {
    let sketches = part.sketches().sketches().iter();
    let sketches = sketches.filter(|sketch| sketch.visible());
    let images = sketches.flat_map(|sketch| {
        let images = sketch.images().iter();
        images.map(|image| (sketch.id(), image))
    });
    images.filter(|(_, image)| image.visible)
}

/// An image that follows a file, or that has no pixels in the document.
fn needs_file(image: &SketchImage) -> bool {
    image.linked || image.embedded_bytes_base64.is_none()
}

impl<F: DocumentFiles> Workspace<F> {
    /// Read the files that the images of a document show. An image whose file is away shows what
    /// the document kept. True when a file is not as it was at the last read.
    pub(crate) fn read_linked_pictures(
        &mut self,
        document: DocumentId,
    ) -> Result<bool, WorkspaceError> {
        let mut changed = false;
        for (reference, path) in self.picture_files(document, needs_file)? {
            let read = self.files.read(&path).ok();
            let known = &mut self.state.aux.sketch_pictures.files;
            if known.get(&reference) == read.as_ref() {
                continue;
            }
            changed = true;
            match read {
                Some(bytes) => known.insert(reference, bytes),
                None => known.remove(&reference),
            };
        }
        Ok(changed)
    }

    /// The references of the images that `wanted` takes, each one time, with their files. A
    /// reference can start at the folder of the document.
    pub(crate) fn picture_files(
        &self,
        document: DocumentId,
        wanted: fn(&SketchImage) -> bool,
    ) -> Result<BTreeMap<String, PathBuf>, WorkspaceError> {
        let folder = self.state.require_document(document)?.path();
        let folder = folder.and_then(Path::parent).unwrap_or(Path::new(""));
        let sketches = self.state.sketches_of(document).into_iter();
        let sketches = sketches.flat_map(|all| all.sketches());
        let images = sketches.flat_map(|sketch| sketch.images());
        let references = images.filter(|image| wanted(image));
        let references = references.map(|image| image.reference.clone());
        Ok(references
            .map(|reference| {
                let path = folder.join(&reference);
                (reference, path)
            })
            .collect())
    }
}

#[cfg(test)]
#[path = "sketch_pictures_tests.rs"]
mod tests;
