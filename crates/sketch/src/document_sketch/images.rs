// SPDX-License-Identifier: GPL-2.0-only
//! Placed raster images owned by a 2D sketch (sketch recipe version 18).
use super::*;
use crate::sketch::SketchEntityId;

/// An image has a place, a size, and an angle, and its sides keep their proportion.
const IMAGE_FREEDOM: usize = 4;

/// Dihedral orientation of a placed sketch image (90-degree CCW turns followed by horizontal flip).
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SketchImageOrientation {
    /// Counter-clockwise 90-degree turns (`0..=3`) applied to the source bitmap.
    #[serde(default, skip_serializing_if = "is_zero_u8")]
    pub quarter_turns_ccw: u8,
    /// Horizontal mirror applied after rotation (swaps screen left and right).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flip_horizontal: bool,
}

fn is_zero_u8(v: &u8) -> bool {
    *v == 0
}

fn is_zero_u32(v: &u32) -> bool {
    *v == 0
}

fn default_opacity() -> f64 {
    1.0
}

fn default_true() -> bool {
    true
}

fn is_true(v: &bool) -> bool {
    *v
}

fn is_default_orientation(v: &SketchImageOrientation) -> bool {
    *v == SketchImageOrientation::default()
}

impl SketchImageOrientation {
    /// Whether this orientation swaps the source image width and height axes.
    pub fn swaps_axes(self) -> bool {
        (self.quarter_turns_ccw % 4) % 2 == 1
    }

    /// Apply a 90-degree counter-clockwise turn in screen space.
    pub fn rotate_ccw(self) -> Self {
        let q = self.quarter_turns_ccw % 4;
        let next = if self.flip_horizontal {
            (q + 3) % 4
        } else {
            (q + 1) % 4
        };
        Self {
            quarter_turns_ccw: next,
            flip_horizontal: self.flip_horizontal,
        }
    }

    /// Apply a 90-degree clockwise turn in screen space.
    pub fn rotate_cw(self) -> Self {
        let q = self.quarter_turns_ccw % 4;
        let next = if self.flip_horizontal {
            (q + 1) % 4
        } else {
            (q + 3) % 4
        };
        Self {
            quarter_turns_ccw: next,
            flip_horizontal: self.flip_horizontal,
        }
    }

    /// Mirror left and right in screen space.
    pub fn flip_horizontal(self) -> Self {
        Self {
            quarter_turns_ccw: self.quarter_turns_ccw % 4,
            flip_horizontal: !self.flip_horizontal,
        }
    }

    /// Mirror top and bottom in screen space.
    pub fn flip_vertical(self) -> Self {
        Self {
            quarter_turns_ccw: (self.quarter_turns_ccw + 2) % 4,
            flip_horizontal: !self.flip_horizontal,
        }
    }

    /// Output pixel dimensions `(out_w, out_h)` for a source bitmap of `(src_w, src_h)`.
    pub fn output_dimensions(self, src_w: usize, src_h: usize) -> (usize, usize) {
        if self.swaps_axes() {
            (src_h, src_w)
        } else {
            (src_w, src_h)
        }
    }

    /// Map an oriented screen pixel `(dx, dy)` back to source pixel `(sx, sy)`.
    pub fn map_screen_to_source(
        self,
        dx: usize,
        dy: usize,
        src_w: usize,
        src_h: usize,
    ) -> (usize, usize) {
        let rx = self.flipped_x(dx, src_w, src_h);
        let (mx, my) = (src_w.saturating_sub(1), src_h.saturating_sub(1));
        match self.quarter_turns_ccw % 4 {
            0 => (rx, dy),
            1 => (mx.saturating_sub(dy), rx),
            2 => (mx.saturating_sub(rx), my.saturating_sub(dy)),
            _ => (dy, my.saturating_sub(rx)),
        }
    }

    fn flipped_x(self, dx: usize, src_w: usize, src_h: usize) -> usize {
        let (out_w, _) = self.output_dimensions(src_w, src_h);
        if self.flip_horizontal {
            out_w.saturating_sub(1).saturating_sub(dx)
        } else {
            dx
        }
    }
}

/// An inserted raster image anchored in sketch coordinates (cm) with finite positive dimensions.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SketchImage {
    pub id: SketchEntityId,
    pub reference: String,
    pub anchor: [f64; 2],
    pub width: f64,
    pub height: f64,
    #[serde(default)]
    pub rotation: f64,
    #[serde(default = "default_opacity")]
    pub opacity: f64,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "is_zero_u32")]
    pub ordinal: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub linked: bool,
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub visible: bool,
    #[serde(default, skip_serializing_if = "is_default_orientation")]
    pub orientation: SketchImageOrientation,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub use_mask: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chroma_key: Option<[u8; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embedded_bytes_base64: Option<String>,
}

