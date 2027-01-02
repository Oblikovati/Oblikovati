// SPDX-License-Identifier: GPL-2.0-only
//! Pictures of textures: the pixels of a file in the document, and the painter of the previews.

use super::texture::SurfaceTexture;
use super::values::Stored;
use oblikovati_command_core::SurfacePicture;
use std::sync::Arc;

/// The document keeps a small copy, thus it needs no file on another computer.
const STORED_SIDE: u32 = 64;

/// A picture in the document.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(try_from = "SavedPicture", into = "SavedPicture")]
pub(super) struct StoredPicture {
    pub(super) name: String,
    pixels: SurfacePicture,
}

/// Rows of pixels as hexadecimal text, because the recipe of a document is text.
#[derive(Clone, serde::Deserialize, serde::Serialize)]
struct SavedPicture {
    name: String,
    extent: [u32; 2],
    pixels: String,
}

impl StoredPicture {
    /// Keep a picture; its longest side gets at most 64 pixels.
    pub(super) fn new(name: String, source: &SurfacePicture) -> Result<Self, String> {
        check(&name, source)?;
        let longest = source.extent[0].max(source.extent[1]);
        let extent = if longest <= STORED_SIDE {
            source.extent
        } else {
            source.extent.map(|it| (it * STORED_SIDE / longest).max(1))
        };
        let pixels = paint(extent, |at| pixel(source, at));
        Ok(Self { name, pixels })
    }

    /// The color at a place from 0 to 1 in both directions.
    pub(super) fn color(&self, at: [f64; 2]) -> [f64; 3] {
        pixel(&self.pixels, at)
    }
}

fn pixel(picture: &SurfacePicture, at: [f64; 2]) -> [f64; 3] {
    let [column, row] = [0, 1].map(|axis| {
        let count = picture.extent[axis];
        ((at[axis] * f64::from(count)) as u32).min(count - 1) as usize
    });
    picture.rgb[row * picture.extent[0] as usize + column].map(unit)
}

fn check(name: &str, picture: &SurfacePicture) -> Result<(), String> {
    if name.is_empty() || name.contains(['/', '\\', '\0']) {
        return Err(format!(
            "texture picture {name:?}: expected a plain file name"
        ));
    }
    let [width, height] = picture.extent;
    let wanted = u64::from(width) * u64::from(height);
    if wanted == 0 || picture.rgb.len() as u64 != wanted {
        return Err(format!(
            "texture picture {name:?} with {width}x{height} has {} pixels: expected {wanted}, and more than 0",
            picture.rgb.len()
        ));
    }
    Ok(())
}

impl TryFrom<SavedPicture> for StoredPicture {
    type Error = String;

    fn try_from(saved: SavedPicture) -> Result<Self, String> {
        let rgb = decode_hex_rgb(&saved.name, &saved.pixels)?;
        let pixels = SurfacePicture {
            extent: saved.extent,
            rgb: Arc::new(rgb),
        };
        check(&saved.name, &pixels)?;
        Ok(Self {
            name: saved.name,
            pixels,
        })
    }
}

fn decode_hex_rgb(name: &str, pixels: &str) -> Result<Vec<[u8; 3]>, String> {
    let digits: Option<Vec<u8>> = pixels
        .as_bytes()
        .iter()
        .map(|digit| char::from(*digit).to_digit(16).map(|it| it as u8))
        .collect();
    let digits = digits.filter(|it| it.len() % 6 == 0).ok_or_else(|| {
        format!("texture picture {name:?}: expected 6 hexadecimal digits for each pixel")
    })?;
    Ok(digits
        .as_chunks::<6>()
        .0
        .iter()
        .map(|it| [it[0] * 16 + it[1], it[2] * 16 + it[3], it[4] * 16 + it[5]])
        .collect())
}

impl From<StoredPicture> for SavedPicture {
    fn from(stored: StoredPicture) -> Self {
        let rgb = stored.pixels.rgb.iter();
        Self {
            name: stored.name,
            extent: stored.pixels.extent,
            pixels: rgb
                .map(|[r, g, b]| format!("{r:02x}{g:02x}{b:02x}"))
                .collect(),
        }
    }
}

pub(super) fn unit(part: u8) -> f64 {
    f64::from(part) / 255.0
}

pub(super) fn mix(first: [f64; 3], second: [f64; 3], share: f64) -> [f64; 3] {
    std::array::from_fn(|part| first[part] + (second[part] - first[part]) * share)
}

pub(super) fn bytes(color: [f64; 3]) -> [u8; 3] {
    color.map(|it| (it.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Make a picture from the color at the middle of each pixel, in shares of its sides.
pub(super) fn paint(extent: [u32; 2], color: impl Fn([f64; 2]) -> [f64; 3]) -> SurfacePicture {
    let [width, height] = extent;
    let middle = |index: u32, count: u32| (f64::from(index) + 0.5) / f64::from(count);
    let rgb = (0..height)
        .flat_map(|row| (0..width).map(move |column| [column, row]))
        .map(|[column, row]| bytes(color([middle(column, width), middle(row, height)])))
        .collect();
    SurfacePicture {
        extent,
        rgb: Arc::new(rgb),
    }
}

/// The same with nine places in each pixel, thus a small picture keeps thin lines.
pub(super) fn paint_fine(extent: [u32; 2], color: impl Fn([f64; 2]) -> [f64; 3]) -> SurfacePicture {
    let step = extent.map(|it| 1.0 / (3.0 * f64::from(it)));
    let places: [[f64; 2]; 9] =
        std::array::from_fn(|index| [(index % 3) as f64 - 1.0, (index / 3) as f64 - 1.0]);
    paint(extent, |[u, v]| {
        let parts = places.map(|[x, y]| color([u + x * step[0], v + y * step[1]]));
        std::array::from_fn(|axis| parts.iter().map(|it| it[axis]).sum::<f64>() / 9.0)
    })
}

/// A picture that the application supplies for a new appearance.
pub(super) fn supplied(name: &str) -> Result<SurfaceTexture, String> {
    let (kind, first, second) = supplied_spec(name)?;
    let mut pattern = SurfaceTexture::computed(kind)?
        .with("color1", Stored::Color(first))
        .with("color2", Stored::Color(second));
    if kind == "Tiles" {
        pattern = pattern.with("type", Stored::Text("Running Bond".into()));
    }
    let size = pattern.sample_size();
    let pixels = paint([STORED_SIDE; 2], |[u, v]| {
        pattern
            .color([size[0] * u, size[1] * v, 0.0], [1.0; 2])
            .unwrap_or_default()
    });
    StoredPicture::new(name.into(), &pixels).map(SurfaceTexture::from_picture)
}

fn supplied_spec(name: &str) -> Result<(&'static str, [u8; 3], [u8; 3]), String> {
    match name {
        "Oak.png" => Ok(("Wood", [196, 142, 84], [138, 88, 46])),
        "Granite.png" => Ok(("Speckle", [92, 88, 86], [196, 190, 184])),
        "Masonry.png" => Ok(("Tiles", [176, 176, 176], [70, 70, 70])),
        _ => Err(format!(
            "supplied picture {name:?}: expected Oak.png, Granite.png or Masonry.png"
        )),
    }
}