impl SketchImage {
    /// Construct a minimal validated sketch image with default display options.
    pub fn new(
        id: SketchEntityId,
        reference: String,
        anchor: [f64; 2],
        width: f64,
        height: f64,
        rotation: f64,
        opacity: f64,
    ) -> Self {
        Self {
            id,
            reference,
            anchor,
            width,
            height,
            rotation,
            opacity,
            ..Self::default_options()
        }
    }

    fn default_options() -> Self {
        Self {
            id: SketchEntityId(0),
            reference: String::new(),
            anchor: [0.0, 0.0],
            width: 0.0,
            height: 0.0,
            rotation: 0.0,
            opacity: default_opacity(),
            name: String::new(),
            ordinal: 0,
            linked: false,
            visible: true,
            orientation: SketchImageOrientation::default(),
            use_mask: false,
            chroma_key: None,
            embedded_bytes_base64: None,
        }
    }

    /// Display label in the model browser (for example `Image1`).
    pub fn display_name(&self) -> String {
        if !self.name.trim().is_empty() {
            self.name.clone()
        } else if self.ordinal > 0 {
            format!("Image{}", self.ordinal)
        } else {
            format!("Image{}", self.id.0)
        }
    }

    /// Displayed sketch-space `[width, height]` in cm, accounting for 90-degree turns.
    pub fn display_size(&self) -> [f64; 2] {
        if self.orientation.swaps_axes() {
            [self.height, self.width]
        } else {
            [self.width, self.height]
        }
    }

    /// Four boundary corners `[bottom_left, bottom_right, top_right, top_left]` in sketch cm.
    pub fn corners(&self) -> [[f64; 2]; 4] {
        let [w, h] = self.display_size();
        let [x, y] = self.anchor;
        [[x, y], [x + w, y], [x + w, y + h], [x, y + h]]
    }

    /// The corners after the rotation of the image about its anchor, in the order of [`Self::corners`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchEntityId, SketchImage};
    /// let quarter = std::f64::consts::FRAC_PI_2;
    /// let image = SketchImage::new(SketchEntityId(1), "a.png".into(), [1.0, 1.0], 2.0, 1.0, quarter, 1.0);
    /// let [_, right, ..] = image.outline();
    /// assert!((right[0] - 1.0).abs() < 1e-12 && (right[1] - 3.0).abs() < 1e-12);
    /// ```
    pub fn outline(&self) -> [[f64; 2]; 4] {
        let (sin, cos) = self.rotation.sin_cos();
        let [x, y] = self.anchor;
        self.corners().map(|corner| {
            let [along, up] = [corner[0] - x, corner[1] - y];
            [x + along * cos - up * sin, y + along * sin + up * cos]
        })
    }

    /// Four boundary edges `[bottom, right, top, left]` in sketch cm.
    pub fn boundary_edges(&self) -> [([f64; 2], [f64; 2]); 4] {
        let [bl, br, tr, tl] = self.outline();
        [(bl, br), (br, tr), (tr, tl), (tl, bl)]
    }

    /// Validate image reference, coordinates, dimensions, rotation, and opacity.
    pub fn validate(&self) -> Result<(), SketchError> {
        self.validate_identity()?;
        self.validate_geometry()
    }

    fn validate_identity(&self) -> Result<(), SketchError> {
        if self.id.0 == 0 {
            return Err(SketchError::Definition(
                "sketch image ID 0: expected a nonzero entity identity".into(),
            ));
        }
        if self.reference.trim().is_empty() || self.reference.contains('\0') {
            return Err(SketchError::Definition(
                "sketch image reference: expected a non-empty path without NUL".into(),
            ));
        }
        Ok(())
    }

    fn validate_geometry(&self) -> Result<(), SketchError> {
        self.validate_dimensions()?;
        if !self.rotation.is_finite() {
            return Err(SketchError::Definition(
                "sketch image rotation: expected a finite angle".into(),
            ));
        }
        if !self.opacity.is_finite() || self.opacity <= 0.0 || self.opacity > 1.0 {
            return Err(SketchError::Definition(
                "sketch image opacity: expected a finite value in (0, 1]".into(),
            ));
        }
        Ok(())
    }

    fn validate_dimensions(&self) -> Result<(), SketchError> {
        if !self.anchor[0].is_finite() || !self.anchor[1].is_finite() {
            return Err(SketchError::Definition(
                "sketch image anchor: expected finite coordinates".into(),
            ));
        }
        if !self.width.is_finite()
            || self.width <= 0.0
            || !self.height.is_finite()
            || self.height <= 0.0
        {
            return Err(SketchError::Definition(
                "sketch image size: expected finite positive width and height".into(),
            ));
        }
        Ok(())
    }
}

impl PlacedSketch {
    /// Inspect inserted raster images on this sketch in authored order.
    pub fn images(&self) -> &[SketchImage] {
        &self.images
    }

    /// The free sizes of the images: each one has two for its place, one for its size, and one for
    /// its angle.
    ///
    /// # Example
    /// ```no_run
    /// fn free(sketch: &oblikovati_sketch::PlacedSketch) -> usize {
    ///     sketch.image_freedom()
    /// }
    /// ```
    pub fn image_freedom(&self) -> usize {
        self.images.len() * IMAGE_FREEDOM
    }

    /// Look up one placed raster image by entity ID.
    pub fn image(&self, id: SketchEntityId) -> Option<&SketchImage> {
        self.images.iter().find(|image| image.id == id)
    }

    /// Next 1-based ordinal for a newly inserted image on this sketch.
    pub fn next_image_ordinal(&self) -> u32 {
        self.images
            .iter()
            .enumerate()
            .map(|(index, image)| image.ordinal.max((index + 1) as u32))
            .max()
            .unwrap_or(0)
            + 1
    }
}

impl DocumentSketches {
    /// Insert a validated raster image into an existing sketch with a globally unique entity ID.
    pub fn add_image(
        &mut self,
        sketch: DocumentSketchId,
        mut image: SketchImage,
    ) -> Result<(), SketchError> {
        image.validate()?;
        self.require_unique_image_id(image.id)?;
        let index = self.index(sketch)?;
        let target = &mut self.sketches[index];
        assign_default_image_label(&mut image, target);
        target.images.push(image);
        Ok(())
    }

    fn require_unique_image_id(&self, id: SketchEntityId) -> Result<(), SketchError> {
        if self.entity_ids().contains(&id.0) {
            return Err(SketchError::Definition(format!(
                "sketch image entity ID {}: expected a unique entity identity",
                id.0
            )));
        }
        Ok(())
    }

    /// Remove a placed raster image by entity ID.
    pub fn remove_image(
        &mut self,
        sketch: DocumentSketchId,
        id: SketchEntityId,
    ) -> Result<SketchImage, SketchError> {
        let index = self.index(sketch)?;
        let pos = self.sketches[index]
            .images
            .iter()
            .position(|image| image.id == id)
            .ok_or_else(|| {
                SketchError::Definition(format!("sketch image {id:?}: expected an existing image"))
            })?;
        Ok(self.sketches[index].images.remove(pos))
    }

    /// Mutate an existing placed raster image and re-validate it.
    pub fn update_image(
        &mut self,
        sketch: DocumentSketchId,
        id: SketchEntityId,
        mutate: impl FnOnce(&mut SketchImage),
    ) -> Result<(), SketchError> {
        let index = self.index(sketch)?;
        let image = self.sketches[index]
            .images
            .iter_mut()
            .find(|image| image.id == id)
            .ok_or_else(|| {
                SketchError::Definition(format!("sketch image {id:?}: expected an existing image"))
            })?;
        let mut candidate = image.clone();
        mutate(&mut candidate);
        candidate.validate()?;
        *image = candidate;
        Ok(())
    }

    /// Translate a placed raster image by `[dx, dy]` in sketch cm.
    pub fn translate_image(
        &mut self,
        sketch: DocumentSketchId,
        id: SketchEntityId,
        delta: [f64; 2],
    ) -> Result<(), SketchError> {
        if !delta[0].is_finite() || !delta[1].is_finite() {
            return Err(SketchError::Definition(
                "sketch image translation: expected finite displacement".into(),
            ));
        }
        self.update_image(sketch, id, |image| {
            image.anchor[0] += delta[0];
            image.anchor[1] += delta[1];
        })
    }

    /// Uniformly scale a placed raster image about `base` in sketch cm.
    pub fn scale_image(
        &mut self,
        sketch: DocumentSketchId,
        id: SketchEntityId,
        base: [f64; 2],
        factor: f64,
    ) -> Result<(), SketchError> {
        if !base[0].is_finite() || !base[1].is_finite() || !factor.is_finite() || factor <= 0.0 {
            return Err(SketchError::Definition(
                "sketch image scale: expected finite base point and positive factor".into(),
            ));
        }
        self.update_image(sketch, id, |image| {
            image.anchor[0] = base[0] + (image.anchor[0] - base[0]) * factor;
            image.anchor[1] = base[1] + (image.anchor[1] - base[1]) * factor;
            image.width *= factor;
            image.height *= factor;
        })
    }

    pub(super) fn restore_images(
        &mut self,
        sketch: &PlacedSketchRecipe,
        version: u32,
    ) -> Result<(), SketchError> {
        if version < 18 && !sketch.images.is_empty() {
            return Err(SketchError::Definition(format!(
                "sketch images in recipe version {version}: expected version 18"
            )));
        }
        for image in &sketch.images {
            self.add_image(sketch.id, image.clone())?;
        }
        Ok(())
    }
}

fn assign_default_image_label(image: &mut SketchImage, target: &PlacedSketch) {
    if image.ordinal == 0 {
        image.ordinal = target.next_image_ordinal();
    }
    if image.name.trim().is_empty() {
        image.name = format!("Image{}", image.ordinal);
    }
}
